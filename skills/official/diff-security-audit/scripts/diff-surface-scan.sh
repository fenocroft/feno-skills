#!/bin/sh
set -eu

# Scan added lines in a git diff for high-risk security sinks and print `file:line: <category>: <code>`.

base_ref="${1:-}"
if [ -z "$base_ref" ]; then
    if git rev-parse --verify HEAD~1 >/dev/null 2>&1; then
        base_ref="HEAD~1"
    else
        base_ref=$(git hash-object -t tree /dev/null)
    fi
fi

(git diff -U0 "${base_ref}...HEAD" 2>/dev/null || git diff -U0 "$base_ref" HEAD) | awk '
    /^\+\+\+ b\// {
        file = substr($0, 7)
        next
    }
    /^@@ / {
        # Parse +<start>[,<count>] from unified hunk header
        pos = index($0, "+")
        rest = substr($0, pos + 1)
        sub(/[^0-9].*$/, "", rest)
        line = rest + 0
        next
    }
    /^\+/ && !/^\+\+\+/ {
        code = substr($0, 2)
        cat = ""
        if (code ~ /(^|[^a-zA-Z0-9_])unsafe[[:space:]]*[\{a-zA-Z]/) cat = "unsafe-block"
        else if (code ~ /Command::new|sh -c|bash -c|exec\.Command|os\.system|subprocess\.(Popen|run|call)/) cat = "process-exec"
        else if (code ~ /format!\(.*(SELECT|INSERT|UPDATE|DELETE|DROP|ALTER)[[:space:]]/ || code ~ /(SELECT|INSERT|UPDATE|DELETE).*(\%s|\{\}|\+ )/) cat = "raw-sql-format"
        else if (code ~ /canonicalize\(|symlink|PathBuf::from|filepath\.Join/) cat = "path-boundary"
        else if (code ~ /reqwest::|Client::new|http\.Get|fetch\(/) cat = "http-egress"
        else if (code ~ /#\[serde\(untagged\)\]|serde_json::from_slice|serde_yaml::from_str/) cat = "unbounded-deser"
        else if (code ~ /chmod|0777|0o777|0666|0o666/) cat = "permissive-mode"
        else if (code ~ /(AKIA[0-9A-Z]{16}|ghp_[A-Za-z0-9]{20,}|sk-[A-Za-z0-9]{20,}|-----BEGIN [A-Z ]*PRIVATE KEY-----)/) cat = "hardcoded-secret"

        if (cat != "") {
            snippet = code
            gsub(/^[[:space:]]+/, "", snippet)
            if (length(snippet) > 100) snippet = substr(snippet, 1, 100) "..."
            printf "%s:%d: [%s] %s\n", file, line, cat, snippet
            hits++
        }
        line++
        next
    }
    END {
        if (hits == 0) {
            printf "diff-surface-scan: no high-risk sink patterns found in added lines.\n"
        }
    }
'
