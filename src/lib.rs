use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

const KNOWN_PLUGINS: &[&str] = &[
    "Serum",
    "Vital",
    "Sylenth1",
    "Omnisphere",
    "Kontakt",
    "Massive",
    "Massive X",
    "Diva",
    "Pigments",
    "Phase Plant",
    "Spire",
    "Nexus",
    "Analog Lab",
    "FabFilter Pro-Q 3",
    "FabFilter Pro-Q 4",
    "FabFilter Pro-L 2",
    "FabFilter Saturn 2",
    "Valhalla VintageVerb",
    "ValhallaRoom",
    "ValhallaSupermassive",
    "RC-20",
    "Decapitator",
    "OTT",
    "SOOTHE2",
    "Ozone",
    "ElectraX",
    "Purity",
    "Xpand!2",
    "Zenology",
    "Keyscape",
    "Trilian",
    "HalfTime",
    "ShaperBox",
    "Portal",
    "Thermal",
    "Effectrix",
    "Kickstart",
    "Sausage Fattener",
    "Auto-Tune",
    "Melodyne",
    "Arcade",
    "Scaler",
    "Serato Sample",
    "Fruity Parametric EQ 2",
    "Fruity Limiter",
    "Fruity Reverb 2",
    "Fruity Convolver",
    "Fruity Soft Clipper",
    "Fruity Blood Overdrive",
    "Fruity Delay 3",
    "LuxeVerb",
    "Kepler",
    "Gross Beat",
    "Edison",
    "Patcher",
    "Sytrus",
    "Harmor",
    "FLEX",
    "Maximus",
    "Soundgoodizer",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleReference {
    pub raw_path: String,
    pub file_name: String,
    pub is_external: bool,
    pub exists_on_disk: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlpInspection {
    pub file_name: String,
    pub file_size: u64,
    pub project_format: String,
    pub embedded_flp_name: Option<String>,
    pub fl_version: Option<String>,
    pub title: Option<String>,
    pub genre: Option<String>,
    pub bpm: Option<f64>,
    pub ppq: Option<u16>,
    pub channel_count: Option<u16>,
    pub plugins: Vec<String>,
    pub samples: Vec<SampleReference>,
    pub external_sample_count: usize,
    pub parser_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlpDiff {
    pub summary: String,
    pub bpm_from: Option<f64>,
    pub bpm_to: Option<f64>,
    pub added_samples: Vec<String>,
    pub removed_samples: Vec<String>,
    pub added_plugins: Vec<String>,
    pub removed_plugins: Vec<String>,
}

/// Returns true if `path` is a `.zip` archive containing an FL Studio `.flp` file.
pub fn is_fl_project_zip(path: &Path) -> bool {
    let is_zip_ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case("zip"))
        .unwrap_or(false);
    if !is_zip_ext || !path.is_file() {
        return false;
    }

    let Ok(file) = File::open(path) else {
        return false;
    };
    let Ok(archive) = zip::ZipArchive::new(file) else {
        return false;
    };

    for i in 0..archive.len() {
        if let Some(name) = archive.name_for_index(i) {
            if name.to_lowercase().ends_with(".flp") {
                return true;
            }
        }
    }
    false
}

fn decode_flp_string(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    let looks_utf16 = bytes.len() >= 4
        && bytes.len() % 2 == 0
        && bytes.iter().skip(1).step_by(2).filter(|&&b| b == 0).count() * 2 >= bytes.len() / 2;

    if looks_utf16 {
        let u16s: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|&v| v != 0)
            .collect();
        String::from_utf16_lossy(&u16s).trim().to_string()
    } else {
        let trimmed = match bytes.iter().position(|&b| b == 0) {
            Some(idx) => &bytes[..idx],
            None => bytes,
        };
        String::from_utf8_lossy(trimmed).trim().to_string()
    }
}

fn read_vlq(data: &[u8], pos: &mut usize) -> Option<usize> {
    let mut value: usize = 0;
    let mut shift = 0;
    while *pos < data.len() {
        let byte = data[*pos];
        *pos += 1;
        value |= ((byte & 0x7F) as usize) << shift;
        if (byte & 0x80) == 0 {
            return Some(value);
        }
        shift += 7;
        if shift > 28 {
            return None;
        }
    }
    None
}

fn looks_like_audio_path(s: &str) -> bool {
    let lower = s.to_lowercase();
    lower.ends_with(".wav")
        || lower.ends_with(".mp3")
        || lower.ends_with(".flac")
        || lower.ends_with(".ogg")
        || lower.ends_with(".aiff")
        || lower.ends_with(".aif")
}

fn build_sample_ref(
    raw_path: &str,
    project_root: Option<&Path>,
    bundled_zip_names: &BTreeSet<String>,
) -> SampleReference {
    let cleaned = raw_path.trim().trim_matches('"').to_string();
    let p = PathBuf::from(&cleaned);
    let file_name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| cleaned.clone());

    if bundled_zip_names.contains(&file_name.to_lowercase()) {
        return SampleReference {
            raw_path: cleaned,
            file_name,
            is_external: false,
            exists_on_disk: true,
        };
    }

    let (is_external, exists_on_disk) = if let Some(root) = project_root {
        let root_canon = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        if p.is_absolute() {
            let exists = p.is_file();
            let p_canon = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
            let inside = p_canon.starts_with(&root_canon);
            (!inside, exists)
        } else {
            let joined = root.join(&cleaned);
            let in_samples = root.join("Samples").join(&file_name);
            let exists = joined.is_file() || in_samples.is_file();
            (false, exists)
        }
    } else {
        (p.is_absolute(), p.is_file())
    };

    SampleReference {
        raw_path: cleaned,
        file_name,
        is_external,
        exists_on_disk,
    }
}

