# Propose and review a skill

`skills.propose` takes one JSON object:

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | Required string | Pack slug: 2–49 ASCII characters, starts with a lowercase letter or digit, then uses lowercase letters, digits, or hyphens. |
| `description` | Required string | Nonempty after sanitization. Use a plain, single-line description of at most 160 characters. |
| `skill_markdown` | Required string | Markdown instructions only, without frontmatter. The daemon generates `SKILL.md` with TOML frontmatter: the name, sanitized description, both run modes, and an empty required-tools list. |
| `scripts`, `references` | Optional objects of string values | Keys are paths relative to their respective directory, values are complete UTF-8 file contents. Omit unused maps. Do not add other top-level fields. |

Paths have at most eight components and 512 bytes; no empty components, `.`,
`..`, backslashes, control characters, or file/directory collisions. Use at
most 128 files (including `SKILL.md`), 32 KiB per file and 128 KiB total,
including generated frontmatter. Scripts are installed executable; staging
and installation do not run them. Keep policy and tool requirements explicit
in the instructions; the proposal fields cannot set manifest tool or mode
restrictions.

[`readme-review.proposal.json`](readme-review.proposal.json) is the complete
argument object. Try it on a README that names prerequisites and the working
directory, gives a setup command and its expected result, and names one
failure and recovery step. Then remove the expected result. Expect no finding
in the first case and one missing item in the second.

Use `feno approvals` or the operator UI to inspect the staged file diff and
approve or deny it. Approval lets the run install the exact staged pack in
the user config directory's `skills/` folder. It cannot overwrite a different
installed pack of the same name. Verify with `feno skill inspect readme-review`
after the tool reports installation; use a fresh run to activate the new skill.

If drafting offline, use the `skill_markdown` string as the body of
`readme-review/SKILL.md`, preceded by:

```yaml
---
name: readme-review
description: Check a README for usable setup steps and clear failure guidance.
allowed_modes: ["readonly", "mutating"]
required_tools: ["fs.read_range"]
---
```

Save the reference map entry under `readme-review/references/`. The operator
can inspect every file and run `feno skill install ./readme-review` followed
by `feno skill inspect readme-review` in a test profile.
