#[cfg(windows)]
fn main() {
    use std::env;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=desktop/src-tauri/icons/icon.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }

    let Some(rc_exe) = find_rc_exe() else {
        return;
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.5.0".to_string());
    let mut parts = version.split('.').map(|p| p.parse::<u16>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon_path = manifest_dir.join("desktop/src-tauri/icons/icon.ico");
    let icon_line = if icon_path.exists() {
        format!(
            "1 ICON \"{}\"\n",
            icon_path.display().to_string().replace('\\', "\\\\")
        )
    } else {
        String::new()
    };

    let rc_content = format!(
        r#"{icon_line}1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "INXRT"
            VALUE "FileDescription", "Read-only FL Studio .flp and .zip inspector (CLI)"
            VALUE "FileVersion", "{version}.0"
            VALUE "InternalName", "flp-inspect"
            VALUE "LegalCopyright", "MIT License - INXRT"
            VALUE "OriginalFilename", "flp-inspect.exe"
            VALUE "ProductName", "flp-inspect"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
    );

    let rc_path = out_dir.join("flp_inspect.rc");
    let res_path = out_dir.join("flp_inspect.res");
    if fs::write(&rc_path, rc_content).is_err() {
        return;
    }

    let status = Command::new(rc_exe)
        .args(["/nologo", "/fo"])
        .arg(&res_path)
        .arg(&rc_path)
        .status();

    if matches!(status, Ok(s) if s.success()) && res_path.exists() {
        // Link strictly into the CLI binary so library consumers (e.g. Tauri) don't get duplicate resources.
        println!("cargo:rustc-link-arg-bin=flp-inspect={}", res_path.display());
    }

    fn find_rc_exe() -> Option<PathBuf> {
        if Command::new("rc.exe").arg("/?").output().is_ok() {
            return Some(PathBuf::from("rc.exe"));
        }
        let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
        let entries = fs::read_dir(kits_bin).ok()?;
        let mut versions: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("x64/rc.exe").exists())
            .collect();
        versions.sort();
        versions.pop().map(|p| p.join("x64/rc.exe"))
    }
}

#[cfg(not(windows))]
fn main() {}
