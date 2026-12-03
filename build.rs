use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=brain.png");
    println!("cargo:rerun-if-changed=Cargo.toml");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let png_path = manifest_dir.join("brain.png");

    let Ok(png_bytes) = fs::read(&png_path) else {
        println!("cargo:warning=brain.png not found; skipping Windows icon embedding");
        return;
    };

    let ico_path = out_dir.join("brain.ico");
    if let Err(err) = write_png_ico(&png_bytes, &ico_path) {
        println!("cargo:warning=Failed to generate brain.ico: {err}");
        return;
    }

    let pkg_version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "1.0.0".to_string());
    let version_parts = parse_version_quad(&pkg_version);
    let rc_path = out_dir.join("app.rc");
    let rc_content = format!(
        r#"1 ICON "brain.ico"

1 VERSIONINFO
FILEVERSION {v0},{v1},{v2},{v3}
PRODUCTVERSION {v0},{v1},{v2},{v3}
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
            VALUE "CompanyName", "Brain Workshop Rust Contributors"
            VALUE "FileDescription", "Brain Workshop - Dual N-Back Cognitive Training"
            VALUE "FileVersion", "{pkg_version}"
            VALUE "InternalName", "brainworkshop"
            VALUE "OriginalFilename", "brainworkshop.exe"
            VALUE "ProductName", "Brain Workshop"
            VALUE "ProductVersion", "{pkg_version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#,
        v0 = version_parts[0],
        v1 = version_parts[1],
        v2 = version_parts[2],
        v3 = version_parts[3],
        pkg_version = pkg_version,
    );

    if let Err(err) = fs::write(&rc_path, rc_content) {
        println!("cargo:warning=Failed to write app.rc: {err}");
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "gnu" {
        let obj_path = out_dir.join("app_res.o");
        let status = Command::new("windres")
            .current_dir(&out_dir)
            .args([
                rc_path.to_str().unwrap(),
                "-O",
                "coff",
                "-o",
                obj_path.to_str().unwrap(),
            ])
            .status();

        match status {
            Ok(s) if s.success() => {
                println!(
                    "cargo:rustc-link-arg-bin=brainworkshop={}",
                    obj_path.display()
                );
            }
            Ok(s) => {
                println!("cargo:warning=windres exited with status {s}; exe icon not embedded");
            }
            Err(err) => {
                println!("cargo:warning=windres unavailable ({err}); exe icon not embedded");
            }
        }
    } else if target_env == "msvc" {
        let res_path = out_dir.join("app_res.res");
        let status = Command::new("rc.exe")
            .current_dir(&out_dir)
            .args([
                "/nologo",
                "/fo",
                res_path.to_str().unwrap(),
                rc_path.to_str().unwrap(),
            ])
            .status();

        if let Ok(s) = status {
            if s.success() {
                println!(
                    "cargo:rustc-link-arg-bin=brainworkshop={}",
                    res_path.display()
                );
            }
        }
    }
}

fn parse_version_quad(version: &str) -> [u16; 4] {
    let mut parts = [0u16; 4];
    for (idx, seg) in version.split('.').take(4).enumerate() {
        let digits: String = seg.chars().take_while(|c| c.is_ascii_digit()).collect();
        parts[idx] = digits.parse::<u16>().unwrap_or(0);
    }
    parts
}

/// Wraps a PNG image into a standard Vista+ PNG-encoded Windows `.ico` container.
fn write_png_ico(png_bytes: &[u8], out_path: &Path) -> Result<(), String> {
    const PNG_SIG: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
    if png_bytes.len() < 24 || png_bytes[0..8] != PNG_SIG {
        return Err("Invalid PNG header".to_string());
    }

    let width = u32::from_be_bytes([png_bytes[16], png_bytes[17], png_bytes[18], png_bytes[19]]);
    let height = u32::from_be_bytes([png_bytes[20], png_bytes[21], png_bytes[22], png_bytes[23]]);
    let ico_w: u8 = if width >= 256 { 0 } else { width as u8 };
    let ico_h: u8 = if height >= 256 { 0 } else { height as u8 };

    let mut ico = Vec::with_capacity(22 + png_bytes.len());
    // ICONDIR (6 bytes)
    ico.extend_from_slice(&0u16.to_le_bytes()); // Reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // Type = 1 (ICON)
    ico.extend_from_slice(&1u16.to_le_bytes()); // Count = 1
    // ICONDIRENTRY (16 bytes)
    ico.push(ico_w);
    ico.push(ico_h);
    ico.push(0); // ColorCount
    ico.push(0); // Reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // Planes
    ico.extend_from_slice(&32u16.to_le_bytes()); // BitCount
    ico.extend_from_slice(&(png_bytes.len() as u32).to_le_bytes()); // BytesInRes
    ico.extend_from_slice(&22u32.to_le_bytes()); // ImageOffset
    // Payload
    ico.extend_from_slice(png_bytes);

    fs::write(out_path, ico).map_err(|e| e.to_string())
}
