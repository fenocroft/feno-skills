#!/bin/sh
set -eu

# Digest a git commit range into structured release note sections, filtering merge & lockfile-only bot noise.

from_ref="${1:-}"
to_ref="${2:-HEAD}"

if [ -z "$from_ref" ]; then
    from_ref=$(git describe --tags --abbrev=0 --match 'v*' "$to_ref" 2>/dev/null || true)
fi

if [ -n "$from_ref" ]; then
    range="${from_ref}..${to_ref}"
    printf '=== Release Digest: %s ===\n' "$range"
else
    range="$to_ref"
    printf '=== Release Digest: (root)..%s ===\n' "$to_ref"
fi

tmp_base="${TMPDIR:-/tmp}"
work_dir="${tmp_base}/git-range-digest-$$"
mkdir -p "$work_dir"
cleanup() {
    rm -rf "$work_dir"
}
trap cleanup EXIT INT TERM

for bucket in breaking feat fix perf security docs other; do
    : > "${work_dir}/${bucket}.txt"
done
: > "${work_dir}/authors.txt"
: > "${work_dir}/areas.txt"

# Tab-separated: short_sha, author, subject, body_has_breaking_marker
commits_file="${work_dir}/commits.tsv"
git log --no-merges --format='%h	%an	%s	%b' "$range" | awk -F'\t' '
    /^[0-9a-f]+\t/ {
        if (sha != "") {
            printf "%s\t%s\t%s\t%d\n", sha, author, subj, brk
        }
        sha = $1; author = $2; subj = $3
        brk = (index($3, "!:") > 0 || index($4, "BREAKING CHANGE") > 0) ? 1 : 0
        next
    }
    {
        if (index($0, "BREAKING CHANGE") > 0) brk = 1
    }
    END {
        if (sha != "") {
            printf "%s\t%s\t%s\t%d\n", sha, author, subj, brk
        }
    }
' > "$commits_file"

kept=0
while IFS='	' read -r sha author subj brk; do
    [ -n "$sha" ] || continue

    # Skip merge noise and lockfile-only bot bumps
    case "$subj" in
        "Merge branch "*|"Merge pull request "*|"Merge remote-tracking branch "*)
            continue
            ;;
    esac

    files=$(git diff-tree --no-commit-id --name-only -r "$sha" 2>/dev/null || true)
    non_lock=$(printf '%s\n' "$files" | grep -Ev '^(Cargo\.lock|package-lock\.json|pnpm-lock\.yaml|go\.sum|uv\.lock|)$' || true)
    case "$author" in
        *"[bot]"*|*dependabot*|*renovate*)
            if [ -z "$non_lock" ]; then
                continue
            fi
            ;;
    esac

    kept=$((kept + 1))
    printf '%s\n' "$author" >> "${work_dir}/authors.txt"
    printf '%s\n' "$files" | awk -F'/' 'NF > 0 && $1 != "" { print $1 }' >> "${work_dir}/areas.txt"

    line="- ${subj} (\`${sha}\`, ${author})"
    if [ "$brk" -eq 1 ]; then
        printf '%s\n' "$line" >> "${work_dir}/breaking.txt"
    else
        case "$subj" in
            feat:*|feat\(*\):*) printf '%s\n' "$line" >> "${work_dir}/feat.txt" ;;
            fix:*|fix\(*\):*) printf '%s\n' "$line" >> "${work_dir}/fix.txt" ;;
            perf:*|perf\(*\):*) printf '%s\n' "$line" >> "${work_dir}/perf.txt" ;;
            security:*|sec:*|security\(*\):*) printf '%s\n' "$line" >> "${work_dir}/security.txt" ;;
            docs:*|docs\(*\):*) printf '%s\n' "$line" >> "${work_dir}/docs.txt" ;;
            *) printf '%s\n' "$line" >> "${work_dir}/other.txt" ;;
        esac
    fi
done < "$commits_file"

printf 'Commits included: %d\n' "$kept"

print_section() {
    title="$1"
    file="$2"
    if [ -s "$file" ]; then
        printf '\n## %s\n' "$title"
        cat "$file"
    fi
}

print_section "BREAKING" "${work_dir}/breaking.txt"
print_section "feat" "${work_dir}/feat.txt"
print_section "fix" "${work_dir}/fix.txt"
print_section "perf" "${work_dir}/perf.txt"
print_section "security" "${work_dir}/security.txt"
print_section "docs" "${work_dir}/docs.txt"
print_section "other" "${work_dir}/other.txt"

if [ -s "${work_dir}/areas.txt" ]; then
    printf '\n## Touched Areas\n'
    sort "${work_dir}/areas.txt" | uniq -c | sort -rn | head -n 15 | awk '{ printf "- %s (%d commits)\n", $2, $1 }'
fi

if [ -s "${work_dir}/authors.txt" ]; then
    printf '\n## Contributors\n'
    sort -u "${work_dir}/authors.txt" | awk '{ printf "- %s\n", $0 }'
fi
