use std::process::Command;

#[test]
fn reports_three_commands_and_retains_first() {
    let output = Command::new(env!("CARGO_BIN_EXE_day-08-memory-basics"))
        .output()
        .expect("run memory lab");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 output");
    let mut rows = stdout.lines();
    let header = rows.next().unwrap();
    assert!(header.starts_with("String value in bytes = "));
    for expected in [
        "quote 5000 false | bytes=16 scalars=16 capacity=",
        "summary | bytes=7 scalars=7 capacity=",
        "exit | bytes=4 scalars=4 capacity=",
    ] {
        let capacity = rows.next().unwrap().strip_prefix(expected).unwrap();
        assert!(capacity.parse::<usize>().unwrap() >= 32);
    }
    assert_eq!(rows.next(), Some("After clear, bytes = 0"));
    assert_eq!(rows.next(), Some("Saved command = quote 5000 false"));
    assert_eq!(rows.next(), None);
}
