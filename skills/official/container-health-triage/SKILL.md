---
name: container-health-triage
version: 0.1.0
category: ops
description: Triage unhealthy or crash-looping Podman and Docker containers across OOMs, SELinux labels, UID maps, and logs.
allowed_modes: ["readonly", "mutating"]
required_tools: ["fs.read_range"]
recommended_plugins: ["containers"]
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Container Health Triage

Diagnose exited, OOM-killed, or unhealthy rootless Podman and Docker containers and deliver exact Containerfile, Compose, or Quadlet fixes.

## Procedure

1. **Inspect Container State & Config:** Call `mcp.containers.inspect_container` to inspect `State.Status`, `ExitCode`, `OOMKilled`, `RestartCount`, bind mounts, network mode, and the last 5 healthcheck log entries.
2. **Tail Bounded Logs:** Call `mcp.containers.container_logs(stderr_only: false, tail_lines: 200)` to capture entrypoint errors, permission denials, or failing healthcheck output.
3. **Match Against Rootless Pitfalls:** Load `references/podman-docker-pitfalls.md` via `skills.read_reference` to distinguish:
   - Rootless `subuid`/`subgid` ownership mismatches (`Permission denied` on bind mounts)
   - Fedora/RHEL SELinux relabeling (`:z` vs `:Z`)
   - `pasta` / `slirp4netns` loopback vs. host gateway networking
   - Entrypoint ABI/architecture mismatch (`exit 126`/`127`)
   - Cgroup v2 OOM kills (`exit 137`, `OOMKilled=true`)
   - Zombie healthcheck timeouts (`curl`/`wget` missing or hanging without `--max-time`)
4. **Deliver Exact Remediation:** Provide the minimal Compose/Quadlet/Containerfile diff. Only propose an approval-gated `mcp.containers.restart_container` when logs confirm a transient upstream blip rather than a deterministic config or OOM fault.
