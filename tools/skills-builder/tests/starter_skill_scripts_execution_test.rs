use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn init_temp_git_repo() -> TempDir {
    let dir = TempDir::new().unwrap();
    let p = dir.path();
    assert!(Command::new("git").args(["init", "-b", "main"]).current_dir(p).status().unwrap().success());
    assert!(Command::new("git").args(["config", "user.name", "Test Author"]).current_dir(p).status().unwrap().success());
    assert!(Command::new("git").args(["config", "user.email", "test@example.com"]).current_dir(p).status().unwrap().success());
    dir
}

#[test]
fn starter_skill_scripts_execution_test() {
    let root = repo_root();

    // 1. bisect-harness.sh: build failure -> 125, test failure -> 1, pass -> 0, abort sentinel -> 255
    let bisect = root.join("skills/official/git-bisect-isolate/scripts/bisect-harness.sh");
    let abort_tmp = TempDir::new().unwrap();
    let abort_sentinel = abort_tmp.path().join("abort-flag");

    let rc_skip = Command::new(&bisect)
        .env("FENO_BISECT_ABORT_FILE", &abort_sentinel)
        .args(["--build", "false", "--test", "true"])
        .status()
        .unwrap()
        .code();
    assert_eq!(rc_skip, Some(125), "build failure must exit 125 (skip)");

    let rc_bad = Command::new(&bisect)
        .env("FENO_BISECT_ABORT_FILE", &abort_sentinel)
        .args(["--build", "true", "--test", "false"])
        .status()
        .unwrap()
        .code();
    assert_eq!(rc_bad, Some(1), "test failure must exit 1 (bad)");

    let rc_good = Command::new(&bisect)
        .env("FENO_BISECT_ABORT_FILE", &abort_sentinel)
        .args(["--build", "true", "--test", "true"])
        .status()
        .unwrap()
        .code();
    assert_eq!(rc_good, Some(0), "passing build+test must exit 0 (good)");

    fs::write(&abort_sentinel, "stop").unwrap();
    let rc_abort = Command::new(&bisect)
        .env("FENO_BISECT_ABORT_FILE", &abort_sentinel)
        .args(["--build", "true", "--test", "true"])
        .status()
        .unwrap()
        .code();
    assert_eq!(rc_abort, Some(255), "abort sentinel must exit 255");

    // 2. repeat-stress.sh: fail on iteration 4 -> exits non-zero on iter 4, writes flake-report-*
    let repeat = root.join("skills/official/flaky-test-hunter/scripts/repeat-stress.sh");
    let stress_tmp = TempDir::new().unwrap();
    let counter_file = stress_tmp.path().join("counter");
    let flaky_script = stress_tmp.path().join("flaky.sh");
    fs::write(
        &flaky_script,
        format!(
            "#!/bin/sh\nc=0\n[ -f \"{0}\" ] && c=$(cat \"{0}\")\nc=$((c + 1))\necho \"$c\" > \"{0}\"\nif [ \"$c\" -eq 4 ]; then echo 'BOOM on iter 4' >&2; exit 7; fi\necho \"pass $c\"\n",
            counter_file.display()
        ),
    )
    .unwrap();
    let stress_out = Command::new(&repeat)
        .env("TMPDIR", stress_tmp.path())
        .args([
            "--runs",
            "10",
            "--parallel-load",
            "1",
            "--",
            "sh",
            flaky_script.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(stress_out.status.code(), Some(7));
    let stress_stdout = String::from_utf8_lossy(&stress_out.stdout);
    assert!(
        stress_stdout.contains("first_failure_iteration=4"),
        "stdout={stress_stdout}"
    );
    let report_dirs: Vec<_> = fs::read_dir(stress_tmp.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with("flake-report-"))
        .collect();
    assert_eq!(report_dirs.len(), 1);
    let fail_log = fs::read_to_string(report_dirs[0].path().join("first-failure.log")).unwrap();
    assert!(fail_log.contains("BOOM on iter 4"));

    // 3. Synthetic Git repo for blame-frames, diff-surface-scan, lockfile-diff, git-range-digest
    let git_tmp = init_temp_git_repo();
    let repo = git_tmp.path();
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::write(repo.join("src/lib.rs"), "pub fn safe() -> u32 {\n    1\n}\n").unwrap();
    fs::write(
        repo.join("Cargo.lock"),
        "[[package]]\nname = \"alpha\"\nversion = \"1.0.0\"\n",
    )
    .unwrap();
    assert!(Command::new("git").args(["add", "."]).current_dir(repo).status().unwrap().success());
    assert!(Command::new("git").args(["commit", "-m", "feat: initial release"]).current_dir(repo).status().unwrap().success());
    assert!(Command::new("git").args(["tag", "v0.1.0"]).current_dir(repo).status().unwrap().success());

    fs::write(
        repo.join("src/lib.rs"),
        "pub fn safe() -> u32 {\n    unsafe { 42 }\n}\n",
    )
    .unwrap();
    fs::write(
        repo.join("Cargo.lock"),
        "[[package]]\nname = \"alpha\"\nversion = \"2.0.0\"\n",
    )
    .unwrap();
    assert!(Command::new("git").args(["add", "."]).current_dir(repo).status().unwrap().success());
    assert!(Command::new("git").args(["commit", "-m", "feat!: upgrade alpha and add unsafe"]).current_dir(repo).status().unwrap().success());

    // blame-frames.sh
    let blame = root.join("skills/official/crash-root-cause/scripts/blame-frames.sh");
    let blame_out = Command::new(&blame)
        .current_dir(repo)
        .args(["--since", "30 days ago", "src/lib.rs:2"])
        .output()
        .unwrap();
    assert!(blame_out.status.success(), "stderr={}", String::from_utf8_lossy(&blame_out.stderr));
    let blame_stdout = String::from_utf8_lossy(&blame_out.stdout);
    assert!(blame_stdout.contains("Frame src/lib.rs:2"), "stdout={blame_stdout}");

    // diff-surface-scan.sh
    let scan = root.join("skills/official/diff-security-audit/scripts/diff-surface-scan.sh");
    let scan_out = Command::new(&scan)
        .current_dir(repo)
        .arg("v0.1.0")
        .output()
        .unwrap();
    assert!(scan_out.status.success(), "stderr={}", String::from_utf8_lossy(&scan_out.stderr));
    let scan_stdout = String::from_utf8_lossy(&scan_out.stdout);
    assert!(scan_stdout.contains("src/lib.rs:2: [unsafe-block]"), "stdout={scan_stdout}");

    // lockfile-diff.sh
    let lf = root.join("skills/official/dep-upgrade-surgeon/scripts/lockfile-diff.sh");
    let lf_out = Command::new(&lf)
        .current_dir(repo)
        .arg("v0.1.0..HEAD")
        .output()
        .unwrap();
    assert!(lf_out.status.success(), "stderr={}", String::from_utf8_lossy(&lf_out.stderr));
    let lf_stdout = String::from_utf8_lossy(&lf_out.stdout);
    assert!(lf_stdout.contains("[MAJOR] alpha: 1.0.0 -> 2.0.0"), "stdout={lf_stdout}");

    // git-range-digest.sh
    let digest = root.join("skills/official/release-notes-curator/scripts/git-range-digest.sh");
    let digest_out = Command::new(&digest)
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(digest_out.status.success(), "stderr={}", String::from_utf8_lossy(&digest_out.stderr));
    let digest_stdout = String::from_utf8_lossy(&digest_out.stdout);
    assert!(digest_stdout.contains("## BREAKING"), "stdout={digest_stdout}");
    assert!(digest_stdout.contains("upgrade alpha and add unsafe"), "stdout={digest_stdout}");

    // 4. ab-bench.sh (--no-hyperfine exercises the pure POSIX + awk median/p95/MAD fallback)
    let bench = root.join("skills/official/perf-regression-bench/scripts/ab-bench.sh");
    let bench_out = Command::new(&bench)
        .args(["--no-hyperfine", "--warmup", "1", "--runs", "5", "--cmd", "true"])
        .output()
        .unwrap();
    assert!(bench_out.status.success(), "stderr={}", String::from_utf8_lossy(&bench_out.stderr));
    let bench_stdout = String::from_utf8_lossy(&bench_out.stdout);
    assert!(
        bench_stdout.contains("median=") && bench_stdout.contains("p95=") && bench_stdout.contains("mad="),
        "stdout={bench_stdout}"
    );
}
