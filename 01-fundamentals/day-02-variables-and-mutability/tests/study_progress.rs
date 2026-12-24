use std::process::Command;

#[test]
fn prints_expected_study_progress() {
    let output = Command::new(env!("CARGO_BIN_EXE_day-02-variables"))
        .output()
        .expect("failed to run the Day 02 binary");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be UTF-8");
    assert_eq!(
        stdout.replace("\r\n", "\n"),
        "Study Progress\nLearner: Alex\nCompleted: 4/10\nRemaining: 6\nProgress: 40%\n"
    );
}
