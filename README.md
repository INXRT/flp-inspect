<p align="center">
  <img src="assets/banner.svg" alt="flp-inspect banner" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/INXRT/flp-inspect/actions/workflows/ci.yml">
    <img src="https://github.com/INXRT/flp-inspect/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
  <a href="https://github.com/INXRT/flp-inspect/releases">
    <img src="https://img.shields.io/github/v/release/INXRT/flp-inspect?color=ff8514&label=release" alt="Latest release" />
  </a>
  <a href="https://github.com/INXRT/flp-inspect/releases">
    <img src="https://img.shields.io/github/downloads/INXRT/flp-inspect/total?color=2b313e&label=downloads" alt="Downloads" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-2b313e" alt="MIT License" />
  </a>
  <img src="https://img.shields.io/badge/rust-stable-ff8514" alt="Rust stable" />
</p>

<p align="center">
  Parses <code>FLhd</code> and <code>FLdt</code> binary chunks directly — no Python runtime and no FL Studio install needed.
  <br />
  <a href="#desktop-app">Desktop App</a> ·
  <a href="#install--build">Install</a> ·
  <a href="#cli-usage">CLI Commands</a> ·
  <a href="#rust-library">Rust Library</a>
</p>

<p align="center">
  <img src="assets/divider.svg" alt="" width="100%" />
</p>

<a id="features"></a>
<p>
  <img src="assets/header-features.svg" alt="Features" width="100%" />
</p>

| Area | What you get |
| :--- | :--- |
| **Project parsing** | Reads standalone `.flp` files and Zipped Loop Packages (`.zip`) |
| **Metadata** | Extracts BPM, PPQ, FL Studio version, channel count, title, and genre |
| **Plugins & samples** | Lists detected VST / FL stock plugins and flags external sample paths |
| **Folder scanning** | Recursively scans project folders while skipping `Backup/` and unrelated `.zip` archives |
| **Reports & export** | Table, `--json`, `--csv`, and `--md` output with BPM, plugin, external-only, and sort filters |
| **Library insights** | Ranks plugin usage (`plugins`), audits external WAVs (`samples`), summarizes tempo (`bpm`) and versions (`versions`) |
| **Diffing** | Compares tempo, plugins, and sample references between two saves (`diff`) |
| **Safety** | Strictly read-only — never edits or resaves project files |

<br />

<a id="desktop-app"></a>
<p>
  <img src="assets/header-desktop.svg" alt="Desktop App" width="100%" />
</p>

An optional standalone Windows GUI lives under `desktop/`, built with **Tauri v2** and **Microsoft Fluent UI v9** (`@fluentui/react-components`) in a dark charcoal and orange theme (with a light mode toggle).

<p align="center">
  <img src="assets/desktop-preview.png" alt="flp-inspect desktop app screenshot" width="820" />
</p>

- **Inspect** — open any `.flp` or `.zip`, check tempo, FL version, channels, plugins, and sample paths, reveal in Explorer, copy JSON
- **Library** — scan a projects folder, filter by BPM range, plugin name, or external-only samples, sort, export CSV or Markdown
- **Insights** — BPM distribution bars, FL Studio version breakdown, top plugins ranking, external sample audit
- **Diff** — compare two revisions side by side with added and removed plugins and samples

<br />

<a id="install--build"></a>
<p>
  <img src="assets/header-install.svg" alt="Install & Build" width="100%" />
</p>

### Prebuilt binaries (Windows)

Download from [Releases](https://github.com/INXRT/flp-inspect/releases):

- **`flp-inspect-desktop.exe`** — standalone Fluent UI desktop app
- **`flp-inspect.exe`** — command-line tool (place on your `PATH`)
- **`SHA256SUMS.txt`** — checksums to verify downloads

> **Edge / SmartScreen notice:** Release binaries are currently unsigned (free OSS code signing isn't wired up yet), so Microsoft Edge or Windows SmartScreen may show an *"isn't commonly downloaded"* or *"Windows protected your PC"* prompt. You can verify the SHA-256 hash against `SHA256SUMS.txt` (`Get-FileHash .\flp-inspect-desktop.exe -Algorithm SHA256`), build directly from source below, or choose **Keep → More info → Run anyway** if you trust the build.

### Build CLI from source

Requires a stable Rust toolchain.

```bash
cargo build --release
```

Output: `target/release/flp-inspect` (or `flp-inspect.exe` on Windows).

### Build desktop app

```bash
cd desktop
npm install
npx tauri build --no-bundle
```

Output: `desktop/src-tauri/target/release/flp-inspect-desktop.exe`.

<br />

<a id="cli-usage"></a>
<p>
  <img src="assets/header-cli.svg" alt="CLI Usage" width="100%" />
</p>

<p align="center">
  <img src="assets/cli-preview.png" alt="flp-inspect CLI output" width="760" />
</p>

| Command | Description |
| :--- | :--- |
| `flp-inspect <file>` | Inspect a single `.flp` or `.zip` file (`--json`) |
| `flp-inspect scan <dir>` | Scan a projects folder (`--min-bpm`, `--max-bpm`, `--plugin`, `--ext-only`, `--sort`, `--json`, `--csv`, `--md`) |
| `flp-inspect plugins <dir>` | Rank most-used plugins across a folder (`--json`) |
| `flp-inspect samples <dir>` | Audit external sample paths across a folder (`--strict`, `--json`) |
| `flp-inspect bpm <dir>` | Summarize tempo range, average, median, and buckets (`--json`) |
| `flp-inspect versions <dir>` | Count projects per FL Studio version (`--json`) |
| `flp-inspect diff <old> <new>` | Compare BPM, plugins, and samples between two saves (`--json`) |
| `flp-inspect check <file>` | Exit with status `1` if a project references external sample paths |

### Common workflows

```bash
# Inspect a single project or zipped loop package
flp-inspect path/to/beat.flp
flp-inspect path/to/beat.zip --json

# Scan and filter a project library
flp-inspect scan "D:\FL Studio\Projects"
flp-inspect scan "D:\FL Studio\Projects" --min-bpm 120 --max-bpm 135 --sort bpm
flp-inspect scan "D:\FL Studio\Projects" --plugin serum --csv > serum_projects.csv
flp-inspect scan "D:\FL Studio\Projects" --ext-only --md > external_audit.md

# Audit plugins, external samples, tempos, and FL versions
flp-inspect plugins "D:\FL Studio\Projects"
flp-inspect samples "D:\FL Studio\Projects" --strict
flp-inspect bpm "D:\FL Studio\Projects"
flp-inspect versions "D:\FL Studio\Projects"

# Compare two revisions or gate a single file before sharing
flp-inspect diff beat_v1.flp beat_v2.flp
flp-inspect diff beat_v1.flp beat_v2.flp --json
flp-inspect check path/to/beat.flp
```

<br />

<a id="rust-library"></a>
<p>
  <img src="assets/header-library.svg" alt="Rust Library" width="100%" />
</p>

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

<br />

<a id="notes"></a>
<p>
  <img src="assets/header-notes.svg" alt="Notes & License" width="100%" />
</p>

- Read-only. It never edits or resaves `.flp` files.
- Plugin detection combines `FLdt` event `201` strings with a UTF-8 / UTF-16 scan for known VST and FL stock plugin names, so heavily obfuscated wrapper names may not appear.

Released under the [MIT License](LICENSE).
