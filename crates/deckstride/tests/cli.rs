//! Command-line flags that print information and exit without opening windows.

use std::process::Command;

#[test]
fn version_flag_prints_the_build_summary_and_exits() {
    for flag in ["--version", "-V"] {
        let output = Command::new(env!("CARGO_BIN_EXE_deckstride"))
            .arg(flag)
            .output()
            .expect("run deckstride");
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert_eq!(text, deckstride::about::summary());
        assert!(text.starts_with(&format!("Deckstride {}\n", env!("CARGO_PKG_VERSION"))));
    }
}
