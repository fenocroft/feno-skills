# Stacktrace Correlation Notes

- **Async & Closure Frames:** In Rust/Tokio or JS promises, the crashing frame is often inside a state machine poll (`{{closure}}`). Walk up to the first `in_app` caller frame with domain arguments before running `blame-frames.sh`.
- **Line Drift Across Releases:** If the Sentry release tag (`v0.1.0`) lags `HEAD`, check out or compare against the release tag before mapping line numbers (`git show <tag>:<file>`).
- **Breadcrumb Ordering:** Breadcrumbs show the last HTTP/SQL/MCP calls preceding the panic. Correlate timeout or 4xx/5xx breadcrumbs against error-handling branches that unwrap `Option`/`Result`.
- **Regression vs. New Issue:** For `issue.regression`, diff the commit range between the resolved release and the regressed release (`git log --oneline <resolved>..<regressed> -- <file>`).
