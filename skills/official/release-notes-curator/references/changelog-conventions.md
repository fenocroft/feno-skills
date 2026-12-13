# Release Notes & Changelog Conventions

- **Audience First:** Describe what changed for operators and users, not internal variable renames.
- **Breaking Changes Mandatory Upgrade Path:** Every breaking item must include a before/after snippet or exact CLI/config migration step.
- **Security Fixes:** State impact, affected versions, and remediation concisely without exposing live credentials or internal infrastructure.
- **Skip Internal Churn:** Omit formatting-only commits, CI YAML retries, and lockfile-only bot updates unless a CVE was patched.
