use std::{fs, path::Path, process::Command};

fn run(path: &Path, args: &[&str], succeeds: bool) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_haas-stats"))
        .env_remove("HAAS_PORT")
        .env_remove("HAAS_DEVICE")
        .arg("--config")
        .arg(path)
        .arg("machines")
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.success(), succeeds, "{:?}", out);
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn enrollment_is_offline_preserves_settings_and_rejects_conflicts() {
    let path = std::env::temp_dir().join(format!("{}.toml", uuid::Uuid::new_v4()));
    let source = "# keep\n[telemetry]\ntoken_file = 'private-token'\n";
    fs::write(&path, source).unwrap();
    let add = [
        "add",
        "--name",
        "Mill \"A\"",
        "--address",
        "192.0.2.1",
        "--id",
        "mill-a",
    ];
    let mut preview = add.to_vec();
    preview.push("--dry-run");
    let expected = run(&path, &preview, true);
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    assert_eq!(run(&path, &add, true), expected);
    let result = run(&path, &["list"], true);
    assert_eq!(result, expected);
    assert!(!result.contains("private-token"));
    let machines: Vec<haas_stats::config::MachineEnrollment> = serde_json::from_str(&result).unwrap();
    assert_eq!(machines[0].name, "Mill \"A\"");
    let saved = fs::read_to_string(&path).unwrap();
    assert!(saved.starts_with(source));
    let mut duplicate_id = add;
    duplicate_id[4] = "192.0.2.2";
    run(&path, &duplicate_id, false);
    let mut duplicate_address = add;
    duplicate_address[6] = "mill-b";
    run(&path, &duplicate_address, false);
    assert_eq!(fs::read_to_string(&path).unwrap(), saved);
    fs::remove_file(&path).unwrap();
}
