#!/bin/sh
set -eu

# Summarize lockfile changes across Cargo.lock, package-lock.json, pnpm-lock.yaml, go.sum, or uv.lock
# in < 60 lines instead of dumping thousands of raw diff lines.

range="${1:-HEAD~1..HEAD}"

changed_files=$(git diff --name-only "$range" 2>/dev/null || git diff --name-only)
found=0

for lf in Cargo.lock package-lock.json pnpm-lock.yaml go.sum uv.lock; do
    if printf '%s\n' "$changed_files" | grep -qx "$lf"; then
        found=1
        printf '=== Lockfile summary: %s ===\n' "$lf"
        case "$lf" in
            Cargo.lock|uv.lock)
                (git diff -U2 "$range" -- "$lf" 2>/dev/null || git diff -U2 -- "$lf") | awk '
                    /^ name = / { cur = $3; gsub(/"/, "", cur) }
                    /^\+name = / { cur = $3; gsub(/"/, "", cur); added[cur] = 1 }
                    /^\-version = / { oldv[cur] = $3; gsub(/"/, "", oldv[cur]) }
                    /^\+version = / { newv[cur] = $3; gsub(/"/, "", newv[cur]) }
                    END {
                        printed = 0
                        for (k in newv) {
                            if (k in oldv && oldv[k] != newv[k]) {
                                split(oldv[k], a, "."); split(newv[k], b, ".")
                                tag = (a[1] != b[1]) ? "MAJOR" : ((a[2] != b[2]) ? "minor" : "patch")
                                printf "  [%s] %s: %s -> %s\n", tag, k, oldv[k], newv[k]
                                printed++
                            } else if (!(k in oldv)) {
                                printf "  [added] %s: %s\n", k, newv[k]
                                printed++
                            }
                            if (printed >= 45) { printf "  ... (truncated)\n"; break }
                        }
                        if (printed == 0) printf "  (no version changes detected)\n"
                    }
                '
                ;;
            go.sum)
                (git diff -U0 "$range" -- "$lf" 2>/dev/null || git diff -U0 -- "$lf") | awk '
                    /^\+[^+]/ {
                        mod = substr($1, 2); ver = $2
                        if (ver !~ /\/go\.mod$/) newv[mod] = ver
                    }
                    /^\-[^-]/ {
                        mod = substr($1, 2); ver = $2
                        if (ver !~ /\/go\.mod$/) oldv[mod] = ver
                    }
                    END {
                        printed = 0
                        for (m in newv) {
                            if (m in oldv && oldv[m] != newv[m]) {
                                printf "  [updated] %s: %s -> %s\n", m, oldv[m], newv[m]
                                printed++
                            } else if (!(m in oldv)) {
                                printf "  [added] %s: %s\n", m, newv[m]
                                printed++
                            }
                            if (printed >= 45) { printf "  ... (truncated)\n"; break }
                        }
                        if (printed == 0) printf "  (no module version changes detected)\n"
                    }
                '
                ;;
            package-lock.json|pnpm-lock.yaml)
                (git diff -U0 "$range" -- "$lf" 2>/dev/null || git diff -U0 -- "$lf") | awk '
                    /^\+.*\"version\"/ || /^\+.*version:/ { add_c++ }
                    /^\-.*\"version\"/ || /^\-.*version:/ { del_c++ }
                    END {
                        printf "  version entries: +%d / -%d\n", add_c + 0, del_c + 0
                    }
                '
                ;;
        esac
    fi
done

if [ "$found" -eq 0 ]; then
    printf 'lockfile-diff: no supported lockfile changes detected.\n'
fi