fn scan_fallback_plugins_and_samples(
    raw: &[u8],
    plugins: &mut BTreeSet<String>,
    sample_paths: &mut BTreeSet<String>,
) {
    let mut ascii_buf = String::with_capacity(raw.len().min(512_000));
    for &b in raw.iter().take(2_000_000) {
        if (0x20..=0x7E).contains(&b) {
            ascii_buf.push(b as char);
        } else {
            ascii_buf.push('\n');
        }
    }

    let mut utf16_buf = String::new();
    for pair in raw.chunks_exact(2).take(1_000_000) {
        let ch = u16::from_le_bytes([pair[0], pair[1]]);
        if (0x20..=0x7E).contains(&ch) {
            utf16_buf.push(ch as u8 as char);
        } else {
            utf16_buf.push('\n');
        }
    }

    let combined_lower = format!("{}\n{}", ascii_buf, utf16_buf).to_lowercase();
    for &plug in KNOWN_PLUGINS {
        if combined_lower.contains(&plug.to_lowercase()) {
            plugins.insert(plug.to_string());
        }
    }

    for source in [&ascii_buf, &utf16_buf] {
        for line in source.lines() {
            let trimmed = line.trim();
            if trimmed.len() >= 6 && trimmed.len() <= 260 && looks_like_audio_path(trimmed) {
                if trimmed.contains('\\') || trimmed.contains('/') || !trimmed.contains(' ') {
                    sample_paths.insert(trimmed.to_string());
                }
            }
        }
    }
}

