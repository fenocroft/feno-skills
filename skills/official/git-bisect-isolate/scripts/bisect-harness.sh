#!/bin/sh
set -eu

# Sandboxed POSIX bisect harness:
#   exit 0   -> good commit
#   exit 1   -> bad commit (test failure or signal >= 128)
#   exit 125 -> skip commit (build/setup failure)
#   exit 255 -> abort entire git bisect (when abort sentinel exists)

build_cmd=""
test_cmd=""
timeout_secs=180
abort_file="${FENO_BISECT_ABORT_FILE:-/tmp/feno-bisect-abort}"

usage() {
    printf 'usage: %s --build "<cmd>" --test "<cmd>" [--timeout-secs N]\n' "$0" >&2
    exit 255
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --build)
            [ "$#" -ge 2 ] || usage
            build_cmd="$2"
            shift 2
            ;;
        --test)
            [ "$#" -ge 2 ] || usage
            test_cmd="$2"
            shift 2
            ;;
        --timeout-secs)
            [ "$#" -ge 2 ] || usage
            timeout_secs="$2"
            shift 2
            ;;
        -h|--help)
            usage
            ;;
        *)
            printf 'bisect-harness: unknown argument: %s\n' "$1" >&2
            exit 255
            ;;
    esac
done

[ -n "$build_cmd" ] || usage
[ -n "$test_cmd" ] || usage

case "$timeout_secs" in
    ''|*[!0-9]*)
        printf 'bisect-harness: --timeout-secs must be a non-negative integer\n' >&2
        exit 255
        ;;
esac

check_abort() {
    if [ -e "$abort_file" ]; then
        printf 'bisect-harness: abort sentinel %s present; halting bisect\n' "$abort_file" >&2
        exit 255
    fi
}

run_with_timeout() {
    cmd_str="$1"
    if [ "$timeout_secs" -gt 0 ] && command -v timeout >/dev/null 2>&1; then
        timeout "$timeout_secs" sh -c "$cmd_str"
    else
        sh -c "$cmd_str"
    fi
}

check_abort

# Phase 1: Build/compile step. Any failure means this commit is untestable -> skip (125).
set +e
run_with_timeout "$build_cmd"
build_rc=$?
set -e

check_abort

if [ "$build_rc" -ne 0 ]; then
    printf 'bisect-harness: build failed (rc=%d); skipping commit (exit 125)\n' "$build_rc" >&2
    exit 125
fi

# Phase 2: Test step. 0 = good, non-zero (including signals >= 128) = bad (1).
set +e
run_with_timeout "$test_cmd"
test_rc=$?
set -e

check_abort

if [ "$test_rc" -eq 0 ]; then
    exit 0
fi

if [ "$test_rc" -ge 128 ]; then
    printf 'bisect-harness: test terminated by signal/timeout (rc=%d); clamping to bad (exit 1)\n' "$test_rc" >&2
fi
exit 1
