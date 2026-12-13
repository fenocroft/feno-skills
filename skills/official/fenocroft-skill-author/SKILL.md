---
name: fenocroft-skill-author
version: 0.1.0
category: refactoring
description: Draft and propose custom skills.
allowed_modes: ["readonly", "mutating"]
required_tools: ["skills.read_reference"]
recommended_plugins: []
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# FenoCroft Skill Author

Turn a repeatable workflow into a concise skill the agent can activate when needed.

1. **Define when to use it.** Identify the input, the intended output, the tools actually available, and when to stop or ask for help. Use a fresh slug; check `skills.list` if available. Keep the description a single sentence that helps the agent decide when to activate it.
2. **Draft the pack.** Put the procedure and decision points in the body. Put long examples in `references/`; add a POSIX helper only if it simplifies a deterministic step. Reference paths given to `skills.read_reference` are relative to `references/`. For scripts, use the sandbox path returned by `skills.activate`. Keep secrets out of all files.
3. **Check a normal case and a failure case.** Define expected results for both. Lint and test any helper against local fixtures when tools and permissions allow. State what actually ran.
4. **Stage only for review.** Read `proposal-guide.md` and `readme-review.proposal.json` via `skills.read_reference`. If the user asked to stage a proposal and `skills.propose` is available, submit the name, description, Markdown **body**, and optional text-file maps. Explain what the operator should review. A proposal is not an installation; stop at the approval gate and let the operator decide. Report installation only after the tool confirms it.
5. **Return a draft if proposal is unavailable, denied, or not requested.** Provide the complete `SKILL.md` with YAML or TOML frontmatter and the contents and paths of any bundled files. Keep the draft out of skill discovery directories. Do not use a shell, CLI install, or direct file placement to bypass review.
