# FenoCroft Official Skills Catalog (`feno-skills`)

Official starter `SKILL.md` packs, sandboxed POSIX `sh` helper scripts, and deterministic skill archive registry for [FenoCroft](https://fenocroft.dev/skills/).

## Install

With [feno-agent v0.2.0](https://github.com/fenocroft/feno-agent/releases/tag/v0.2.0),
browse the official catalog and install a skill by slug:

```sh
feno skill search
feno skill info git-bisect-isolate
feno skill install git-bisect-isolate
```

The CLI checks the archive against the catalog's SHA-256 digest and installs it
in your Feno config directory's `skills/` folder (`~/.config/feno/skills/` by
default on Linux). For offline use, copy this checkout to the target machine
and run `feno skill install ./skills/official/git-bisect-isolate` from its root.

## Ask an agent to help you author a skill, playbook, or plugin

Install the authoring skills you want to use, then start a new agent run:

```sh
feno skill install fenocroft-skill-author
feno skill install fenocroft-playbook-author
feno skill install fenocroft-plugin-author
```

Try one of these prompts:

- **Skill:** “Use `fenocroft-skill-author` to write a skill that checks whether
  our README has reproducible setup steps. Show a passing and a failing
  fixture, then stage the skill for my review.”
- **Playbook:** “Use `fenocroft-playbook-author` to draft a read-only routine
  that summarizes missing docs on non-draft PRs to `main`. Verify the event
  fields and give me a paused blueprint and dry-run fixtures.”
- **Plugin:** “Use `fenocroft-plugin-author` to draft a stdio plugin that
  looks up one synthetic catalog item. Include a runnable SDK test and
  least-privilege config for me to review.”

`skills.propose` stages a diff for human approval before installation.
`routines.propose` stages a routine for the current agent and activates it
only after a human approves. Use `feno approvals` or the operator UI to review
requests. If the tools are unavailable, ask for a local draft. The plugin
author returns source and config for review; deployment is an operator step.

Reference examples: [skill proposal](skills/official/fenocroft-skill-author/references/readme-review.proposal.json),
[routine proposal and dry-run guide](skills/official/fenocroft-playbook-author/references/proposal-guide.md),
and [runnable plugin and config guide](skills/official/fenocroft-plugin-author/references/plugin-guide.md).

## Write and test a custom skill

Create `./readme-check/SKILL.md`. The `name` should match the directory name:

```markdown
---
name: readme-check
description: Check whether the workspace has a readable README.md.
allowed_modes: ["readonly"]
required_tools: ["shell.exec"]
---
Use `shell.exec` in the workspace root to run the bundled `scripts/check.sh`.
Use the absolute path under the skill's active sandbox path. Report whether
README.md was readable, based on the command's exit status.
```

Save this optional helper as `./readme-check/scripts/check.sh`:

```sh
#!/bin/sh
test -r README.md
```

Use regular files for helpers under `scripts/` and supplemental material under
`references/`. An agent loads the instructions with `skills.activate` and can
read bundled reference files with `skills.read_reference`.

From the directory containing `readme-check/`, lint the helper, test it against
a fixture, then install and inspect the pack:

```sh
chmod +x ./readme-check/scripts/check.sh
shellcheck -s sh ./readme-check/scripts/check.sh
fixture=$(mktemp -d)
touch "$fixture/README.md"
helper="$PWD/readme-check/scripts/check.sh"
(cd "$fixture" && "$helper")  # exit status 0
rm "$fixture/README.md"
(cd "$fixture" && "$helper") || test "$?" -eq 1  # exit status 1 from the helper
rmdir "$fixture"

feno skill install ./readme-check
feno skill ls
feno skill inspect readme-check
```

To smoke-test it in an agent run, ask a read-only agent with `shell.exec` to
activate `readme-check` and use it in a test workspace. Check the run output
against the workspace's contents. For a repository-scoped install, run
`feno skill install --repo ./readme-check` from that repo instead; this writes
to `.feno/skills/`.

## Validation & Deterministic Build

Use Rust and ShellCheck 0.11.0 (the CI version). The catalog builder validates
the official packs, including the [frontmatter schema](schema/skill-frontmatter.schema.json)
and bundled shell scripts.

```sh
cargo test --locked --workspace
cargo run --locked -p skills-builder -- validate
SKILLS_GENERATED_AT=2026-12-12T00:00:00Z cargo run --locked -p skills-builder -- build
```

The site signs the published [index](https://fenocroft.dev/skills/v1/index.json)
with a [detached signature](https://fenocroft.dev/skills/v1/index.json.asc).
Tagged GitHub releases include `index.json`, the `.tar.zst` skill archives, and
`SHA256SUMS` for those assets.
