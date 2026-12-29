use std::process::Command;

#[test]
fn prints_expected_batch_summary() {
    let output = Command::new(env!("CARGO_BIN_EXE_day-06-loops"))
        .output()
        .expect("run the compiled Day 06 example");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8(output.stdout).expect("valid UTF-8 output");
    assert_eq!(
        stdout.replace("\r\n", "\n"),
        "Batch Order Summary\nAccepted: 4\nRejected: 1\nInvalid: 1\nGross Amount: 8999\nDiscount: 1250\nNet Amount: 7749\n"
    );
}
