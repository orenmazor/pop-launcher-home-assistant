use std::io::Write;
use std::process::{Command, Stdio};

fn plugin() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_pop-launcher-home-assistant"));
    // No user configuration, credentials, network helpers or desktop notifications.
    cmd.env_clear()
        .env("XDG_CONFIG_HOME", "/dev/null")
        .env("PATH", "/dev/null");
    cmd
}

#[test]
fn missing_config_fails_the_cli() {
    let output = plugin().arg("what time is it?").output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Cannot read"));
}

#[test]
fn cancellation_prevents_activation_and_notification_failure_keeps_search_alive() {
    let mut child = plugin()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let requests = br#"{"Search":"ha first"}
"Interrupt"
{"Activate":1}
{"Search":"ha second"}
"Close"
{"Activate":2}
{"Search":"ha third"}
{"Activate":3}
{"Search":"ha fourth"}
"Exit"
"#;
    child.stdin.take().unwrap().write_all(requests).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let replies = String::from_utf8(output.stdout).unwrap();
    assert_eq!(replies.matches("\"Close\"").count(), 1);
    assert!(replies.contains("\"name\":\"fourth\""));
    assert!(String::from_utf8_lossy(&output.stderr).contains("notification"));
}
