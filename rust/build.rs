use std::env;
use std::path::PathBuf;
use std::process::Command;

fn find_rc_exe() -> Option<PathBuf> {
    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(&kits) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.join("x64").join("rc.exe").exists())
            .collect();
        versions.sort();
        if let Some(latest) = versions.pop() {
            return Some(latest.join("x64").join("rc.exe"));
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=assets/app.ico");

    for lib in [
        "user32", "gdi32", "gdiplus", "msimg32", "shell32", "advapi32", "crypt32", "dwmapi",
        "rasapi32", "kernel32",
    ] {
        println!("cargo:rustc-link-lib={lib}");
    }

    if let Some(rc) = find_rc_exe() {
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let res = out_dir.join("app.res");
        let status = Command::new(rc)
            .args(["/fo", res.to_str().unwrap(), "app.rc"])
            .status()
            .expect("failed to run rc.exe");
        assert!(status.success(), "rc.exe failed");
        println!("cargo:rustc-link-arg={}", res.display());
    }
}
