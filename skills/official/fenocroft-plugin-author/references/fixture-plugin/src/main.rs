use anyhow::{Result, ensure};
use feno_plugin_sdk::{ToolPlugin, async_trait, handle_tools_json, init_tracing, serve_tools};
use serde_json::{Value, json};

struct Fixture;

fn tool_definitions() -> Vec<Value> {
    vec![json!({
        "name": "get_item",
        "description": "Read the synthetic intro item.",
        "inputSchema": {
            "type": "object",
            "properties": {"id": {"type": "string", "enum": ["intro"]}},
            "required": ["id"],
            "additionalProperties": false
        },
        "annotations": {"readOnlyHint": true}
    })]
}

#[async_trait]
impl ToolPlugin for Fixture {
    fn tools(&self) -> Vec<Value> {
        tool_definitions()
    }

    async fn call(&self, name: &str, arguments: Value) -> Result<Value> {
        ensure!(name == "get_item", "unknown fixture tool");
        ensure!(
            arguments == json!({"id": "intro"}),
            "expected exactly the fixture id 'intro'"
        );
        Ok(json!({"id": "intro", "title": "Fixture item"}))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    if handle_tools_json(tool_definitions)? {
        return Ok(());
    }
    init_tracing();
    serve_tools(Fixture).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use feno_plugin_sdk::testing::{assert_default_token_budget, spawn_tools};
    use std::time::Duration;

    #[tokio::test]
    async fn fixture_stdio_round_trip() -> Result<()> {
        assert_default_token_budget(&Fixture);
        tokio::time::timeout(Duration::from_secs(5), async {
            let mut server = spawn_tools(Fixture);
            let initialized = server.initialize().await?;
            assert!(initialized["capabilities"]["tools"].is_object());

            server
                .send(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}}))
                .await?;
            assert_eq!(
                server.recv().await?.unwrap()["result"]["tools"],
                json!(tool_definitions())
            );

            for (id, arguments) in [
                (2, json!({"id": "intro"})),
                (3, json!({"id": "missing"})),
                (4, json!({"id": "intro", "unexpected": true})),
            ] {
                server
                    .send(&json!({
                        "jsonrpc": "2.0", "id": id, "method": "tools/call",
                        "params": {"name": "get_item", "arguments": arguments}
                    }))
                    .await?;
                let reply = server.recv().await?.unwrap();
                assert_eq!(reply["id"], id);
                if id == 2 {
                    assert_eq!(
                        reply["result"]["structuredContent"],
                        json!({"id": "intro", "title": "Fixture item"})
                    );
                } else {
                    assert_eq!(reply["result"]["isError"], true);
                }
            }
            server.shutdown().await
        })
        .await?
    }
}
