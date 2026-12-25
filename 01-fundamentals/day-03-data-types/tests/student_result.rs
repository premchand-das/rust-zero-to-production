use std::process::Command;

#[test]
fn prints_expected_student_result() {
    let output = Command::new(env!("CARGO_BIN_EXE_day-03-data-types"))
        .output()
        .expect("failed to run the Day 03 binary");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be UTF-8");
    assert_eq!(
        stdout.replace("\r\n", "\n"),
        "Student Result\nName: Alex\nMarks: [80, 90, 70, 85, 95]\nTotal: 420/500\nAverage: 84.0\nPassed: true\nGrade: A\n"
    );
}