fn inspect_flp_bytes(
    raw: &[u8],
    file_name: String,
    file_size: u64,
    project_format: String,
    embedded_flp_name: Option<String>,
    project_root: Option<&Path>,
    bundled_zip_samples: Vec<String>,
) -> FlpInspection {
    let mut fl_version: Option<String> = None;
    let mut title: Option<String> = None;
    let mut genre: Option<String> = None;
    let mut bpm: Option<f64> = None;
    let mut ppq: Option<u16> = None;
    let mut channel_count: Option<u16> = None;
    let mut plugins: BTreeSet<String> = BTreeSet::new();
    let mut sample_paths: BTreeSet<String> = BTreeSet::new();
    let mut parser_mode = if project_format == "zip" {
        "zip-binary-fallback".to_string()
    } else {
        "binary-fallback".to_string()
    };

    if raw.len() >= 22 && &raw[0..4] == b"FLhd" {
        let header_len = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]) as usize;
        if header_len >= 6 && raw.len() >= 8 + header_len + 8 {
            channel_count = Some(u16::from_le_bytes([raw[10], raw[11]]));
            ppq = Some(u16::from_le_bytes([raw[12], raw[13]]));

            let data_chunk_start = 8 + header_len;
            if &raw[data_chunk_start..data_chunk_start + 4] == b"FLdt" {
                parser_mode = if project_format == "zip" {
                    "native-flp-zip-stream".to_string()
                } else {
                    "native-flp-stream".to_string()
                };
                let data_len = u32::from_le_bytes([
                    raw[data_chunk_start + 4],
                    raw[data_chunk_start + 5],
                    raw[data_chunk_start + 6],
                    raw[data_chunk_start + 7],
                ]) as usize;
                let mut pos = data_chunk_start + 8;
                let end = (pos + data_len).min(raw.len());

                while pos < end {
                    let event_id = raw[pos];
                    pos += 1;

                    if event_id < 64 {
                        if pos + 1 > end {
                            break;
                        }
                        pos += 1;
                    } else if event_id < 128 {
                        if pos + 2 > end {
                            break;
                        }
                        let val = u16::from_le_bytes([raw[pos], raw[pos + 1]]);
                        pos += 2;
                        if event_id == 66 && bpm.is_none() && (20..=400).contains(&val) {
                            bpm = Some(val as f64);
                        }
                    } else if event_id < 192 {
                        if pos + 4 > end {
                            break;
                        }
                        let val = u32::from_le_bytes([
                            raw[pos],
                            raw[pos + 1],
                            raw[pos + 2],
                            raw[pos + 3],
                        ]);
                        pos += 4;
                        if event_id == 156 {
                            let parsed_bpm = (val as f64) / 1000.0;
                            if (10.0..=999.0).contains(&parsed_bpm) {
                                bpm = Some((parsed_bpm * 100.0).round() / 100.0);
                            }
                        }
                    } else {
                        let Some(len) = read_vlq(raw, &mut pos) else {
                            break;
                        };
                        if pos + len > end {
                            break;
                        }
                        let slice = &raw[pos..pos + len];
                        pos += len;

                        match event_id {
                            194 => {
                                let s = decode_flp_string(slice);
                                if !s.is_empty() {
                                    title = Some(s);
                                }
                            }
                            196 => {
                                let s = decode_flp_string(slice);
                                if !s.is_empty() && looks_like_audio_path(&s) {
                                    sample_paths.insert(s);
                                }
                            }
                            199 => {
                                let s = decode_flp_string(slice);
                                if !s.is_empty() {
                                    fl_version = Some(s);
                                }
                            }
                            201 => {
                                let s = decode_flp_string(slice);
                                if !s.is_empty() && s.len() <= 64 {
                                    plugins.insert(s);
                                }
                            }
                            206 => {
                                let s = decode_flp_string(slice);
                                if !s.is_empty() {
                                    genre = Some(s);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    scan_fallback_plugins_and_samples(raw, &mut plugins, &mut sample_paths);

    let mut bundled_zip_names: BTreeSet<String> = BTreeSet::new();
    for entry_path in bundled_zip_samples {
        let base = Path::new(&entry_path)
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !base.is_empty() {
            bundled_zip_names.insert(base);
        }
        sample_paths.insert(format!("zip://{}", entry_path));
    }

    let mut seen_names: BTreeSet<String> = BTreeSet::new();
    let mut samples: Vec<SampleReference> = Vec::new();
    for raw_p in sample_paths.into_iter().take(200) {
        let clean_display = raw_p.strip_prefix("zip://").unwrap_or(&raw_p);
        let sref = build_sample_ref(clean_display, project_root, &bundled_zip_names);
        let key = sref.file_name.to_lowercase();
        if seen_names.insert(key) {
            samples.push(sref);
        }
    }

    let external_sample_count = samples.iter().filter(|s| s.is_external).count();

    FlpInspection {
        file_name,
        file_size,
        project_format,
        embedded_flp_name,
        fl_version,
        title,
        genre,
        bpm,
        ppq,
        channel_count,
        plugins: plugins.into_iter().collect(),
        samples,
        external_sample_count,
        parser_mode,
    }
}

/// Inspects a standalone `.flp` file or an FL Studio Zipped Loop Package (`.zip`).
pub fn inspect_project(
    project_path: &Path,
    project_root: Option<&Path>,
) -> Result<FlpInspection, String> {
    let ext = project_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    let file_name = project_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "project.flp".into());
    let file_size = fs::metadata(project_path).map(|m| m.len()).unwrap_or(0);
    let effective_root = project_root.or_else(|| project_path.parent());

    if ext == "zip" {
        let file = File::open(project_path)
            .map_err(|e| format!("Could not open .zip project: {}", e))?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| format!("Invalid .zip archive: {}", e))?;

        let mut flp_index: Option<usize> = None;
        let mut embedded_flp_name: Option<String> = None;
        let mut bundled_audio: Vec<String> = Vec::new();

        for i in 0..archive.len() {
            if let Some(name) = archive.name_for_index(i) {
                let lower = name.to_lowercase();
                if lower.ends_with(".flp") && flp_index.is_none() {
                    flp_index = Some(i);
                    embedded_flp_name = Some(name.to_string());
                } else if looks_like_audio_path(&lower) {
                    bundled_audio.push(name.to_string());
                }
            }
        }

        let idx = flp_index.ok_or_else(|| {
            format!(
                "Archive '{}' does not contain an FL Studio .flp file",
                file_name
            )
        })?;

        let mut flp_bytes = Vec::new();
        {
            let mut flp_entry = archive
                .by_index(idx)
                .map_err(|e| format!("Failed reading .flp inside .zip: {}", e))?;
            flp_entry
                .read_to_end(&mut flp_bytes)
                .map_err(|e| format!("Failed decompressing .flp inside .zip: {}", e))?;
        }

        return Ok(inspect_flp_bytes(
            &flp_bytes,
            file_name,
            file_size,
            "zip".to_string(),
            embedded_flp_name,
            effective_root,
            bundled_audio,
        ));
    }

    let raw = fs::read(project_path).map_err(|e| format!("Could not read .flp file: {}", e))?;
    Ok(inspect_flp_bytes(
        &raw,
        file_name,
        file_size,
        "flp".to_string(),
        None,
        effective_root,
        Vec::new(),
    ))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScannedProject {
    pub relative_path: String,
    pub inspection: FlpInspection,
}

fn collect_project_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if name.starts_with('.') || name.eq_ignore_ascii_case("Backup") {
                continue;
            }
            collect_project_files(&path, out);
            continue;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();
        if ext == "flp" || (ext == "zip" && is_fl_project_zip(&path)) {
            out.push(path);
        }
    }
}

/// Recursively finds and inspects all `.flp` files and valid FL Studio `.zip` packages under `root`.
pub fn scan_directory(root: &Path) -> Result<Vec<ScannedProject>, String> {
    if !root.is_dir() {
        return Err(format!("Directory does not exist: {}", root.display()));
    }
    let mut paths = Vec::new();
    collect_project_files(root, &mut paths);
    paths.sort();

    let mut results = Vec::new();
    for p in paths {
        let rel = p
            .strip_prefix(root)
            .unwrap_or(&p)
            .to_string_lossy()
            .replace('\\', "/");
        if let Ok(inspection) = inspect_project(&p, p.parent()) {
            results.push(ScannedProject {
                relative_path: rel,
                inspection,
            });
        }
    }
    Ok(results)
}

fn csv_escape(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Formats a list of scanned FL Studio projects as RFC-4180 CSV.
pub fn format_scan_csv(items: &[ScannedProject]) -> String {
    let mut out = String::from(
        "relative_path,format,fl_version,bpm,ppq,channels,plugin_count,sample_count,external_samples,plugins\n",
    );
    for item in items {
        let info = &item.inspection;
        let row = [
            csv_escape(&item.relative_path),
            csv_escape(&info.project_format),
            csv_escape(info.fl_version.as_deref().unwrap_or("")),
            info.bpm.map(|b| format!("{:.2}", b)).unwrap_or_default(),
            info.ppq.map(|p| p.to_string()).unwrap_or_default(),
            info.channel_count.map(|c| c.to_string()).unwrap_or_default(),
            info.plugins.len().to_string(),
            info.samples.len().to_string(),
            info.external_sample_count.to_string(),
            csv_escape(&info.plugins.join("; ")),
        ];
        out.push_str(&row.join(","));
        out.push('\n');
    }
    out
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PluginUsageStat {
    pub name: String,
    pub project_count: usize,
}

/// Counts how many projects in `items` reference each plugin, sorted by frequency descending.
pub fn summarize_plugins(items: &[ScannedProject]) -> Vec<PluginUsageStat> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for item in items {
        let unique: BTreeSet<&String> = item.inspection.plugins.iter().collect();
        for plug in unique {
            *counts.entry(plug.clone()).or_insert(0) += 1;
        }
    }
    let mut list: Vec<PluginUsageStat> = counts
        .into_iter()
        .map(|(name, project_count)| PluginUsageStat { name, project_count })
        .collect();
    list.sort_by(|a, b| {
        b.project_count
            .cmp(&a.project_count)
            .then_with(|| a.name.cmp(&b.name))
    });
    list
}

/// Filters scanned projects to those within an optional inclusive `[min_bpm, max_bpm]` tempo range.
pub fn filter_by_bpm(
    items: Vec<ScannedProject>,
    min_bpm: Option<f64>,
    max_bpm: Option<f64>,
) -> Vec<ScannedProject> {
    if min_bpm.is_none() && max_bpm.is_none() {
        return items;
    }
    items
        .into_iter()
        .filter(|item| {
            let Some(bpm) = item.inspection.bpm else {
                return false;
            };
            if let Some(lo) = min_bpm {
                if bpm < lo {
                    return false;
                }
            }
            if let Some(hi) = max_bpm {
                if bpm > hi {
                    return false;
                }
            }
            true
        })
        .collect()
}

/// Filters scanned projects to those referencing a plugin matching `query` (case-insensitive substring).
pub fn filter_by_plugin(items: Vec<ScannedProject>, query: Option<&str>) -> Vec<ScannedProject> {
    let Some(raw) = query else {
        return items;
    };
    let needle = raw.trim().to_lowercase();
    if needle.is_empty() {
        return items;
    }
    items
        .into_iter()
        .filter(|item| {
            item.inspection
                .plugins
                .iter()
                .any(|p| p.to_lowercase().contains(&needle))
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalSampleAuditItem {
    pub relative_path: String,
    pub external_samples: Vec<String>,
}

/// Returns every project in `items` that references at least one external sample path.
pub fn audit_external_samples(items: &[ScannedProject]) -> Vec<ExternalSampleAuditItem> {
    items
        .iter()
        .filter_map(|item| {
            let ext: Vec<String> = item
                .inspection
                .samples
                .iter()
                .filter(|s| s.is_external)
                .map(|s| s.raw_path.clone())
                .collect();
            if ext.is_empty() {
                None
            } else {
                Some(ExternalSampleAuditItem {
                    relative_path: item.relative_path.clone(),
                    external_samples: ext,
                })
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BpmBucket {
    pub label: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BpmSummary {
    pub counted_projects: usize,
    pub min_bpm: Option<f64>,
    pub max_bpm: Option<f64>,
    pub mean_bpm: Option<f64>,
    pub median_bpm: Option<f64>,
    pub buckets: Vec<BpmBucket>,
}

/// Computes tempo distribution metrics (min, max, mean, median, and tempo buckets) across projects.
pub fn summarize_bpm(items: &[ScannedProject]) -> BpmSummary {
    let mut bpms: Vec<f64> = items.iter().filter_map(|i| i.inspection.bpm).collect();
    bpms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    if bpms.is_empty() {
        return BpmSummary {
            counted_projects: 0,
            min_bpm: None,
            max_bpm: None,
            mean_bpm: None,
            median_bpm: None,
            buckets: Vec::new(),
        };
    }

    let n = bpms.len();
    let min_bpm = Some(bpms[0]);
    let max_bpm = Some(bpms[n - 1]);
    let mean = bpms.iter().sum::<f64>() / (n as f64);
    let median = if n % 2 == 1 {
        bpms[n / 2]
    } else {
        (bpms[n / 2 - 1] + bpms[n / 2]) / 2.0
    };

    let ranges = [
        ("< 90", 0.0, 90.0),
        ("90-109", 90.0, 110.0),
        ("110-129", 110.0, 130.0),
        ("130-149", 130.0, 150.0),
        ("150-169", 150.0, 170.0),
        ("170+", 170.0, f64::INFINITY),
    ];

    let buckets = ranges
        .iter()
        .map(|(label, lo, hi)| {
            let count = bpms.iter().filter(|&&b| b >= *lo && b < *hi).count();
            BpmBucket {
                label: (*label).to_string(),
                count,
            }
        })
        .collect();

    BpmSummary {
        counted_projects: n,
        min_bpm,
        max_bpm,
        mean_bpm: Some((mean * 100.0).round() / 100.0),
        median_bpm: Some((median * 100.0).round() / 100.0),
        buckets,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FlVersionStat {
    pub fl_version: String,
    pub project_count: usize,
}

/// Groups scanned projects by FL Studio version string, sorted by frequency descending.
pub fn summarize_fl_versions(items: &[ScannedProject]) -> Vec<FlVersionStat> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for item in items {
        let ver = item
            .inspection
            .fl_version
            .clone()
            .unwrap_or_else(|| "unknown".to_string());
        *counts.entry(ver).or_insert(0) += 1;
    }
    let mut list: Vec<FlVersionStat> = counts
        .into_iter()
        .map(|(fl_version, project_count)| FlVersionStat {
            fl_version,
            project_count,
        })
        .collect();
    list.sort_by(|a, b| {
        b.project_count
            .cmp(&a.project_count)
            .then_with(|| a.fl_version.cmp(&b.fl_version))
    });
    list
}

/// Sorts scanned projects by `"name"`, `"bpm"`, `"size"`, or `"plugins"`.
pub fn sort_scanned_projects(items: &mut [ScannedProject], by: &str) {
    match by.trim().to_lowercase().as_str() {
        "bpm" => items.sort_by(|a, b| {
            let ba = a.inspection.bpm.unwrap_or(-1.0);
            let bb = b.inspection.bpm.unwrap_or(-1.0);
            bb.partial_cmp(&ba)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.relative_path.cmp(&b.relative_path))
        }),
        "size" => items.sort_by(|a, b| {
            b.inspection
                .file_size
                .cmp(&a.inspection.file_size)
                .then_with(|| a.relative_path.cmp(&b.relative_path))
        }),
        "plugins" => items.sort_by(|a, b| {
            b.inspection
                .plugins
                .len()
                .cmp(&a.inspection.plugins.len())
                .then_with(|| a.relative_path.cmp(&b.relative_path))
        }),
        _ => items.sort_by(|a, b| a.relative_path.cmp(&b.relative_path)),
    }
}

/// Formats scanned projects as a GitHub-flavored Markdown table.
pub fn format_scan_markdown(items: &[ScannedProject]) -> String {
    let mut out = String::from(
        "| Project | Format | BPM | Plugins | External WAVs |\n|---|---|---:|---:|---:|\n",
    );
    for item in items {
        let info = &item.inspection;
        let path = item.relative_path.replace('|', "\\|");
        let bpm = info
            .bpm
            .map(|b| format!("{:.1}", b))
            .unwrap_or_else(|| "-".to_string());
        out.push_str(&format!(
            "| `{}` | {} | {} | {} | {} |\n",
            path,
            info.project_format,
            bpm,
            info.plugins.len(),
            info.external_sample_count
        ));
    }
    out
}

/// Filters scanned projects to those referencing at least one external sample path.
pub fn filter_by_external_only(items: Vec<ScannedProject>, ext_only: bool) -> Vec<ScannedProject> {
    if !ext_only {
        return items;
    }
    items
        .into_iter()
        .filter(|item| item.inspection.external_sample_count > 0)
        .collect()
}

pub fn diff_inspections(old: &FlpInspection, new: &FlpInspection) -> FlpDiff {
    let old_samples: BTreeSet<String> = old.samples.iter().map(|s| s.file_name.clone()).collect();
    let new_samples: BTreeSet<String> = new.samples.iter().map(|s| s.file_name.clone()).collect();
    let old_plugins: BTreeSet<String> = old.plugins.iter().cloned().collect();
    let new_plugins: BTreeSet<String> = new.plugins.iter().cloned().collect();

    let added_samples: Vec<String> = new_samples.difference(&old_samples).cloned().collect();
    let removed_samples: Vec<String> = old_samples.difference(&new_samples).cloned().collect();
    let added_plugins: Vec<String> = new_plugins.difference(&old_plugins).cloned().collect();
    let removed_plugins: Vec<String> = old_plugins.difference(&new_plugins).cloned().collect();

    let mut parts = Vec::new();
    if let (Some(a), Some(b)) = (old.bpm, new.bpm) {
        if (a - b).abs() > 0.01 {
            parts.push(format!("BPM {} -> {}", a, b));
        }
    }
    if !added_samples.is_empty() {
        parts.push(format!("+{} sample(s)", added_samples.len()));
    }
    if !removed_samples.is_empty() {
        parts.push(format!("-{} sample(s)", removed_samples.len()));
    }
    if !added_plugins.is_empty() {
        parts.push(format!("+{}", added_plugins.join(", ")));
    }
    if !removed_plugins.is_empty() {
        parts.push(format!("-{}", removed_plugins.join(", ")));
    }
    if parts.is_empty() {
        parts.push("Arrangement, MIDI, or mixer automation updated".to_string());
    }

    FlpDiff {
        summary: parts.join(" | "),
        bpm_from: old.bpm,
        bpm_to: new.bpm,
        added_samples,
        removed_samples,
        added_plugins,
        removed_plugins,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn make_synthetic_flp(bpm_x1000: u32, plugin: &str, sample: Option<&str>) -> Vec<u8> {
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
        out.extend_from_slice(&12u16.to_le_bytes());
        out.extend_from_slice(&96u16.to_le_bytes());
        out.extend_from_slice(b"FLdt");
        out.extend_from_slice(&(events.len() as u32).to_le_bytes());
        out.extend_from_slice(&events);
        out
    }

    #[test]
    fn parses_zip_loop_package_and_skips_unrelated_zip() {
        let tmp = std::env::temp_dir().join("flp_inspect_zip_test");
        let _ = fs::create_dir_all(&tmp);

        let fl_zip = tmp.join("Session_Pack.zip");
        {
            let f = File::create(&fl_zip).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = SimpleFileOptions::default();
            zw.start_file("Session_Pack.flp", opts).unwrap();
            zw.write_all(&make_synthetic_flp(128000, "Serum", None))
                .unwrap();
            zw.start_file("Kick_909.wav", opts).unwrap();
            zw.write_all(b"RIFFdemo").unwrap();
            zw.finish().unwrap();
        }
        assert!(is_fl_project_zip(&fl_zip));

        let info = inspect_project(&fl_zip, Some(&tmp)).unwrap();
        assert_eq!(info.project_format, "zip");
        assert_eq!(info.bpm, Some(128.0));
        assert_eq!(info.ppq, Some(96));
        assert_eq!(info.channel_count, Some(12));
        assert!(info.plugins.iter().any(|p| p == "Serum"));
        assert!(info.samples.iter().any(|s| s.file_name == "Kick_909.wav" && !s.is_external));
        assert_eq!(info.external_sample_count, 0);

        let other_zip = tmp.join("notes.zip");
        {
            let f = File::create(&other_zip).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = SimpleFileOptions::default();
            zw.start_file("readme.txt", opts).unwrap();
            zw.write_all(b"plain archive").unwrap();
            zw.finish().unwrap();
        }
        assert!(!is_fl_project_zip(&other_zip));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn diffs_two_flp_revisions() {
        let tmp = std::env::temp_dir().join("flp_inspect_diff_test");
        let _ = fs::create_dir_all(&tmp);

        let a_path = tmp.join("v1.flp");
        let b_path = tmp.join("v2.flp");
        fs::write(&a_path, make_synthetic_flp(124000, "Serum", Some("Samples/Kick.wav"))).unwrap();
        fs::write(&b_path, make_synthetic_flp(130000, "Vital", Some("Samples/Snare.wav"))).unwrap();

        let a = inspect_project(&a_path, Some(&tmp)).unwrap();
        let b = inspect_project(&b_path, Some(&tmp)).unwrap();
        let diff = diff_inspections(&a, &b);

        assert_eq!(diff.bpm_from, Some(124.0));
        assert_eq!(diff.bpm_to, Some(130.0));
        assert_eq!(diff.added_plugins, vec!["Vital".to_string()]);
        assert_eq!(diff.removed_plugins, vec!["Serum".to_string()]);
        assert_eq!(diff.added_samples, vec!["Snare.wav".to_string()]);
        assert_eq!(diff.removed_samples, vec!["Kick.wav".to_string()]);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scans_directory_recursively_and_skips_backups() {
        let tmp = std::env::temp_dir().join("flp_inspect_scan_test");
        let _ = fs::remove_dir_all(&tmp);
        let sub = tmp.join("ProjectA");
        let backup = sub.join("Backup");
        fs::create_dir_all(&backup).unwrap();

        fs::write(sub.join("beat.flp"), make_synthetic_flp(140000, "Serum", None)).unwrap();
        fs::write(backup.join("autosave.flp"), make_synthetic_flp(140000, "Serum", None)).unwrap();

        let scanned = scan_directory(&tmp).unwrap();
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].relative_path, "ProjectA/beat.flp");
        assert_eq!(scanned[0].inspection.bpm, Some(140.0));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn formats_scan_results_as_escaped_csv() {
        let tmp = std::env::temp_dir().join("flp_inspect_csv_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("Night, Mix.flp"), make_synthetic_flp(126000, "Serum", None)).unwrap();

        let scanned = scan_directory(&tmp).unwrap();
        let csv = format_scan_csv(&scanned);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("relative_path,format,"));
        assert!(lines[1].starts_with("\"Night, Mix.flp\",flp,,126.00,96,12,"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn summarizes_plugin_usage_across_projects() {
        let tmp = std::env::temp_dir().join("flp_inspect_plugins_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("a.flp"), make_synthetic_flp(120000, "Serum", None)).unwrap();
        fs::write(tmp.join("b.flp"), make_synthetic_flp(122000, "Serum", None)).unwrap();
        fs::write(tmp.join("c.flp"), make_synthetic_flp(128000, "Vital", None)).unwrap();

        let scanned = scan_directory(&tmp).unwrap();
        let stats = summarize_plugins(&scanned);
        assert_eq!(stats[0], PluginUsageStat { name: "Serum".into(), project_count: 2 });
        assert_eq!(stats[1], PluginUsageStat { name: "Vital".into(), project_count: 1 });

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn filters_projects_by_bpm_range() {
        let tmp = std::env::temp_dir().join("flp_inspect_bpm_filter_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("slow.flp"), make_synthetic_flp(88000, "Serum", None)).unwrap();
        fs::write(tmp.join("house.flp"), make_synthetic_flp(126000, "Serum", None)).unwrap();
        fs::write(tmp.join("dnb.flp"), make_synthetic_flp(174000, "Serum", None)).unwrap();

        let scanned = scan_directory(&tmp).unwrap();
        let filtered = filter_by_bpm(scanned, Some(120.0), Some(135.0));
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].relative_path, "house.flp");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn filters_projects_by_plugin_name() {
        let tmp = std::env::temp_dir().join("flp_inspect_plugin_filter_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("a.flp"), make_synthetic_flp(128000, "FabFilter Pro-Q 4", None)).unwrap();
        fs::write(tmp.join("b.flp"), make_synthetic_flp(128000, "Vital", None)).unwrap();

        let scanned = scan_directory(&tmp).unwrap();
        let matched = filter_by_plugin(scanned, Some("pro-q"));
        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0].relative_path, "a.flp");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn audits_external_samples_across_folder() {
        let tmp = std::env::temp_dir().join("flp_inspect_audit_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let ext = if cfg!(windows) {
            r"C:\Outside\Downloads\Kick.wav"
        } else {
            "/outside/downloads/kick.wav"
        };
        fs::write(tmp.join("clean.flp"), make_synthetic_flp(128000, "Serum", Some("Samples/Hat.wav"))).unwrap();
        fs::write(tmp.join("risky.flp"), make_synthetic_flp(128000, "Serum", Some(ext))).unwrap();

        let scanned = scan_directory(&tmp).unwrap();
        let report = audit_external_samples(&scanned);
        assert_eq!(report.len(), 1);
        assert_eq!(report[0].relative_path, "risky.flp");
        assert_eq!(report[0].external_samples.len(), 1);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn summarizes_bpm_distribution() {
        let tmp = std::env::temp_dir().join("flp_inspect_bpm_stats_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("a.flp"), make_synthetic_flp(100000, "Serum", None)).unwrap();
        fs::write(tmp.join("b.flp"), make_synthetic_flp(128000, "Serum", None)).unwrap();
        fs::write(tmp.join("c.flp"), make_synthetic_flp(144000, "Serum", None)).unwrap();

        let scanned = scan_directory(&tmp).unwrap();
        let summary = summarize_bpm(&scanned);
        assert_eq!(summary.counted_projects, 3);
        assert_eq!(summary.min_bpm, Some(100.0));
        assert_eq!(summary.max_bpm, Some(144.0));
        assert_eq!(summary.median_bpm, Some(128.0));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn summarizes_fl_studio_versions() {
        let make_with_ver = |ver: &str| {
            let mut events = Vec::new();
            let mut vbytes = ver.as_bytes().to_vec();
            vbytes.push(0);
            events.push(199u8);
            events.push(vbytes.len() as u8);
            events.extend_from_slice(&vbytes);

            let mut out = Vec::new();
            out.extend_from_slice(b"FLhd");
            out.extend_from_slice(&6u32.to_le_bytes());
            out.extend_from_slice(&0i16.to_le_bytes());
            out.extend_from_slice(&4u16.to_le_bytes());
            out.extend_from_slice(&96u16.to_le_bytes());
            out.extend_from_slice(b"FLdt");
            out.extend_from_slice(&(events.len() as u32).to_le_bytes());
            out.extend_from_slice(&events);
            out
        };

        let tmp = std::env::temp_dir().join("flp_inspect_versions_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("a.flp"), make_with_ver("24.2.1")).unwrap();
        fs::write(tmp.join("b.flp"), make_with_ver("24.2.1")).unwrap();
        fs::write(tmp.join("c.flp"), make_with_ver("21.2.3")).unwrap();

        let scanned = scan_directory(&tmp).unwrap();
        let stats = summarize_fl_versions(&scanned);
        assert_eq!(stats[0], FlVersionStat { fl_version: "24.2.1".into(), project_count: 2 });
        assert_eq!(stats[1], FlVersionStat { fl_version: "21.2.3".into(), project_count: 1 });

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn sorts_scanned_projects_by_bpm() {
        let tmp = std::env::temp_dir().join("flp_inspect_sort_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("a.flp"), make_synthetic_flp(95000, "Serum", None)).unwrap();
        fs::write(tmp.join("b.flp"), make_synthetic_flp(150000, "Serum", None)).unwrap();
        fs::write(tmp.join("c.flp"), make_synthetic_flp(128000, "Serum", None)).unwrap();

        let mut scanned = scan_directory(&tmp).unwrap();
        sort_scanned_projects(&mut scanned, "bpm");
        assert_eq!(scanned[0].relative_path, "b.flp");
        assert_eq!(scanned[1].relative_path, "c.flp");
        assert_eq!(scanned[2].relative_path, "a.flp");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn recognizes_expanded_fallback_plugin_names() {
        let tmp = std::env::temp_dir().join("flp_inspect_expanded_plugs_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let p = tmp.join("trap.flp");
        fs::write(&p, b"wrapper_data_Zenology_and_HalfTime_and_Fruity Soft Clipper").unwrap();
        let info = inspect_project(&p, Some(&tmp)).unwrap();
        assert!(info.plugins.iter().any(|x| x == "Zenology"));
        assert!(info.plugins.iter().any(|x| x == "HalfTime"));
        assert!(info.plugins.iter().any(|x| x == "Fruity Soft Clipper"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn formats_scan_results_as_markdown_table() {
        let tmp = std::env::temp_dir().join("flp_inspect_md_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("club.flp"), make_synthetic_flp(128000, "Serum", None)).unwrap();

        let scanned = scan_directory(&tmp).unwrap();
        let md = format_scan_markdown(&scanned);
        assert!(md.starts_with("| Project | Format | BPM | Plugins | External WAVs |"));
        assert!(md.contains("| `club.flp` | flp | 128.0 | 1 | 0 |"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn filters_projects_with_external_samples_only() {
        let tmp = std::env::temp_dir().join("flp_inspect_ext_only_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let ext = if cfg!(windows) {
            r"C:\Outside\Downloads\Clap.wav"
        } else {
            "/outside/downloads/clap.wav"
        };
        fs::write(tmp.join("clean.flp"), make_synthetic_flp(128000, "Serum", Some("Samples/Kick.wav"))).unwrap();
        fs::write(tmp.join("ext.flp"), make_synthetic_flp(128000, "Serum", Some(ext))).unwrap();

        let scanned = scan_directory(&tmp).unwrap();
        let kept = filter_by_external_only(scanned, true);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].relative_path, "ext.flp");

        let _ = fs::remove_dir_all(&tmp);
    }
}
