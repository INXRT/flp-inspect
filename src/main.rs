use flp_inspect::{
    audit_external_samples, diff_inspections, filter_by_bpm, filter_by_external_only,
    filter_by_plugin, format_scan_csv, format_scan_markdown, inspect_project, scan_directory,
    sort_scanned_projects, summarize_bpm, summarize_fl_versions, summarize_plugins, FlpInspection,
    PluginUsageStat, ScannedProject,
};
use std::env;
use std::path::Path;
use std::process;

fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

fn print_usage() {
    eprintln!(
        "Usage:
  flp-inspect <file.flp|file.zip> [--json]
  flp-inspect scan <dir> [--min-bpm N] [--max-bpm N] [--plugin NAME] [--ext-only] [--sort KEY] [--json|--csv|--md]
  flp-inspect plugins <dir> [--json]
  flp-inspect samples <dir> [--strict] [--json]
  flp-inspect bpm <dir> [--json]
  flp-inspect versions <dir> [--json]
  flp-inspect diff <old.flp|zip> <new.flp|zip> [--json]
  flp-inspect check <file.flp|file.zip>
  flp-inspect --version"
    );
}

fn print_plugin_stats(stats: &[PluginUsageStat], total_projects: usize) {
    if stats.is_empty() {
        println!("No plugins detected across {} project(s).", total_projects);
        return;
    }
    println!("{:<32}  {:>8}  {:>7}", "PLUGIN", "PROJECTS", "SHARE");
    println!("{}", "-".repeat(51));
    for stat in stats {
        let pct = if total_projects > 0 {
            (stat.project_count as f64 / total_projects as f64) * 100.0
        } else {
            0.0
        };
        println!("{:<32}  {:>8}  {:>6.1}%", stat.name, stat.project_count, pct);
    }
    println!(
        "\n{} unique plugin(s) across {} project(s)",
        stats.len(),
        total_projects
    );
}

fn print_scan_table(items: &[ScannedProject]) {
    if items.is_empty() {
        println!("No FL Studio .flp or .zip projects found.");
        return;
    }
    println!(
        "{:<42}  {:<4}  {:>7}  {:>7}  {:>8}",
        "PROJECT", "FMT", "BPM", "PLUGINS", "EXT WAVS"
    );
    println!("{}", "-".repeat(76));
    for item in items {
        let info = &item.inspection;
        let bpm = info
            .bpm
            .map(|b| format!("{:.1}", b))
            .unwrap_or_else(|| "-".to_string());
        println!(
            "{:<42}  {:<4}  {:>7}  {:>7}  {:>8}",
            item.relative_path,
            info.project_format,
            bpm,
            info.plugins.len(),
            info.external_sample_count
        );
    }
    println!("\nTotal: {} project(s)", items.len());
}

fn print_inspection(info: &FlpInspection) {
    println!(
        "File      : {} ({}, {})",
        info.file_name,
        info.project_format,
        format_bytes(info.file_size)
    );
    if let Some(ref emb) = info.embedded_flp_name {
        println!("Embedded  : {}", emb);
    }
    if let Some(ref ver) = info.fl_version {
        println!("FL Version: {}", ver);
    }
    if let Some(ref title) = info.title {
        println!("Title     : {}", title);
    }
    let bpm_str = info
        .bpm
        .map(|b| format!("{} BPM", b))
        .unwrap_or_else(|| "unknown".to_string());
    let ppq_str = info
        .ppq
        .map(|p| format!("{} PPQ", p))
        .unwrap_or_else(|| "? PPQ".to_string());
    let ch_str = info
        .channel_count
        .map(|c| format!("{} channels", c))
        .unwrap_or_else(|| "? channels".to_string());
    println!("Tempo     : {} ({}, {})", bpm_str, ppq_str, ch_str);
    println!("Parser    : {}", info.parser_mode);

    println!("\nPlugins ({}):", info.plugins.len());
    if info.plugins.is_empty() {
        println!("  (none detected)");
    } else {
        for p in &info.plugins {
            println!("  - {}", p);
        }
    }

    println!(
        "\nSamples ({} total, {} external):",
        info.samples.len(),
        info.external_sample_count
    );
    if info.samples.is_empty() {
        println!("  (none detected)");
    } else {
        for s in &info.samples {
            let tag = if s.is_external { "[ext]" } else { "[ok] " };
            println!("  {} {}", tag, s.raw_path);
        }
    }
}

