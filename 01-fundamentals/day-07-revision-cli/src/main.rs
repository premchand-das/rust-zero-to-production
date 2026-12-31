use std::io::{self, BufRead, Write};

const MAX_ORDERS: u32 = 1000;
const HELP: &str = "Commands: help | quote <amount> <blocked> | summary | exit";

fn discount_percentage(amount: u32) -> u32 {
    if amount >= 5000 {
        20
    } else if amount >= 2000 {
        10
    } else if amount >= 1000 {
        5
    } else {
        0
    }
}

fn calculate_order(amount: u32) -> (u64, u64, u64) {
    let percentage = discount_percentage(amount);
    let original = u64::from(amount);
    let discount = original * u64::from(percentage) / 100;
    (original, discount, original - discount)
}

fn run(input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut accepted = 0u32;
    let mut rejected = 0u32;
    let mut invalid = 0u32;
    let mut gross = 0u64;
    let mut discounts = 0u64;

    writeln!(output, "Order Desk — type help")?;
    for line in input.lines() {
        let line = line?;
        let mut words = line.split_whitespace();

        match (words.next(), words.next(), words.next(), words.next()) {
            (None, None, None, None) => continue,
            (Some("help"), None, None, None) => {
                writeln!(output, "{HELP}")?;
            }
            (Some("summary"), None, None, None) => {
                writeln!(output, "Accepted: {accepted}")?;
                writeln!(output, "Rejected: {rejected}")?;
                writeln!(output, "Invalid: {invalid}")?;
                writeln!(output, "Gross Amount: {gross}")?;
                writeln!(output, "Discount: {discounts}")?;
                writeln!(output, "Net Amount: {}", gross - discounts)?;
            }
            (Some("exit"), None, None, None) => break,
            (Some("quote"), Some(amount), Some(blocked), None) => {
                let parsed_amount = amount.parse::<u32>();
                let parsed_blocked = blocked.parse::<bool>();
                let (amount, blocked) = match (parsed_amount, parsed_blocked) {
                    (Ok(amount), Ok(blocked)) => (amount, blocked),
                    _ => {
                        writeln!(
                            output,
                            "Error: amount must be u32 and blocked must be true or false"
                        )?;
                        continue;
                    }
                };

                if accepted + rejected + invalid >= MAX_ORDERS {
                    writeln!(output, "Error: order limit reached ({MAX_ORDERS})")?;
                    continue;
                }

                if blocked {
                    rejected += 1;
                    writeln!(output, "Rejected")?;
                    continue;
                }

                if amount == 0 {
                    invalid += 1;
                    writeln!(output, "Invalid order")?;
                    continue;
                }

                let (original, discount, net) = calculate_order(amount);
                accepted += 1;
                gross += original;
                discounts += discount;
                writeln!(
                    output,
                    "Accepted: original={original} discount={discount} net={net}"
                )?;
            }
            _ => writeln!(
                output,
                "Error: unknown command or wrong number of arguments"
            )?,
        }
    }

    writeln!(output, "Goodbye.")?;
    output.flush()
}

