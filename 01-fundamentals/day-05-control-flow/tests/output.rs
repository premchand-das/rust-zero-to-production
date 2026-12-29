use std::process::Command;

#[test]
fn prints_expected_order() {
    let output = Command::new(env!("CARGO_BIN_EXE_day-05-control-flow"))
        .output()
        .expect("run the compiled Day 05 example");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).expect("valid UTF-8 output");
    assert_eq!(
        stdout.replace("\r\n", "\n"),
        "Order Status: Accepted\nOriginal Amount: 5000\nDiscount: 1000\nFinal Amount: 4000\n"
    );
}
