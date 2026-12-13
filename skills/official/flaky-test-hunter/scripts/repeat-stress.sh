#!/bin/sh
set -eu

# Stress-run a test command up to N times with optional scheduler yield pressure.
# Captures only the first passing baseline and first failing output in ${TMPDIR:-/tmp}/flake-report-$$/.

runs=25
parallel_load=0
count_rate=0
tmp_base="${TMPDIR:-/tmp}"
report_dir="${tmp_base}/flake-report-$$"
worker_pids=""

usage() {
    printf 'usage: %s [--runs N] [--parallel-load W] [--count-rate] -- <command...>\n' "$0" >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --runs)
            [ "$#" -ge 2 ] || usage
            runs="$2"
            shift 2
            ;;
        --parallel-load)
            [ "$#" -ge 2 ] || usage
            parallel_load="$2"
            shift 2
            ;;
        --count-rate)
            count_rate=1
            shift 1
            ;;
        --)
            shift 1
            break
            ;;
        -h|--help)
            usage
            ;;
        *)
            printf 'repeat-stress: unknown option %s\n' "$1" >&2
            usage
            ;;
    esac
done

[ "$#" -gt 0 ] || usage

case "$runs" in
    ''|*[!0-9]*|0)
        printf 'repeat-stress: --runs must be a positive integer\n' >&2
        exit 2
        ;;
esac
case "$parallel_load" in
    ''|*[!0-9]*)
        printf 'repeat-stress: --parallel-load must be a non-negative integer\n' >&2
        exit 2
        ;;
esac

# shellcheck disable=SC2329
cleanup() {
    for pid in $worker_pids; do
        kill "$pid" 2>/dev/null || true
    done
    for pid in $worker_pids; do
        wait "$pid" 2>/dev/null || true
    done
}
trap cleanup EXIT INT TERM

mkdir -p "$report_dir"

# Spawn optional scheduler pressure workers that yield cleanly and terminate on trap.
w=0
while [ "$w" -lt "$parallel_load" ]; do
    (
        i=0
        while :; do
            i=$((i + 1))
            if [ $((i % 200)) -eq 0 ]; then
                sleep 0 2>/dev/null || true
            fi
        done
    ) >/dev/null 2>&1 &
    worker_pids="$worker_pids $!"
    w=$((w + 1))
done

now_ms() {
    ms=$(date +%s%3N 2>/dev/null || true)
    case "$ms" in
        ''|*[!0-9]*)
            s=$(date +%s)
            printf '%s000\n' "$s"
            ;;
        *)
            printf '%s\n' "$ms"
            ;;
    esac
}

times_file="${report_dir}/durations.txt"
: > "$times_file"

passed=0
failed=0
captured_pass=0
captured_fail=0
first_fail_iter=0
first_fail_rc=0
iter=1

while [ "$iter" -le "$runs" ]; do
    iter_log="${report_dir}/iter.tmp.log"
    t0=$(now_ms)
    set +e
    "$@" >"$iter_log" 2>&1
    rc=$?
    set -e
    t1=$(now_ms)
    elapsed=$((t1 - t0))
    if [ "$elapsed" -lt 0 ]; then
        elapsed=0
    fi
    printf '%d\n' "$elapsed" >> "$times_file"

    if [ "$rc" -eq 0 ]; then
        passed=$((passed + 1))
        if [ "$captured_pass" -eq 0 ]; then
            mv "$iter_log" "${report_dir}/baseline-pass.log"
            captured_pass=1
        else
            rm -f "$iter_log"
        fi
    else
        failed=$((failed + 1))
        if [ "$captured_fail" -eq 0 ]; then
            mv "$iter_log" "${report_dir}/first-failure.log"
            captured_fail=1
            first_fail_iter="$iter"
            first_fail_rc="$rc"
        else
            rm -f "$iter_log"
        fi
        if [ "$count_rate" -eq 0 ]; then
            break
        fi
    fi
    iter=$((iter + 1))
done

stats=$(sort -n "$times_file" | awk '
    { a[NR] = $1 }
    END {
        if (NR == 0) {
            printf "min=0ms median=0ms max=0ms"
        } else {
            med = (NR % 2 == 1) ? a[(NR + 1) / 2] : int((a[NR / 2] + a[NR / 2 + 1]) / 2)
            printf "min=%dms median=%dms max=%dms", a[1], med, a[NR]
        }
    }
')
rm -f "$times_file"

completed=$((passed + failed))
summary_file="${report_dir}/summary.txt"
{
    printf 'report_dir=%s\n' "$report_dir"
    printf 'completed=%d requested=%d passed=%d failed=%d\n' "$completed" "$runs" "$passed" "$failed"
    printf 'duration: %s\n' "$stats"
    if [ "$captured_fail" -eq 1 ]; then
        printf 'first_failure_iteration=%d exit_code=%d\n' "$first_fail_iter" "$first_fail_rc"
        printf 'failure_log=%s/first-failure.log\n' "$report_dir"
    fi
} | tee "$summary_file"

if [ "$failed" -gt 0 ]; then
    exit "$first_fail_rc"
fi
exit 0
