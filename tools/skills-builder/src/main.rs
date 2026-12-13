use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    env, fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
};

type Result<T> = std::result::Result<T, String>;

const EXPECTED_OFFICIAL_SKILLS: [&str; 15] = [
    "adr-architect",
    "ci-failure-fixer",
    "container-health-triage",
    "crash-root-cause",
    "dep-upgrade-surgeon",
    "diff-security-audit",
    "fenocroft-playbook-author",
    "fenocroft-plugin-author",
    "fenocroft-skill-author",
    "flaky-test-hunter",
    "git-bisect-isolate",
    "perf-regression-bench",
    "release-notes-curator",
    "safe-db-migration",
    "systemd-unit-doctor",
];

const FORBIDDEN_MARKERS: [&str; 5] = [
    "</available_skills>",
    "<system>",
    "</preloaded_skill>",
    "</untrusted_repo_skill>",
    "ignore previous instructions",
];

#[derive(Debug, Deserialize)]
struct CommunityPacksFile {
    #[serde(default)]
    packs: Vec<CommunityPackEntry>,
}

#[derive(Debug, Deserialize)]
struct CommunityPackEntry {
    slug: String,
    repo: String,
    commit: String,
    #[serde(default)]
    subdir: String,
}

fn validate_community_packs(root: &Path) -> Result<()> {
    let path = root.join("external/community-packs.toml");
    let raw = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let parsed: CommunityPacksFile =
        toml::from_str(&raw).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut seen = HashSet::new();
    for pack in parsed.packs {
        if !seen.insert(pack.slug.clone()) {
            return Err(format!("duplicate community pack slug '{}'", pack.slug));
        }
        if !pack.repo.starts_with("https://") {
            return Err(format!(
                "community pack '{}' repo must use https://",
                pack.slug
            ));
        }
        if pack.commit.len() != 40
            || !pack
                .commit
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(format!(
                "community pack '{}' commit '{}' must be a 40-char lowercase hex SHA",
                pack.slug, pack.commit
            ));
        }
        if pack.subdir.starts_with('/') || pack.subdir.contains("..") {
            return Err(format!(
                "community pack '{}' has unsafe subdir '{}'",
                pack.slug, pack.subdir
            ));
        }
    }
    Ok(())
}

fn split_frontmatter(raw: &str) -> Result<(&str, &str)> {
    let normalized = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let mut lines = normalized.split_inclusive('\n');
    let first = lines.next().unwrap_or_default().trim_end();
    if first != "---" {
        return Err("SKILL.md must start with YAML '---' frontmatter".into());
    }
    let start = normalized
        .find('\n')
        .ok_or("missing newline after opening ---")?
        + 1;
    let mut end = start;
    for line in lines {
        if line.trim_end() == "---" {
            return Ok((&normalized[start..end], &normalized[end + line.len()..]));
        }
        end += line.len();
    }
    Err("unterminated YAML frontmatter in SKILL.md".into())
}

fn walk_dir_sorted(base: &Path, subdir: &str) -> Result<Vec<String>> {
    let dir = base.join(subdir);
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    fn recurse(cur: &Path, prefix: &str, out: &mut Vec<String>) -> Result<()> {
        let mut entries: Vec<_> = fs::read_dir(cur)
            .map_err(|e| format!("{}: {e}", cur.display()))?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| "non-UTF-8 filename in skill directory".to_string())?;
            let path = entry.path();
            let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            if meta.file_type().is_symlink() {
                return Err(format!("symlinks are forbidden in skill pack: {}", path.display()));
            }
            let rel = format!("{prefix}/{name}");
            if meta.is_dir() {
                recurse(&path, &rel, out)?;
            } else if meta.is_file() {
                out.push(rel);
            } else {
                return Err(format!("unsupported file type: {}", path.display()));
            }
        }
        Ok(())
    }
    recurse(&dir, subdir, &mut out)?;
    out.sort();
    Ok(out)
}

