---
name: git-bisect-isolate
version: 0.1.0
category: debugging
description: Isolate regressions across git history using a bisect runner that skips uncompilable commits via exit 125.
allowed_modes: ["readonly", "mutating"]
required_tools: ["shell.exec", "git.history"]
recommended_plugins: []
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Git Bisect Regression Isolator

Pinpoint the exact commit that introduced a behavioral or build regression without letting broken intermediate commits abort the binary search.

## Procedure

1. **Reproduce at `HEAD`:** Run the failing test or build command at the current commit and confirm it exits non-zero deterministically.
2. **Verify a Known-Good Ref:** Identify an older tag, release branch, or commit where the test passes (or inspect `git log --oneline -n 30`). Never start a bisect without confirming the good endpoint actually passes.
3. **Ensure Clean Worktree:** Check `git status --porcelain`. In a mutating workspace, stash or abort if uncommitted changes exist so `git bisect` checkout transitions stay clean.
4. **Run Automated Bisect:** Invoke the bundled POSIX harness from `/run/feno/skills/git-bisect-isolate/scripts/bisect-harness.sh`:
   ```sh
   git bisect start HEAD <good_ref>
   git bisect run /run/feno/skills/git-bisect-isolate/scripts/bisect-harness.sh \
     --build "<build_command>" \
     --test "<test_command>" \
     --timeout-secs 180
   ```
   - Build/setup failures exit `125` (`git bisect skip`), preventing broken intermediate commits from poisoning the search.
   - Passing tests exit `0` (`good`); failing tests or signal crashes (`>=128`) clamp to `1` (`bad`).
   - Touching `/tmp/feno-bisect-abort` exits `255` to halt immediately.
5. **Inspect Culprit Commit:** Once bisect finishes, inspect `git show --stat <culprit>` and the minimal hunk diff. If multiple commits were skipped around the boundary, review every candidate listed by Git.
6. **Mandatory Cleanup:** Always execute `git bisect reset` (even if the run is cancelled or fails) and verify `git status` returns to the original branch/commit.

## Deep Reference

Load `references/git-bisect-exit-codes.md` via `skills.read_reference` when encountering merge-base pitfalls, skip clusters, or dirty-worktree recovery.
