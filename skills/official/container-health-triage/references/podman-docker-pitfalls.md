# Rootless Podman & Docker Troubleshooting Pitfalls

| Symptom / Exit Code | Root Cause | Concrete Fix |
| --- | --- | --- |
| `Permission denied` on bind mount (rootless Podman) | Container UID maps to subordinate UID (`subuid`/`subgid`), not host UID. | Use `--userns=keep-id`, `:U` chown option, or `podman unshare chown` on the data directory. |
| `Permission denied` on Fedora/RHEL with correct UID | SELinux MCS label blocks container access to host path. | Append `:Z` (private volume) or `:z` (shared across containers) to the volume mount — never `:Z` on `/home` or `/etc`! |
| `Connection refused` to `127.0.0.1` host service | Inside `pasta`/`slirp4netns`, `127.0.0.1` is the container's own loopback. | Connect via `host.containers.internal` (Podman) or `host.docker.internal` (Docker) and bind host service appropriately. |
| Exit `126` / `127` | Entrypoint missing `+x`, wrong `PATH`, or `arm64`/`amd64` / glibc-vs-musl dynamic loader mismatch. | Verify `file <bin>`, `chmod 0755`, and matching `--platform` / static musl build. |
| Exit `137` (`OOMKilled=true`) | Exceeded cgroup v2 `memory.max`. | Raise memory limit or cap worker concurrency/heap; do not blindly restart-loop. |
| `unhealthy` with empty output | Healthcheck binary (`curl`/`nc`) absent in minimal image or hangs without timeout. | Use an in-container binary/probe with explicit `--max-time` and bounded `timeout`/`retries`. |
