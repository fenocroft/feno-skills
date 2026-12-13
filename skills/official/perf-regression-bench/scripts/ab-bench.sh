#!/bin/sh
set -eu

# Portable A/B latency benchmark harness computing min, median, p95, and MAD (in ms).
# Auto-delegates to `hyperfine --export-json` when available unless `--no-hyperfine` is passed.

warmup=2
runs=10
cmd_a=""
cmd_b=""
no_hyperfine=0
tmp_base="${TMPDIR:-/tmp}"

usage() {
    printf 'usage: %s [--warmup W] [--runs N] [--no-hyperfine] (--cmd "<c>" | --cmd-a "<a>" --cmd-b "<b>")\n' "$0" >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --warmup)
            [ "$#" -ge 2 ] || usage
            warmup="$2"
            shift 2
            ;;
        --runs)
            [ "$#" -ge 2 ] || usage
            runs="$2"
            shift 2
            ;;
        --cmd|--cmd-a)
            [ "$#" -ge 2 ] || usage
            cmd_a="$2"
            shift 2
            ;;
        --cmd-b)
            [ "$#" -ge 2 ] || usage
            cmd_b="$2"
            shift 2
            ;;
        --no-hyperfine)
            no_hyperfine=1
            shift 1
            ;;
        -h|--help)
            usage
            ;;
        *)
            printf 'ab-bench: unknown argument %s\n' "$1" >&2
            usage
            ;;
    esac
done

[ -n "$cmd_a" ] || usage
case "$warmup" in ''|*[!0-9]*) usage ;; esac
case "$runs" in ''|*[!0-9]*|0) usage ;; esac

work_dir="${tmp_base}/ab-bench-$$"
mkdir -p "$work_dir"
cleanup() {
    rm -rf "$work_dir"
}
trap cleanup EXIT INT TERM

if [ "$no_hyperfine" -eq 0 ] && command -v hyperfine >/dev/null 2>&1; then
    json_out="${work_dir}/hyperfine.json"
    if [ -n "$cmd_b" ]; then
        hyperfine --warmup "$warmup" --runs "$runs" --export-json "$json_out" "$cmd_a" "$cmd_b"
    else
        hyperfine --warmup "$warmup" --runs "$runs" --export-json "$json_out" "$cmd_a"
    fi
    exit 0
fi

now_us() {
    ns=$(date +%s%N 2>/dev/null || true)
    case "$ns" in
        ''|*[!0-9]*)
            s=$(date +%s)
            printf '%s000000\n' "$s"
            ;;
        *)
            # Convert nanoseconds to microseconds safely in awk
            printf '%s\n' "$ns" | awk '{ printf "%.0f\n", $1 / 1000 }'
            ;;
    esac
}

measure_one() {
    label="$1"
    cmd_str="$2"
    samples="${work_dir}/${label}.samples"
    : > "$samples"

    w=0
    while [ "$w" -lt "$warmup" ]; do
        sh -c "$cmd_str" >/dev/null 2>&1
        w=$((w + 1))
    done

    r=0
    while [ "$r" -lt "$runs" ]; do
        t0=$(now_us)
        sh -c "$cmd_str" >/dev/null 2>&1
        t1=$(now_us)
        awk -v a="$t0" -v b="$t1" 'BEGIN { d = (b - a) / 1000.0; if (d < 0) d = 0; printf "%.3f\n", d }' >> "$samples"
        r=$((r + 1))
    done

    sort -n "$samples" | awk -v label="$label" '
        { vals[NR] = $1 }
        END {
            n = NR
            min = vals[1]
            if (n % 2 == 1) {
                med = vals[(n + 1) / 2]
            } else {
                med = (vals[n / 2] + vals[n / 2 + 1]) / 2.0
            }
            p95_idx = int((n * 95 + 99) / 100)
            if (p95_idx < 1) p95_idx = 1
            if (p95_idx > n) p95_idx = n
            p95 = vals[p95_idx]

            # Compute absolute deviations from median and insertion-sort for MAD
            for (i = 1; i <= n; i++) {
                d = vals[i] - med
                if (d < 0) d = -d
                devs[i] = d
            }
            for (i = 2; i <= n; i++) {
                key = devs[i]
                j = i - 1
                while (j >= 1 && devs[j] > key) {
                    devs[j + 1] = devs[j]
                    j--
                }
                devs[j + 1] = key
            }
            if (n % 2 == 1) {
                mad = devs[(n + 1) / 2]
            } else {
                mad = (devs[n / 2] + devs[n / 2 + 1]) / 2.0
            }
            printf "%s: runs=%d min=%.3fms median=%.3fms p95=%.3fms mad=%.3fms\n", label, n, min, med, p95, mad
        }
    '
}

measure_one "cmd_a" "$cmd_a"
if [ -n "$cmd_b" ]; then
    measure_one "cmd_b" "$cmd_b"
fi
