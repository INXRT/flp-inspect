<p align="center">
  <img src="assets/logo.png" alt="flp-inspect logo" width="112" />
</p>

<h1 align="center">flp-inspect</h1>

<p align="center">
  Read-only Rust CLI, library, and desktop app for inspecting FL Studio <code>.flp</code> projects and <code>.zip</code> loop packages.
</p>

<p align="center">
  <a href="https://github.com/INXRT/flp-inspect/actions/workflows/ci.yml">
    <img src="https://github.com/INXRT/flp-inspect/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
  <a href="https://github.com/INXRT/flp-inspect/releases">
    <img src="https://img.shields.io/github/v/release/INXRT/flp-inspect?color=ff8514" alt="Latest release" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-555555" alt="MIT License" />
  </a>
  <img src="https://img.shields.io/badge/rust-stable-orange" alt="Rust stable" />
</p>

---

`flp-inspect` parses `FLhd` and `FLdt` binary chunks directly with no Python runtime and no FL Studio installation required. Use it from the command line, embed it as a Rust crate, or run the optional Windows desktop app under `desktop/`.

## Features

- Parses standalone `.flp` files and Zipped Loop Packages (`.zip`)
- Extracts BPM, PPQ, FL Studio version, channel count, title, and genre
- Lists detected VST and FL stock plugins
- Flags external sample paths that point outside the project folder
- Scans project directories recursively (skipping `Backup/` and unrelated `.zip` files)
- Filters and sorts scan output with table, `--json`, `--csv`, or `--md` formats
- Ranks plugin usage across a library (`plugins`)
- Audits external sample paths across a folder (`samples`)
- Computes tempo distribution (`bpm`) and FL Studio version counts (`versions`)
- Diffs two `.flp` or `.zip` revisions side by side (`diff`)
- Strictly read-only — never writes to or modifies project files

## Installation

### Prebuilt binary (Windows)

Download `flp-inspect-windows-x64.exe` from [Releases](https://github.com/INXRT/flp-inspect/releases) and add it to your `PATH` (or rename it to `flp-inspect.exe`).

### Build CLI from source

Requires a stable Rust toolchain.

```bash
cargo build --release
```

Binary output: `target/release/flp-inspect` (or `.exe` on Windows).

### Desktop UI (optional)

A standalone desktop app lives under `desktop/`, built with Tauri v2 and Microsoft Fluent UI v9 (`@fluentui/react-components`) in a dark charcoal and orange theme.

- **Inspect** — open a `.flp` or `.zip`, check tempo/version/plugins/sample locations, reveal in Explorer, copy JSON
- **Library** — scan a projects folder, filter by BPM range, plugin name, or external samples, sort, export CSV or Markdown
- **Insights** — BPM histogram, FL Studio version breakdown, top plugins, external sample audit
- **Diff** — compare two revisions side by side with added/removed plugins and samples

```bash
cd desktop
npm install
npx tauri build --no-bundle
```

Executable output: `desktop/src-tauri/target/release/flp-inspect-desktop.exe`.

## Commands

| Command | Description |
| :--- | :--- |
| `flp-inspect <file>` | Inspect a single `.flp` or `.zip` file (`--json` supported) |
| `flp-inspect scan <dir>` | Scan a projects folder (`--min-bpm`, `--max-bpm`, `--plugin`, `--ext-only`, `--sort`, `--json`, `--csv`, `--md`) |
| `flp-inspect plugins <dir>` | Rank most-used plugins across a folder (`--json`) |
| `flp-inspect samples <dir>` | Audit external sample paths across a folder (`--strict`, `--json`) |
| `flp-inspect bpm <dir>` | Summarize tempo range, average, median, and buckets (`--json`) |
| `flp-inspect versions <dir>` | Count projects per FL Studio version (`--json`) |
| `flp-inspect diff <old> <new>` | Compare BPM, plugins, and samples between two saves (`--json`) |
| `flp-inspect check <file>` | Exit with status `1` if a project references external sample paths |

## Examples

Inspect a single project:

```bash
flp-inspect path/to/beat.flp
flp-inspect path/to/beat.zip --json
```

```text
File      : Midnight_Drop.flp (flp, 1.84 MB)
FL Version: 24.2.1.4520
Tempo     : 128 BPM (96 PPQ, 18 channels)
Parser    : native-flp-stream

Plugins (4):
  - FabFilter Pro-Q 4
  - Fruity Limiter
  - Serum
  - Valhalla VintageVerb

Samples (2 total, 1 external):
  [ok]  Samples/Kick_909.wav
  [ext] C:\Users\Producer\Downloads\Snare_04.wav
```

Scan and filter a project library:

```bash
flp-inspect scan "D:\FL Studio\Projects"
flp-inspect scan "D:\FL Studio\Projects" --min-bpm 120 --max-bpm 135 --sort bpm
flp-inspect scan "D:\FL Studio\Projects" --plugin serum --csv > serum_projects.csv
flp-inspect scan "D:\FL Studio\Projects" --ext-only --md > external_audit.md
```

Audit plugins, tempos, versions, and external samples:

```bash
flp-inspect plugins "D:\FL Studio\Projects"
flp-inspect samples "D:\FL Studio\Projects" --strict
flp-inspect bpm "D:\FL Studio\Projects"
flp-inspect versions "D:\FL Studio\Projects"
```

Compare two revisions:

```bash
flp-inspect diff beat_v1.flp beat_v2.flp
flp-inspect diff beat_v1.flp beat_v2.flp --json
```

Check one project before sending it to a collaborator:

```bash
flp-inspect check path/to/beat.flp
```

## Rust library usage

```rust
use std::path::Path;
use flp_inspect::{
    audit_external_samples, diff_inspections, filter_by_bpm, inspect_project, scan_directory,
    summarize_bpm, summarize_plugins,
};

let a = inspect_project(Path::new("v1.flp"), None)?;
let b = inspect_project(Path::new("v2.flp"), None)?;
let diff = diff_inspections(&a, &b);
println!("{}", diff.summary);

let library = scan_directory(Path::new("projects"))?;
let top_plugins = summarize_plugins(&library);
let bpm_stats = summarize_bpm(&library);
let external_audit = audit_external_samples(&library);
let house = filter_by_bpm(library, Some(120.0), Some(132.0));
```

## Limitations

- Read-only. It never edits or resaves `.flp` files.
- Plugin detection combines `FLdt` event `201` strings with a UTF-8/UTF-16 scan for known VST and FL stock plugin names, so heavily obfuscated wrapper names may not be listed.

## License

MIT
