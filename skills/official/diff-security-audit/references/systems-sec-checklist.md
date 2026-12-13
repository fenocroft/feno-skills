# Backend & Agent Systems Security Checklist

1. **TOCTOU Path Traversal & Symlink Escape:** Never `canonicalize()` then `open()` on untrusted paths without `O_NOFOLLOW` / `openat` directory-fd traversal or atomic temp-dir staging. Verify archive extractors reject `..`, absolute paths, symlinks, and hardlinks.
2. **SSRF & DNS Rebinding:** Validate URL schemes (`https` only), disallow embedded credentials, disable automatic cross-host redirects (`redirect::Policy::none()`), and reject private/link-local/loopback IP ranges on outbound fetchers.
3. **Prompt-Injection Envelope Escapes:** Untrusted repo content, webhook payloads, and external events MUST be XML-escaped (`&`, `<`, `>`) before wrapping in `<untrusted_*>` delimiters and must never inject into static system prefix blocks.
4. **Monotonic Privilege Narrowing:** Routines, event handlers, and sub-policies may only clamp `RunMode` (`Mutating -> Readonly`) and intersect `allow_only` tool sets — never widen permissions beyond the parent agent policy.
5. **SQLite Writer Starvation & Lock Hygiene:** Keep write transactions short; never hold an open SQLite write transaction across network I/O or subprocess waits.
6. **Child Process-Group Leaks on Cancellation:** Always set `kill_on_drop(true)` and terminate spawned process groups on timeout or `CancellationToken` cancellation.
