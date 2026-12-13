# Systemd Special Exit Codes & Scope Traps

## Exit Code & Result Lookup Table

| Status / Result | Meaning | Common Root Cause & Fix |
| --- | --- | --- |
| `200/CHDIR` | `WorkingDirectory=` failed | Target directory missing or lacks `+x` traversal permission for `User=`. |
| `203/EXEC` | `execve()` failed | Missing executable bit (`chmod +x`), invalid `#!` shebang, CRLF line endings, or wrong ELF ABI/musl-glibc interpreter. |
| `217/USER` | User lookup failed | `User=` does not exist or `DynamicUser=yes` conflicts with static ownership. |
| `226/NAMESPACE` | Mount/sandbox setup failed | `ProtectSystem=strict` without `ReadWritePaths=` or missing bind-mount source path. |
| `137` / `oom-kill` | `SIGKILL` (kernel or `systemd-oomd`) | Exceeded `MemoryMax=` or host memory pressure. Inspect PSI/dmesg; raise limit or fix memory leak before restarting. |
| `143` / `timeout` | `SIGTERM` / `TimeoutStopSec=` exceeded | Service hung during graceful shutdown or startup `Type=notify` never sent `READY=1`. |
| `start-limit-hit` | `StartLimitBurst` exceeded | Rapid crash-loop locked out restarts; fix root error then `systemctl reset-failed <unit>`. |

## User vs. System Scope Traps
- **Linger Disabled:** `systemd --user` services stop on logout unless `loginctl enable-linger <user>` is enabled.
- **Minimal `PATH` & `XDG_RUNTIME_DIR`:** User units do not inherit shell rc files (`~/.bashrc`). Set `Environment=` or `~/.config/environment.d/*.conf` explicitly.
