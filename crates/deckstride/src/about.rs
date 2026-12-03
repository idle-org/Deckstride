//! Build and runtime identity shown in the About window and by `--version`.

/// Application version from the workspace manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Rust target triple the executable was built for.
pub const TARGET: &str = env!("DECKSTRIDE_BUILD_TARGET");
/// Cargo profile (`release` or `debug`).
pub const PROFILE: &str = env!("DECKSTRIDE_BUILD_PROFILE");
/// Source license identifier.
pub const LICENSE: &str = env!("CARGO_PKG_LICENSE");
/// Source repository.
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const COMMIT: &str = env!("DECKSTRIDE_BUILD_COMMIT");
/// Author credited in the About window.
pub const AUTHOR: &str = "Maximilien Rigaut";
/// Contributors credited in the About window.
pub const CONTRIBUTORS: &str = "the Thirsty Boyz (Codex & Claude)";

/// Abbreviated source commit, when the build ran inside a Git checkout.
#[must_use]
pub fn commit() -> Option<&'static str> {
    (!COMMIT.is_empty()).then_some(COMMIT)
}

/// Operating system and architecture of the running process.
#[must_use]
pub fn platform() -> String {
    format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
}

/// Plain-text build summary for `--version` and bug reports (English, stable layout).
#[must_use]
pub fn summary() -> String {
    format!(
        "Deckstride {VERSION}\nCommit: {}\nBuild: {TARGET} ({PROFILE})\nRunning on: {}\nLicense: {LICENSE}\nSource: {REPOSITORY}\n",
        commit().unwrap_or("unknown"),
        platform()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_names_version_build_and_platform() {
        let text = summary();
        assert!(text.starts_with(&format!("Deckstride {VERSION}\n")));
        assert!(text.contains(&format!("Build: {TARGET} ({PROFILE})")));
        assert!(text.contains(&platform()));
        assert!(!TARGET.is_empty() && !PROFILE.is_empty());
        // Source archives build without Git; a recorded commit is always short hex.
        if let Some(commit) = commit() {
            assert_eq!(commit.len(), 12);
            assert!(commit.chars().all(|c| c.is_ascii_hexdigit()));
        }
    }
}
