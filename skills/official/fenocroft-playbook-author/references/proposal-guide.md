# Propose, render and review a routine

`routines.propose` takes a JSON object. Required: `id` (unique, 1–128 ASCII
letters, digits, `_`, `.` or `-`), nonempty `name`, one or more `triggers`, and
nonempty Markdown `prompt_template`. Optional: `mode` (`readonly` by default or
`mutating`), `filter`, `execution`, and `policy_override`. Use only those
top-level fields. The tool targets the current agent and stages a
`PENDING_APPROVAL` routine with no next fire; approval activates it. A
proposal is not a way to create a permanently disabled routine or target a
different agent.

| Trigger `kind` | Other fields |
| --- | --- |
| `cron` | `expr` and optional IANA `tz` (defaults to `UTC`) |
| `interval` | Positive integer `every_ms`; optional `jitter_ms` |
| `at` | Positive Unix epoch integer `timestamp_ms` in milliseconds; choose a future time |
| `built_in_event` | `source`: `git_poll`, `inotify`, `webhook`, `heartbeat`, or `cli` |
| `mcp_event` | Nonempty `plugin` (attachment ID) and `event` (advertised name) |

For example, a weekday schedule is
`{"kind":"cron","expr":"0 9 * * MON-FRI","tz":"America/New_York"}`.
An interval runs relative to completion; use cron for a fixed local time.

- `filter.predicates` are ANDed. Each uses a JSON dot `path`, an `op` (`eq`,
  `ne`, `in`, `contains`, `matches`, `exists`) and, where applicable, a JSON
  `value`. Use typed values (`false` rather than `"false"`); `in` takes an
  array and `matches` takes a bounded regex string. `exists` defaults to
  checking presence; `ne` also matches when the path is absent. Use
  `filter.triage: "skip"` for a deterministic example; `"gate"` can add model
  triage, optionally using `gate_prompt`.
- `execution` supports `partition_key`, `debounce_ms`, `max_batch_wait_ms`,
  `concurrency` (`queue`, `forbid`, `steer_active`, `cancel_previous`,
  `parallel`), positive `max_steps`, `worktree_ref`, and `preload_skills`
  (unique installed skill slugs when needed). Keep the max wait at least the
  debounce interval. Parallel is read-only. Partition by a verified resource
  identifier when concurrent events for different resources should be isolated.
- `policy_override.allow_only` narrows the parent policy. It cannot grant
  unavailable tools or override approvals. `notify_channels`, if intended,
  takes `plugin_id:channel_id` strings.
- Runtime placeholders include `{{ routine.id }}`, `{{ now_iso }}`,
  `{{ event.data.title }}` (a scalar from the latest event), and
  `{{ untrusted_events_xml }}` (the escaped event batch). A missing scalar
  renders empty. Use `[[ var ]]` only in the **install-time** blueprint phase.

## Example and checks

[`pr-docs-check.proposal.json`](pr-docs-check.proposal.json) is the tool input.
[`pr-docs-check.md`](pr-docs-check.md) is the equivalent paused file for
local testing. Use the GitHub MCP plugin only if that attachment emits
`pull_request.updated` with the shown fields. For a live proposal, use
`feno approvals` or the operator UI to review the exact arguments. Deny it if
the trigger, scope, policy, or prompt is wrong. Never equate submission with
activation.

In a test daemon, replace `core-maintainer` with a configured agent ID and
place the paused file in its configured routines directory. Keep it paused
and use:

```sh
feno routine inspect pr-docs-check
feno routine fire pr-docs-check --dry-run --event-json \
  '{"data":{"repo":"example/docs","base_branch":"main","draft":false,"pr_number":12,"title":"Update setup guide"}}'
feno routine fire pr-docs-check --dry-run --event-json \
  '{"data":{"repo":"example/docs","base_branch":"main","draft":true,"pr_number":12,"title":"Draft"}}'
feno routine fire pr-docs-check --dry-run --event-json \
  '{"data":{"repo":"example/docs","base_branch":"main","pr_number":12}}'
```

Only the first should match; its prompt should show `number = 12` and the event
envelope. No command should create a run. This tests rendering and predicate
matching, not live plugin delivery or scheduling.

[`pr-docs-check/playbook.md.tmpl`](pr-docs-check/playbook.md.tmpl) is a reusable
version. Preview it offline from the directory containing `pr-docs-check/`:

```sh
feno routine install ./pr-docs-check/playbook.md.tmpl --agent core-maintainer \
  --set repository=example/docs --paused --dry-run
```

Check that the output binds the repository and keeps runtime placeholders
intact. Use the JSON proposal or a local file/blueprint for the same routine
ID, not both.
