use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/refs/heads/main");
    println!("cargo:rerun-if-changed=../../packaging/archipelago-1503.ico");

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../packaging/archipelago-1503.ico");
        res.set("ProductName", "Archipelago");
        res.set("CompanyName", "Old Forge Technologies");
        res.set("FileDescription", "Archipelago — Island City-Builder");
        let _ = res.compile();
    }

    let sha = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string());

    let short = if sha.len() >= 7 {
        sha[..7].to_string()
    } else {
        sha.clone()
    };

    println!("cargo:rustc-env=ARCHIPELAGO_GIT_SHA={}", sha);
    println!("cargo:rustc-env=ARCHIPELAGO_GIT_SHORT={}", short);
}
