use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_wxread-offline");

#[test]
fn status_and_paths_use_the_offline_namespace() {
    let home = tempfile::tempdir().unwrap();
    let expected = home
        .path()
        .join("Library/Application Support/wxread-offline/config");
    let status = Command::new(BIN)
        .env("HOME", home.path())
        .arg("status")
        .output()
        .unwrap();
    assert!(status.status.success(), "{status:?}");
    assert!(String::from_utf8_lossy(&status.stdout).contains("offline only"));
    let paths = Command::new(BIN)
        .env("HOME", home.path())
        .args(["paths", "--json"])
        .output()
        .unwrap();
    assert!(paths.status.success(), "{paths:?}");
    let json: serde_json::Value = serde_json::from_slice(&paths.stdout).unwrap();
    assert_eq!(json["mode"], "offline");
    assert_eq!(json["config_dir"], expected.to_str().unwrap());
    assert!(!expected.exists());
}

#[test]
fn cli_requires_explicit_input_and_rejects_live_commands() {
    for args in [
        &["sessions"][..],
        &["sessions", "--server-url", "http://localhost:9100"],
        &["key", "extract"],
        &["key", "scan"],
        &["key", "recover"],
        &["doctor"],
        &["server"],
        &["watch"],
    ] {
        let output = Command::new(BIN).args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
    }
}
