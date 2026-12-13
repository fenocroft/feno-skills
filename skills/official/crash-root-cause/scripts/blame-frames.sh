#!/bin/sh
set -eu

# Correlate stacktrace frames (`path/to/file.ext:line`) with recent git history (+/- 15 lines).

since="30 days ago"

usage() {
    printf 'usage: %s [--since "30 days ago"] <file:line> [<file:line>...]\n' "$0" >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --since)
            [ "$#" -ge 2 ] || usage
            since="$2"
            shift 2
            ;;
        -h|--help)
            usage
            ;;
        --)
            shift 1
            break
            ;;
        -*)
            printf 'blame-frames: unknown option %s\n' "$1" >&2
            usage
            ;;
        *)
            break
            ;;
    esac
done

[ "$#" -gt 0 ] || usage

for frame in "$@"; do
    case "$frame" in
        *:*)
            file="${frame%:*}"
            line="${frame##*:}"
            ;;
        *)
            printf '=== %s (skipped: expected file:line) ===\n' "$frame"
            continue
            ;;
    esac

    case "$line" in
        ''|*[!0-9]*|0)
            printf '=== %s (skipped: invalid line number) ===\n' "$frame"
            continue
            ;;
    esac

    if [ ! -f "$file" ]; then
        printf '=== %s (not found in repository) ===\n' "$frame"
        continue
    fi

    total_lines=$(wc -l < "$file" | tr -d ' ')
    if [ "$total_lines" -eq 0 ]; then
        printf '=== %s (empty file) ===\n' "$frame"
        continue
    fi

    start=$((line - 15))
    if [ "$start" -lt 1 ]; then
        start=1
    fi
    end=$((line + 15))
    if [ "$end" -gt "$total_lines" ]; then
        end="$total_lines"
    fi

    printf '=== Frame %s (window %d..%d, since "%s") ===\n' "$frame" "$start" "$end" "$since"
    if ! git log -n 5 --since="$since" --date=short \
        --format='commit %h (%ad) %an: %s' \
        -L "${start},${end}:${file}" 2>/dev/null; then
        printf '(no git history available for %s)\n' "$frame"
    fi
done
