---
name: systemd-unit-doctor
version: 0.1.0
category: ops
description: Diagnose failed systemd units and OOM kills using unit status, PSI pressure, and journal logs before restarting.
allowed_modes: ["readonly", "mutating"]
required_tools: ["fs.read_range"]
recommended_plugins: ["systemd"]
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Systemd Unit Doctor

Triage crashed, crash-looping, or OOM-killed `systemd` services (both `system` and `user` scopes) and identify the true configuration or resource fault before proposing any restart.

## Procedure

1. **Inspect Unit State & Host Pressure:** Query `mcp.systemd.unit_status` (`Result`, `ExecMainStatus`, `ExecMainCode`, `NRestarts`, `ActiveState`, `SubState`) and `mcp.systemd.host_pressure` (CPU/memory/IO PSI stalls and disk space).
2. **Pull Bounded Journal Logs:** Call `mcp.systemd.query_journal` (last 100–200 lines for the target unit) to capture the exact exit reason, stderr panic, or kernel OOM message.
3. **Classify Exit Code & Scope Traps:** Load `references/systemd-exit-codes.md` via `skills.read_reference` and map `ExecMainStatus` / `Result` to the underlying fault (`200/CHDIR`, `203/EXEC`, `217/USER`, `226/NAMESPACE`, `137` OOM/SIGKILL, `143` SIGTERM timeout, `StartLimitBurst`, or user-unit linger/PATH issues).
4. **Remediate Before Restarting:**
   - **NEVER** blindly request `mcp.systemd.restart_unit` for deterministic configuration/binary faults (`203/EXEC`, `226/NAMESPACE`, `200/CHDIR`) or `oom-kill`!
   - Present the concrete unit-file or resource fix (`MemoryMax`, `ReadWritePaths`, `loginctl enable-linger`, corrected `ExecStart`).
   - Only propose an approval-gated `mcp.systemd.restart_unit` when evidence confirms a transient upstream dependency blip.
