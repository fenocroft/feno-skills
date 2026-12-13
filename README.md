# FenoCroft Official Skills Catalog (`feno-skills`)

Official starter `SKILL.md` packs, sandboxed POSIX `sh` helper scripts, and deterministic skill archive registry for [FenoCroft](https://fenocroft.dev/skills/).

## Install

Install all 12 official skills system-wide into `/usr/share/feno/skills/`:

```sh
sudo apt install feno-skills   # Debian / Ubuntu
sudo dnf install feno-skills   # Fedora / Rocky Linux
```

Or install individual skills into `~/.config/feno/skills/` with SHA-256 verification:

```sh
feno skill search
feno skill install git-bisect-isolate
```

## Validation & Deterministic Build

```sh
cargo test --workspace
cargo run -p skills-builder -- validate
cargo run -p skills-builder -- build
```
