use std::{path::Path, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/app-icon.ico");
    build_identity();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Windows shows FileDescription in "Open with" and default-app lists; it would
        // otherwise default to the crate description instead of the application name.
        winresource::WindowsResource::new()
            .set_icon("assets/app-icon.ico")
            .set("FileDescription", "Deckstride")
            .set("ProductName", "Deckstride")
            .compile()
            .expect("Could not embed the Windows application icon");
    }
}

/// Record the target, profile and source commit shown in About and by `--version`.
/// Builds without Git (for example from a source archive) record an empty commit.
fn build_identity() {
    for key in ["TARGET", "PROFILE"] {
        let value = std::env::var(key).unwrap_or_default();
        println!("cargo:rustc-env=DECKSTRIDE_BUILD_{key}={value}");
    }
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty())
    };
    let commit = git(&["rev-parse", "--short=12", "HEAD"]).unwrap_or_default();
    println!("cargo:rustc-env=DECKSTRIDE_BUILD_COMMIT={commit}");
    // Rebuild the identity when HEAD moves. Only existing paths are watched: Cargo
    // treats a missing watched path as always changed.
    if let Some(git_dir) = git(&["rev-parse", "--absolute-git-dir"]) {
        for name in ["HEAD", "refs", "packed-refs"] {
            let path = Path::new(&git_dir).join(name);
            if path.exists() {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
    }
}