fn main() -> io::Result<()> {
    run(io::stdin().lock(), io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(commands: &str) -> String {
        let mut output = Vec::new();
        run(commands.as_bytes(), &mut output).expect("run in-memory session");
        String::from_utf8(output).expect("valid UTF-8")
    }

    #[test]
    fn discount_boundaries() {
        assert_eq!(discount_percentage(999), 0);
        assert_eq!(discount_percentage(1000), 5);
        assert_eq!(discount_percentage(1001), 5);
        assert_eq!(discount_percentage(1999), 5);
        assert_eq!(discount_percentage(2000), 10);
        assert_eq!(discount_percentage(2001), 10);
        assert_eq!(discount_percentage(4999), 10);
        assert_eq!(discount_percentage(5000), 20);
        assert_eq!(discount_percentage(5001), 20);
    }

    #[test]
    fn integer_rounding() {
        assert_eq!(calculate_order(1001), (1001, 50, 951));
        assert_eq!(calculate_order(1999), (1999, 99, 1900));
    }

    #[test]
    fn max_amount_is_safe() {
        assert_eq!(
            calculate_order(u32::MAX),
            (4_294_967_295, 858_993_459, 3_435_973_836)
        );
    }

    #[test]
    fn empty_summary() {
        let output = session("summary\nexit\n");
        assert!(output.contains(concat!(
            "Accepted: 0\nRejected: 0\nInvalid: 0\n",
            "Gross Amount: 0\nDiscount: 0\nNet Amount: 0\n"
        )));
    }

    #[test]
    fn mixed_orders() {
        let output = session(concat!(
            "quote 5000 false\nquote 1000 false\nquote 0 false\n",
            "quote 3000 true\nquote nope false\nsummary\nexit\n"
        ));
        assert!(output.contains(concat!(
            "Accepted: 2\nRejected: 1\nInvalid: 1\n",
            "Gross Amount: 6000\nDiscount: 1050\nNet Amount: 4950\n"
        )));
        assert!(output.contains("Error: amount must be u32"));
    }

    #[test]
    fn blocked_zero_is_rejected() {
        let output = session("quote 0 true\nsummary\n");
        assert!(output.contains("Accepted: 0\nRejected: 1\nInvalid: 0\n"));
    }

    #[test]
    fn invalid_commands_do_not_change_state() {
        let output = session(concat!(
            "quote -1 false\nquote 4294967296 false\nquote 10 maybe\n",
            "quote 50 false extra\nunknown\nquote 50\nsummary\n"
        ));
        assert_eq!(output.matches("Error:").count(), 6);
        assert!(output.contains("Accepted: 0\nRejected: 0\nInvalid: 0\n"));
    }

    #[test]
    fn whitespace_and_blank_lines() {
        let output = session("\n   \n quote   1000    false \nsummary\n");
        assert!(output.contains("Accepted: original=1000 discount=50 net=950\n"));
        assert!(output.contains("Accepted: 1\n"));
        assert!(!output.contains("Error:"));
    }

    #[test]
    fn exit_stops_processing() {
        let output = session("exit\nquote 5000 false\n");
        assert_eq!(output, "Order Desk — type help\nGoodbye.\n");
    }

    #[test]
    fn eof_exits_cleanly() {
        assert_eq!(session(""), "Order Desk — type help\nGoodbye.\n");
    }

    #[test]
    fn help_lists_commands() {
        let output = session("help\n");
        assert!(output.contains("quote <amount> <blocked>"));
    }

    #[test]
    fn record_limit_preserves_totals() {
        let max = u64::from(u32::MAX);
        let mut commands = "quote 4294967295 false\n".repeat(MAX_ORDERS as usize);
        commands.push_str("quote 5000 false\nsummary\nexit\n");
        let output = session(&commands);
        let gross = max * u64::from(MAX_ORDERS);
        let discounts = (max * 20 / 100) * u64::from(MAX_ORDERS);
        assert!(output.contains("Error: order limit reached (1000)"));
        assert!(output.contains("Accepted: 1000\n"));
        assert!(output.contains(&format!("Gross Amount: {gross}\n")));
        assert!(output.contains(&format!("Discount: {discounts}\n")));
        assert!(output.contains(&format!("Net Amount: {}\n", gross - discounts)));
    }

    #[test]
    fn rejected_records_count_toward_limit() {
        let mut commands = "quote 0 true\n".repeat(MAX_ORDERS as usize);
        commands.push_str("quote 5000 false\nsummary\n");
        let output = session(&commands);
        assert!(output.contains("Error: order limit reached (1000)"));
        assert!(output.contains("Accepted: 0\nRejected: 1000\nInvalid: 0\n"));
    }
}
