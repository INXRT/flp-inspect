# flp-inspect

A small read-only Rust CLI and library for inspecting FL Studio `.flp` files and `.zip` Zipped Loop Packages.

It parses `FLhd` and `FLdt` binary chunks directly (no Python or FL Studio install required) to extract tempo, PPQ, FL version, channel count, plugins, and audio sample references.

## What it does

- Reads standalone `.flp` files and `.zip` loop packages
- Extracts BPM, PPQ, channel count, FL version, title, and genre
- Lists detected VST and FL stock plugins
- Flags external sample paths that point outside the project directory
- Recursively scans project folders (`scan`) with BPM/plugin filtering, sorting, and table / `--json` / `--csv` / `--md` output
- Ranks most-used plugins across a beat library (`plugins`)
- Audits external sample paths across a whole folder (`samples`)
- Computes tempo distribution stats (`bpm`) and FL Studio version counts (`versions`)
- Diffs two `.flp` or `.zip` revisions (`diff`)

## Build

```bash
cargo build --release
```

## Desktop UI (optional)

A standalone desktop app is included under `desktop/`, built with Tauri v2 and Microsoft Fluent UI v9 (`@fluentui/react-components`). It wraps the same read-only `flp-inspect` crate with four tabs:

- **Inspect**: open any `.flp` or `.zip` file, view tempo/FL version/channels/plugins/sample paths, copy JSON
- **Library**: scan a projects folder, filter by BPM range/plugin/external samples, sort, export CSV or Markdown
- **Insights**: BPM distribution bars, FL Studio version counts, plugin usage ranking, external sample audit
- **Diff**: compare two `.flp` or `.zip` revisions side by side

```bash
cd desktop
npm install
npx tauri build --no-bundle
```

## Usage

Inspect a single project file or zipped loop package:

```bash
flp-inspect path/to/beat.flp
flp-inspect path/to/beat.zip --json
```

Scan a folder of FL Studio projects (skips `Backup/` and unrelated `.zip` archives):

```bash
flp-inspect scan "D:\FL Studio\Projects"
flp-inspect scan "D:\FL Studio\Projects" --min-bpm 120 --max-bpm 135 --sort bpm
flp-inspect scan "D:\FL Studio\Projects" --plugin serum --csv > serum_projects.csv
flp-inspect scan "D:\FL Studio\Projects" --md > catalog.md
```

Rank plugins used across a project library:

```bash
flp-inspect plugins "D:\FL Studio\Projects"
flp-inspect plugins "D:\FL Studio\Projects" --json
```

Audit external sample paths across a directory (`--strict` exits with code `1` if any external paths are found):

```bash
flp-inspect samples "D:\FL Studio\Projects"
flp-inspect samples "D:\FL Studio\Projects" --strict
```

Tempo distribution and FL Studio version summary:

```bash
flp-inspect bpm "D:\FL Studio\Projects"
flp-inspect versions "D:\FL Studio\Projects"
```

Diff two revisions:

```bash
flp-inspect diff beat_v1.flp beat_v2.flp
flp-inspect diff beat_v1.flp beat_v2.flp --json
```

Check a single project for external sample paths (exits with status `1` if any sample points outside the project folder):

```bash
flp-inspect check path/to/beat.flp
```

Example output:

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

## Library usage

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

- Read-only. It never modifies `.flp` files.
- Plugin detection combines `FLdt` event `201` strings with a UTF-8/UTF-16 fallback scan for common VST and FL stock names, so heavily obfuscated wrapper names may not appear.

## License

MIT
