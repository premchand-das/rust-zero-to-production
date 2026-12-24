use std::process::Command;

#[test]
fn prints_hello_world() {
    let output = Command::new(env!("CARGO_BIN_EXE_day-01-hello-rust"))
        .output()
        .expect("failed to run the Day 01 binary");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be UTF-8");
    assert_eq!(stdout.replace("\r\n", "\n"), "Hello, world!\n");
}
