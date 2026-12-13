# Git Bisect Exit Codes & Edge-Case Matrix

## Exit Code Contract (`git bisect run`)

| Exit Code | Git Interpretation | When to Return |
| --- | --- | --- |
| `0` | `good` | Build succeeded and test passed. |
| `1..124`, `126..127` | `bad` | Build succeeded and target test failed or timed out. |
| `125` | `skip` | Commit cannot be compiled, configured, or tested (broken intermediate commit). |
| `>= 128` | **Aborts entire bisect!** | Signals (`137` SIGKILL, `139` SIGSEGV) or `255` explicit abort. Clamp test crashes to `1` unless intentionally aborting via `/tmp/feno-bisect-abort`. |

## Non-Linear Merge-Base Pitfalls
- If `good` is not an ancestor of `bad`, Git bisects from `git merge-base good bad` first. Verify the merge base reproduces the good behavior before trusting results.
- Use `git bisect start --first-parent` when bisecting across noisy feature branches whose internal commits do not compile independently.

## Skip Clusters (`There are only 'skip'ped commits left to test`)
- When adjacent commits all exit `125`, Git stops and prints the smallest remaining candidate set.
- Inspect those commits directly with `git log --stat <good>..<bad>` rather than forcing a single bad label.

## Worktree & Cleanup Recovery
- Untracked build artifacts generated in an older commit can break later checkouts. Keep build outputs in `${TMPDIR:-/tmp}` or ignored target directories.
- Always run `git bisect reset` on completion or error. If a previous session left `.git/BISECT_START`, run `git bisect reset` before starting a new bisect.
