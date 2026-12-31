# flp-inspect

A small read-only Rust CLI and library for inspecting FL Studio `.flp` files and `.zip` Zipped Loop Packages.

It parses `FLhd` and `FLdt` binary chunks directly (no Python or FL Studio install required) to extract tempo, PPQ, FL version, channel count, plugins, and audio sample references.

## What it does

- Reads standalone `.flp` files and `.zip` loop packages
- Extracts BPM, PPQ, channel count, FL version, title, and genre
- Lists detected VST and FL stock plugins
- Flags external sample paths that point outside the project directory
- Diffs two `.flp` or `.zip` revisions (BPM changes, added/removed plugins, added/removed samples)
- Outputs plain text or `--json`

## Build

```bash
cargo build --release
```

## Usage

Inspect a project file or zipped loop package:

```bash
flp-inspect path/to/beat.flp
flp-inspect path/to/beat.zip --json
```

Diff two revisions:

```bash
flp-inspect diff beat_v1.flp beat_v2.flp
flp-inspect diff beat_v1.flp beat_v2.flp --json
```

Check for external sample paths (exits with status `1` if any sample points outside the project folder):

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
use flp_inspect::{diff_inspections, inspect_project};

let a = inspect_project(Path::new("v1.flp"), None)?;
let b = inspect_project(Path::new("v2.flp"), None)?;
let diff = diff_inspections(&a, &b);
println!("{}", diff.summary);
```

## Limitations

- Read-only. It never modifies `.flp` files.
- Plugin detection combines `FLdt` event `201` strings with a UTF-8/UTF-16 fallback scan for common VST and FL stock names, so heavily obfuscated wrapper names may not appear.

## License

MIT