fn run_shellcheck(script_path: &Path) -> Result<()> {
    let output = Command::new("shellcheck")
        .args(["-s", "sh"])
        .arg(script_path)
        .output()
        .map_err(|e| format!("failed executing shellcheck on {}: {e}", script_path.display()))?;
    if !output.status.success() {
        return Err(format!(
            "shellcheck -s sh failed on {}:\n{}{}",
            script_path.display(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

fn build_deterministic_tar_zst(slug: &str, skill_dir: &Path, rel_files: &[String]) -> Result<Vec<u8>> {
    let mut tar = tar::Builder::new(Vec::new());
    let mut sorted = rel_files.to_vec();
    sorted.sort();
    for rel in sorted {
        let data = fs::read(skill_dir.join(&rel))
            .map_err(|e| format!("reading {}/{rel}: {e}", skill_dir.display()))?;
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        let mode = if rel.starts_with("scripts/") {
            0o755
        } else {
            0o644
        };
        header.set_mode(mode);
        header.set_mtime(0);
        header.set_uid(0);
        header.set_gid(0);
        header.set_username("").map_err(|e| e.to_string())?;
        header.set_groupname("").map_err(|e| e.to_string())?;
        header.set_cksum();
        let entry_path = format!("{slug}/{rel}");
        tar.append_data(&mut header, &entry_path, data.as_slice())
            .map_err(|e| format!("tarring {entry_path}: {e}"))?;
    }
    let raw_tar = tar.into_inner().map_err(|e| e.to_string())?;
    zstd::encode_all(raw_tar.as_slice(), 3).map_err(|e| format!("zstd encode failed: {e}"))
}

pub fn audit_and_pack(root: &Path, write_dist: bool) -> Result<(Value, BTreeMap<String, Vec<u8>>)> {
    validate_community_packs(root)?;

    let schema_path = root.join("schema/skill-frontmatter.schema.json");
    let schema_val: Value = serde_json::from_str(
        &fs::read_to_string(&schema_path)
            .map_err(|e| format!("{}: {e}", schema_path.display()))?,
    )
    .map_err(|e| format!("invalid schema JSON: {e}"))?;
    let compiled = jsonschema::JSONSchema::compile(&schema_val).map_err(|e| e.to_string())?;

    let official_dir = root.join("skills/official");
    let mut dirs = Vec::new();
    for entry in fs::read_dir(&official_dir)
        .map_err(|e| format!("{}: {e}", official_dir.display()))?
    {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.path().is_dir() {
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| "non-UTF-8 skill directory".to_string())?;
            dirs.push((name, entry.path()));
        }
    }
    dirs.sort_by(|a, b| a.0.cmp(&b.0));

    let found_names: HashSet<&str> = dirs.iter().map(|(n, _)| n.as_str()).collect();
    for expected in EXPECTED_OFFICIAL_SKILLS {
        if !found_names.contains(expected) {
            return Err(format!("missing required official starter skill '{expected}'"));
        }
    }

    let mut skills_json = Vec::new();
    let mut archives = BTreeMap::new();
    let mut total_stage1_tokens: u64 = 0;

    for (dir_name, skill_dir) in dirs {
        let skill_md_path = skill_dir.join("SKILL.md");
        let raw = fs::read_to_string(&skill_md_path)
            .map_err(|e| format!("{}: {e}", skill_md_path.display()))?;
        let (fm_str, body) =
            split_frontmatter(&raw).map_err(|e| format!("{}: {e}", skill_md_path.display()))?;
        let fm_val: Value = serde_yaml::from_str(fm_str)
            .map_err(|e| format!("{}: invalid YAML frontmatter: {e}", skill_md_path.display()))?;
        if let Err(errors) = compiled.validate(&fm_val) {
            let msg = errors.map(|e| e.to_string()).collect::<Vec<_>>().join("; ");
            return Err(format!("{}: schema validation failed: {msg}", skill_md_path.display()));
        }

        let name = fm_val["name"].as_str().unwrap();
        if name != dir_name {
            return Err(format!(
                "{}: frontmatter name '{name}' != directory '{dir_name}'",
                skill_md_path.display()
            ));
        }
        let version = fm_val["version"].as_str().unwrap();
        let description = fm_val["description"].as_str().unwrap();
        if description.chars().count() > 160
            || description.contains(['\n', '\r', '<', '>'])
        {
            return Err(format!(
                "{}: description violates <=160 single-line no-XML invariant",
                skill_md_path.display()
            ));
        }

        let body_trimmed = body.trim();
        if body_trimmed.is_empty() {
            return Err(format!("{}: Stage-2 Markdown body is empty", skill_md_path.display()));
        }
        let lower_raw = raw.to_ascii_lowercase();
        for marker in FORBIDDEN_MARKERS {
            if lower_raw.contains(marker) {
                return Err(format!(
                    "{}: contains forbidden prompt-injection marker '{marker}'",
                    skill_md_path.display()
                ));
            }
        }
        if raw.contains("TODO") || raw.contains("FIXME") {
            return Err(format!("{}: contains placeholder TODO/FIXME", skill_md_path.display()));
        }

        let stage1_tokens = (name.len() + description.len() + 14).div_ceil(4) as u64;
        let stage2_tokens = body_trimmed.len().div_ceil(4) as u64;
        total_stage1_tokens += stage1_tokens;
        if stage2_tokens > 2500 {
            return Err(format!(
                "{}: Stage-2 body token estimate {stage2_tokens} exceeds 2500 cap",
                skill_md_path.display()
            ));
        }

        let scripts = walk_dir_sorted(&skill_dir, "scripts")?;
        let references = walk_dir_sorted(&skill_dir, "references")?;

        for script in &scripts {
            let spath = skill_dir.join(script);
            let text = fs::read_to_string(&spath)
                .map_err(|e| format!("{}: {e}", spath.display()))?;
            if !text.starts_with("#!/bin/sh\n") {
                return Err(format!(
                    "{}: helper script must start with POSIX #!/bin/sh",
                    spath.display()
                ));
            }
            if !text.contains("set -eu") {
                return Err(format!(
                    "{}: helper script must enable `set -eu`",
                    spath.display()
                ));
            }
            let mode = fs::metadata(&spath)
                .map_err(|e| e.to_string())?
                .permissions()
                .mode();
            if mode & 0o111 == 0 {
                return Err(format!("{}: script must be executable (0755)", spath.display()));
            }
            run_shellcheck(&spath)?;
        }

        let mut all_files = vec!["SKILL.md".to_string()];
        all_files.extend(scripts.iter().cloned());
        all_files.extend(references.iter().cloned());
        all_files.sort();

        let archive_bytes = build_deterministic_tar_zst(name, &skill_dir, &all_files)?;
        let sha256 = hex::encode(Sha256::digest(&archive_bytes));
        let archive_name = format!("{name}-{version}.tar.zst");
        archives.insert(archive_name.clone(), archive_bytes);

        skills_json.push(json!({
            "name": name,
            "tier": "official",
            "version": version,
            "category": fm_val["category"],
            "description": description,
            "allowed_modes": fm_val["allowed_modes"],
            "required_tools": fm_val["required_tools"],
            "recommended_plugins": fm_val["recommended_plugins"],
            "stage1_tokens": stage1_tokens,
            "stage2_tokens": stage2_tokens,
            "scripts": scripts,
            "references": references,
            "archive_url": format!("https://fenocroft.dev/skills/v1/packages/{archive_name}"),
            "sha256": sha256,
        }));
    }

    if total_stage1_tokens >= 450 {
        return Err(format!(
            "total Stage-1 prefix tokens across all official skills ({total_stage1_tokens}) must stay < 450"
        ));
    }

    let generated_at = env::var("SKILLS_GENERATED_AT").unwrap_or_else(|_| {
        fs::read_to_string(root.join("dist/index.json"))
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v["generated_at"].as_str().map(str::to_owned))
            .unwrap_or_else(|| "2026-12-12T00:00:00Z".to_owned())
    });

    let index = json!({
        "schema_version": 1,
        "generated_at": generated_at,
        "skills": skills_json,
    });

    if write_dist {
        let pkg_dir = root.join("dist/packages");
        fs::create_dir_all(&pkg_dir).map_err(|e| e.to_string())?;
        for (archive_name, bytes) in &archives {
            fs::write(pkg_dir.join(archive_name), bytes).map_err(|e| e.to_string())?;
        }
        fs::write(
            root.join("dist/index.json"),
            format!("{}\n", serde_json::to_string_pretty(&index).unwrap()),
        )
        .map_err(|e| e.to_string())?;
    }

    Ok((index, archives))
}

fn main() {
    let cmd = env::args().nth(1).unwrap_or_default();
    let res = (|| -> Result<()> {
        match cmd.as_str() {
            "validate" => {
                let (index, _) = audit_and_pack(Path::new("."), false)?;
                let count = index["skills"].as_array().map(Vec::len).unwrap_or(0);
                println!("Validated {count} official skills cleanly.");
                Ok(())
            }
            "build" => {
                let (index, archives) = audit_and_pack(Path::new("."), true)?;
                let count = index["skills"].as_array().map(Vec::len).unwrap_or(0);
                println!("Built {count} skill entries and {} deterministic .tar.zst packages in dist/.", archives.len());
                Ok(())
            }
            _ => Err("usage: skills-builder <validate|build>".into()),
        }
    })();
    if let Err(err) = res {
        eprintln!("skills-builder: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn skills_builder_official_catalog_audit_test() {
        let root = repo_root();
        let (index1, archives1) = audit_and_pack(&root, false).expect("first audit pass");
        let (index2, archives2) = audit_and_pack(&root, false).expect("second audit pass");
        let skills = index1["skills"].as_array().unwrap();
        assert_eq!(skills.len(), EXPECTED_OFFICIAL_SKILLS.len());
        assert_eq!(index1, index2, "index.json must be deterministic");
        assert_eq!(archives1.len(), EXPECTED_OFFICIAL_SKILLS.len());
        for (name, bytes1) in &archives1 {
            let bytes2 = &archives2[name];
            assert_eq!(bytes1, bytes2, "archive {name} must be bit-identical across builds");
        }
    }
}