fn main() {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    if raw_args.iter().any(|a| a == "-V" || a == "--version") {
        println!("flp-inspect {}", env!("CARGO_PKG_VERSION"));
        process::exit(0);
    }

    if raw_args.is_empty() || raw_args.iter().any(|a| a == "-h" || a == "--help") {
        print_usage();
        process::exit(if raw_args.is_empty() { 1 } else { 0 });
    }

    let as_json = raw_args.iter().any(|a| a == "--json");
    let as_csv = raw_args.iter().any(|a| a == "--csv");
    let as_md = raw_args.iter().any(|a| a == "--md");
    let strict = raw_args.iter().any(|a| a == "--strict");
    let ext_only = raw_args.iter().any(|a| a == "--ext-only");

    let mut min_bpm: Option<f64> = None;
    let mut max_bpm: Option<f64> = None;
    let mut plugin_query: Option<String> = None;
    let mut sort_by = String::from("name");
    let mut args: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < raw_args.len() {
        let a = raw_args[i].as_str();
        match a {
            "--json" | "--csv" | "--md" | "--strict" | "--ext-only" => {}
            "--min-bpm" => {
                if let Some(v) = raw_args.get(i + 1) {
                    min_bpm = v.parse::<f64>().ok();
                    i += 1;
                }
            }
            "--max-bpm" => {
                if let Some(v) = raw_args.get(i + 1) {
                    max_bpm = v.parse::<f64>().ok();
                    i += 1;
                }
            }
            "--plugin" => {
                if let Some(v) = raw_args.get(i + 1) {
                    plugin_query = Some(v.clone());
                    i += 1;
                }
            }
            "--sort" => {
                if let Some(v) = raw_args.get(i + 1) {
                    sort_by = v.clone();
                    i += 1;
                }
            }
            _ => args.push(a),
        }
        i += 1;
    }

    if args.is_empty() {
        print_usage();
        process::exit(1);
    }

    match args[0] {
        "scan" => {
            if args.len() < 2 {
                eprintln!("error: scan requires a directory path");
                print_usage();
                process::exit(1);
            }
            let items = scan_directory(Path::new(args[1])).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            let items = filter_by_bpm(items, min_bpm, max_bpm);
            let items = filter_by_plugin(items, plugin_query.as_deref());
            let mut items = filter_by_external_only(items, ext_only);
            sort_scanned_projects(&mut items, &sort_by);
            if as_json {
                println!("{}", serde_json::to_string_pretty(&items).unwrap());
            } else if as_csv {
                print!("{}", format_scan_csv(&items));
            } else if as_md {
                print!("{}", format_scan_markdown(&items));
            } else {
                print_scan_table(&items);
            }
        }
        "plugins" => {
            if args.len() < 2 {
                eprintln!("error: plugins requires a directory path");
                print_usage();
                process::exit(1);
            }
            let items = scan_directory(Path::new(args[1])).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            let items = filter_by_bpm(items, min_bpm, max_bpm);
            let items = filter_by_plugin(items, plugin_query.as_deref());
            let mut items = filter_by_external_only(items, ext_only);
            sort_scanned_projects(&mut items, &sort_by);
            let stats = summarize_plugins(&items);
            if as_json {
                println!("{}", serde_json::to_string_pretty(&stats).unwrap());
            } else {
                print_plugin_stats(&stats, items.len());
            }
        }
        "samples" => {
            if args.len() < 2 {
                eprintln!("error: samples requires a directory path");
                print_usage();
                process::exit(1);
            }
            let items = scan_directory(Path::new(args[1])).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            let report = audit_external_samples(&items);
            if as_json {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else if report.is_empty() {
                println!("OK: 0 external sample references across {} project(s).", items.len());
            } else {
                for entry in &report {
                    println!(
                        "{} ({} external):",
                        entry.relative_path,
                        entry.external_samples.len()
                    );
                    for s in &entry.external_samples {
                        println!("  - {}", s);
                    }
                }
                println!(
                    "\n{} of {} project(s) reference external sample paths.",
                    report.len(),
                    items.len()
                );
            }
            if strict && !report.is_empty() {
                process::exit(1);
            }
        }
        "bpm" => {
            if args.len() < 2 {
                eprintln!("error: bpm requires a directory path");
                print_usage();
                process::exit(1);
            }
            let items = scan_directory(Path::new(args[1])).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            let summary = summarize_bpm(&items);
            if as_json {
                println!("{}", serde_json::to_string_pretty(&summary).unwrap());
            } else if summary.counted_projects == 0 {
                println!("No projects with BPM metadata found.");
            } else {
                println!("Projects : {}", summary.counted_projects);
                println!(
                    "Range    : {:.1} - {:.1} BPM",
                    summary.min_bpm.unwrap_or(0.0),
                    summary.max_bpm.unwrap_or(0.0)
                );
                println!(
                    "Average  : {:.2} BPM (median {:.2} BPM)\n",
                    summary.mean_bpm.unwrap_or(0.0),
                    summary.median_bpm.unwrap_or(0.0)
                );
                for bucket in &summary.buckets {
                    let bar = "#".repeat(bucket.count.min(32));
                    println!("  {:<8} {:>4}  {}", bucket.label, bucket.count, bar);
                }
            }
        }
        "versions" => {
            if args.len() < 2 {
                eprintln!("error: versions requires a directory path");
                print_usage();
                process::exit(1);
            }
            let items = scan_directory(Path::new(args[1])).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            let stats = summarize_fl_versions(&items);
            if as_json {
                println!("{}", serde_json::to_string_pretty(&stats).unwrap());
            } else if stats.is_empty() {
                println!("No projects found.");
            } else {
                println!("{:<24}  {:>8}", "FL VERSION", "PROJECTS");
                println!("{}", "-".repeat(34));
                for s in &stats {
                    println!("{:<24}  {:>8}", s.fl_version, s.project_count);
                }
            }
        }
        "diff" => {
            if args.len() < 3 {
                eprintln!("error: diff requires two project paths");
                print_usage();
                process::exit(1);
            }
            let old = inspect_project(Path::new(args[1]), None).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            let new = inspect_project(Path::new(args[2]), None).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            let diff = diff_inspections(&old, &new);
            if as_json {
                println!("{}", serde_json::to_string_pretty(&diff).unwrap());
            } else {
                println!("Summary: {}", diff.summary);
                if let (Some(a), Some(b)) = (diff.bpm_from, diff.bpm_to) {
                    if (a - b).abs() > 0.01 {
                        println!("BPM    : {} -> {}", a, b);
                    }
                }
                for p in &diff.added_plugins {
                    println!("  + plugin: {}", p);
                }
                for p in &diff.removed_plugins {
                    println!("  - plugin: {}", p);
                }
                for s in &diff.added_samples {
                    println!("  + sample: {}", s);
                }
                for s in &diff.removed_samples {
                    println!("  - sample: {}", s);
                }
            }
        }
        "check" => {
            if args.len() < 2 {
                eprintln!("error: check requires a project path");
                process::exit(1);
            }
            let info = inspect_project(Path::new(args[1]), None).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            if info.external_sample_count > 0 {
                eprintln!(
                    "External sample paths found ({}):",
                    info.external_sample_count
                );
                for s in info.samples.iter().filter(|s| s.is_external) {
                    eprintln!("  - {}", s.raw_path);
                }
                process::exit(1);
            }
            println!(
                "OK: {} ({} samples, 0 external)",
                info.file_name,
                info.samples.len()
            );
        }
        target => {
            let info = inspect_project(Path::new(target), None).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            if as_json {
                println!("{}", serde_json::to_string_pretty(&info).unwrap());
            } else {
                print_inspection(&info);
            }
        }
    }
}
