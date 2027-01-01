use std::fs;
use std::process::Command;

fn synthetic_flp(bpm_x1000: u32, plugin: &str, sample: Option<&str>) -> Vec<u8> {
    let mut events = Vec::new();
    events.push(156u8);
    events.extend_from_slice(&bpm_x1000.to_le_bytes());

    let mut plug_bytes = plugin.as_bytes().to_vec();
    plug_bytes.push(0);
    events.push(201u8);
    events.push(plug_bytes.len() as u8);
    events.extend_from_slice(&plug_bytes);

    if let Some(s) = sample {
        let mut s_bytes = s.as_bytes().to_vec();
        s_bytes.push(0);
        events.push(196u8);
        events.push(s_bytes.len() as u8);
        events.extend_from_slice(&s_bytes);
    }

    let mut out = Vec::new();
    out.extend_from_slice(b"FLhd");
    out.extend_from_slice(&6u32.to_le_bytes());
    out.extend_from_slice(&0i16.to_le_bytes());
    out.extend_from_slice(&10u16.to_le_bytes());
    out.extend_from_slice(&96u16.to_le_bytes());
    out.extend_from_slice(b"FLdt");
    out.extend_from_slice(&(events.len() as u32).to_le_bytes());
    out.extend_from_slice(&events);
    out
}

#[test]
fn cli_scan_csv_and_plugins_json() {
    let bin = env!("CARGO_BIN_EXE_flp-inspect");
    let dir = std::env::temp_dir().join(format!("flp_inspect_cli_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    fs::write(dir.join("one.flp"), synthetic_flp(128000, "Serum", None)).unwrap();
    fs::write(dir.join("two.flp"), synthetic_flp(132000, "Serum", None)).unwrap();

    let scan_out = Command::new(bin)
        .args(["scan", dir.to_str().unwrap(), "--csv"])
        .output()
        .unwrap();
    assert!(scan_out.status.success());
    let csv = String::from_utf8_lossy(&scan_out.stdout);
    assert!(csv.contains("relative_path,format,fl_version,bpm"));
    assert!(csv.contains("one.flp,flp,,128.00"));
    assert!(csv.contains("two.flp,flp,,132.00"));

    let plug_out = Command::new(bin)
        .args(["plugins", dir.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(plug_out.status.success());
    let json = String::from_utf8_lossy(&plug_out.stdout);
    assert!(json.contains("\"name\": \"Serum\""));
    assert!(json.contains("\"projectCount\": 2"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cli_check_exits_nonzero_on_external_sample() {
    let bin = env!("CARGO_BIN_EXE_flp-inspect");
    let dir = std::env::temp_dir().join(format!("flp_inspect_chk_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let ext_path = if cfg!(windows) {
        r"C:\Outside\Downloads\Snare.wav"
    } else {
        "/outside/downloads/snare.wav"
    };
    let flp = dir.join("external.flp");
    fs::write(&flp, synthetic_flp(124000, "Vital", Some(ext_path))).unwrap();

    let out = Command::new(bin)
        .args(["check", flp.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!out.status.success());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cli_prints_package_version() {
    let bin = env!("CARGO_BIN_EXE_flp-inspect");
    let out = Command::new(bin).arg("--version").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.trim().starts_with("flp-inspect "));
}

#[test]
fn cli_bpm_json_and_scan_markdown_sort() {
    let bin = env!("CARGO_BIN_EXE_flp-inspect");
    let dir = std::env::temp_dir().join(format!("flp_inspect_v04_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    fs::write(dir.join("slow.flp"), synthetic_flp(92000, "Vital", None)).unwrap();
    fs::write(dir.join("fast.flp"), synthetic_flp(148000, "Serum", None)).unwrap();

    let md_out = Command::new(bin)
        .args(["scan", dir.to_str().unwrap(), "--sort", "bpm", "--md"])
        .output()
        .unwrap();
    assert!(md_out.status.success());
    let md = String::from_utf8_lossy(&md_out.stdout);
    let fast_pos = md.find("fast.flp").unwrap();
    let slow_pos = md.find("slow.flp").unwrap();
    assert!(fast_pos < slow_pos);

    let bpm_out = Command::new(bin)
        .args(["bpm", dir.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(bpm_out.status.success());
    let bpm_json = String::from_utf8_lossy(&bpm_out.stdout);
    assert!(bpm_json.contains("\"countedProjects\": 2"));
    assert!(bpm_json.contains("\"minBpm\": 92.0"));
    assert!(bpm_json.contains("\"maxBpm\": 148.0"));

    let _ = fs::remove_dir_all(&dir);
}
