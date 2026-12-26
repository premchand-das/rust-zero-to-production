use std::process::Command;

#[test]
fn prints_expected_order_summary() {
    let output = Command::new(env!("CARGO_BIN_EXE_day-04-functions"))
        .output()
        .expect("run the compiled Day 04 example");
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("valid UTF-8 output");
    assert_eq!(
        stdout.replace("\r\n", "\n"),
        "Order Summary\nSubtotal: INR 175.00\nShipping: INR 25.00\nTotal: INR 200.00\n"
    );
    assert!(output.stderr.is_empty());
}
