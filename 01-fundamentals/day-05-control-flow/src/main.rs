// Educational order calculator: amounts are whole rupees.
// Rounding policy: round the discount down to the nearest whole rupee.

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

fn check_order(amount: u32, is_blocked: bool) -> &'static str {
    if is_blocked {
        return "Rejected";
    }

    if amount == 0 {
        return "Invalid order";
    }

    "Accepted"
}

fn calculate_order(amount: u32) -> (u32, u32, u32) {
    let percentage = discount_percentage(amount);
    // Widen before multiplication. The result is at most the input amount.
    let discount = (u64::from(amount) * u64::from(percentage) / 100) as u32;
    (amount, discount, amount - discount)
}

fn order_report(amount: u32, is_blocked: bool) -> String {
    let status = check_order(amount, is_blocked);
    if status != "Accepted" {
        return format!("Order Status: {status}");
    }

    let (original, discount, final_amount) = calculate_order(amount);
    format!(
        "Order Status: {status}\nOriginal Amount: {original}\nDiscount: {discount}\nFinal Amount: {final_amount}"
    )
}

fn print_order(amount: u32, is_blocked: bool) {
    println!("{}", order_report(amount, is_blocked));
}

fn main() {
    print_order(5000, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_discount_below_first_threshold() {
        assert_eq!(discount_percentage(0), 0);
        assert_eq!(discount_percentage(999), 0);
    }

    #[test]
    fn five_percent_threshold() {
        assert_eq!(discount_percentage(1000), 5);
        assert_eq!(discount_percentage(1001), 5);
        assert_eq!(discount_percentage(1999), 5);
    }

    #[test]
    fn ten_percent_threshold() {
        assert_eq!(discount_percentage(2000), 10);
        assert_eq!(discount_percentage(2001), 10);
        assert_eq!(discount_percentage(4999), 10);
    }

    #[test]
    fn twenty_percent_threshold() {
        assert_eq!(discount_percentage(5000), 20);
        assert_eq!(discount_percentage(5001), 20);
        assert_eq!(discount_percentage(u32::MAX), 20);
    }

    #[test]
    fn blocked_customer_is_rejected() {
        assert_eq!(check_order(5000, true), "Rejected");
        assert_eq!(check_order(0, true), "Rejected");
    }

    #[test]
    fn zero_amount_is_invalid() {
        assert_eq!(check_order(0, false), "Invalid order");
    }

    #[test]
    fn valid_order_is_accepted() {
        assert_eq!(check_order(1, false), "Accepted");
    }

    #[test]
    fn sample_discount() {
        assert_eq!(calculate_order(5000), (5000, 1000, 4000));
    }

    #[test]
    fn discount_rounds_down() {
        assert_eq!(calculate_order(1001), (1001, 50, 951));
        assert_eq!(calculate_order(999), (999, 0, 999));
    }

    #[test]
    fn maximum_amount_fits() {
        assert_eq!(
            calculate_order(u32::MAX),
            (u32::MAX, 858_993_459, 3_435_973_836)
        );
    }

    #[test]
    fn rejection_does_not_include_quote() {
        assert_eq!(order_report(5000, true), "Order Status: Rejected");
        assert_eq!(order_report(0, false), "Order Status: Invalid order");
    }

    #[test]
    fn accepted_order_report() {
        assert_eq!(
            order_report(5000, false),
            "Order Status: Accepted\nOriginal Amount: 5000\nDiscount: 1000\nFinal Amount: 4000"
        );
    }
}
