use std::io::Write;
use std::process::{Command, Stdio};

fn run_cli(commands: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day-07-revision-cli"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start CLI");

    {
        let mut stdin = child.stdin.take().expect("piped stdin");
        let result = stdin.write_all(commands.as_bytes());
        result.expect("write commands");
    }

    let output = child.wait_with_output().expect("wait for CLI");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout)
        .expect("UTF-8 output")
        .replace("\r\n", "\n")
}

#[test]
fn accepts_commands_and_prints_summary() {
    let stdout = run_cli("quote 5000 false\nquote 0 true\nsummary\nexit\n");
    assert_eq!(
        stdout,
        concat!(
            "Order Desk — type help\n",
            "Accepted: original=5000 discount=1000 net=4000\n",
            "Rejected\n",
            "Accepted: 1\nRejected: 1\nInvalid: 0\n",
            "Gross Amount: 5000\nDiscount: 1000\nNet Amount: 4000\n",
            "Goodbye.\n"
        )
    );
}

#[test]
fn handles_invalid_input_and_eof() {
    let stdout = run_cli("quote nope false\nquote 0 false\nsummary\n");
    assert_eq!(
        stdout,
        concat!(
            "Order Desk — type help\n",
            "Error: amount must be u32 and blocked must be true or false\n",
            "Invalid order\n",
            "Accepted: 0\nRejected: 0\nInvalid: 1\n",
            "Gross Amount: 0\nDiscount: 0\nNet Amount: 0\n",
            "Goodbye.\n"
        )
    );
}
