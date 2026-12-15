// `leshy check`: validates without binding sockets or touching routes.

use std::path::Path;
use std::process::{Command, Output};

fn check(config: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_leshy"))
        .arg("check")
        .arg(config)
        .env_remove("RUST_LOG")
        .output()
        .unwrap()
}

fn write_config(dir: &Path, listen: &str, zone_patterns: &str) -> std::path::PathBuf {
    let path = dir.join("config.toml");
    std::fs::write(
        &path,
        format!(
            r#"
[server]
listen_address = "{listen}"
default_upstream = ["8.8.8.8:53"]

[[zones]]
name = "main"
route_type = "via"
route_target = "192.0.2.1"
domains = ["example.com"]
patterns = [{zone_patterns}]
"#
        ),
    )
    .unwrap();
    path
}

#[test]
fn valid_config_passes_without_binding_listen_address() {
    // Occupy the listen address: the server could not start, check must.
    let busy = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let listen = busy.local_addr().unwrap().to_string();
    let dir = tempfile::tempdir().unwrap();
    let config = write_config(dir.path(), &listen, r#""^corp\\.""#);
    std::fs::create_dir(dir.path().join("config.d")).unwrap();
    std::fs::write(
        dir.path().join("config.d/10-extra.toml"),
        "[[zones]]\nname = \"extra\"\nroute_type = \"via\"\nroute_target = \"192.0.2.2\"\ndomains = [\"extra.test\"]\n",
    )
    .unwrap();

    let output = check(&config);

    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("OK (2 zones)"), "{stdout}");
}

#[test]
fn invalid_pattern_fails() {
    let dir = tempfile::tempdir().unwrap();
    let config = write_config(dir.path(), "127.0.0.1:15399", r#""corp(""#);

    let output = check(&config);

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("invalid regex pattern"), "{stderr}");
}

#[test]
fn broken_config_d_file_fails_instead_of_being_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let config = write_config(dir.path(), "127.0.0.1:15399", "");
    std::fs::create_dir(dir.path().join("config.d")).unwrap();
    std::fs::write(dir.path().join("config.d/20-broken.toml"), "[[zones]\n").unwrap();

    let output = check(&config);

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("20-broken.toml"), "{stderr}");
}
