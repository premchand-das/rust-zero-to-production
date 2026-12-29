// Educational batch calculator: six orders, whole rupees.
// A record is (amount, blocked). Discounts round down.

const ORDER_COUNT: usize = 6;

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

fn summarize(orders: [(u32, bool); ORDER_COUNT]) -> (usize, usize, usize, u64, u64, u64) {
    let mut accepted = 0;
    let mut rejected = 0;
    let mut invalid = 0;
    let mut gross = 0u64;
    let mut discounts = 0u64;

    for (amount, blocked) in orders {
        if blocked {
            rejected += 1;
            continue;
        }

        if amount == 0 {
            invalid += 1;
            continue;
        }

        let percentage = discount_percentage(amount);
        // Widen before multiplication. Six u32 amounts also fit in u64.
        let amount = u64::from(amount);
        let discount = amount * u64::from(percentage) / 100;

        accepted += 1;
        gross += amount;
        discounts += discount;
    }

    let net = gross - discounts;
    (accepted, rejected, invalid, gross, discounts, net)
}

fn main() {
    let orders = [
        (5000, false),
        (2000, false),
        (1000, false),
        (999, false),
        (0, false),
        (3000, true),
    ];
    let (accepted, rejected, invalid, gross, discounts, net) = summarize(orders);

    println!("Batch Order Summary");
    println!("Accepted: {accepted}");
    println!("Rejected: {rejected}");
    println!("Invalid: {invalid}");
    println!("Gross Amount: {gross}");
    println!("Discount: {discounts}");
    println!("Net Amount: {net}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds() {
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
    fn mixed_batch() {
        let orders = [
            (5000, false),
            (2000, false),
            (1000, false),
            (999, false),
            (0, false),
            (3000, true),
        ];
        assert_eq!(summarize(orders), (4, 1, 1, 8999, 1250, 7749));
    }

    #[test]
    fn all_rejected() {
        assert_eq!(summarize([(5000, true); ORDER_COUNT]), (0, 6, 0, 0, 0, 0));
    }

    #[test]
    fn all_invalid() {
        assert_eq!(summarize([(0, false); ORDER_COUNT]), (0, 0, 6, 0, 0, 0));
    }

    #[test]
    fn blocked_zero_prioritizes_rejection() {
        assert_eq!(summarize([(0, true); ORDER_COUNT]), (0, 6, 0, 0, 0, 0));
    }

    #[test]
    fn all_accepted_without_discount() {
        let result = summarize([(999, false); ORDER_COUNT]);
        assert_eq!(result, (6, 0, 0, 5994, 0, 5994));
    }

    #[test]
    fn rounds_discount_each_order_down() {
        let result = summarize([(1001, false); ORDER_COUNT]);
        assert_eq!(result, (6, 0, 0, 6006, 300, 5706));
    }

    #[test]
    fn largest_amounts_fit() {
        let max = u64::from(u32::MAX);
        let gross = max * 6;
        let discount = (max * 20 / 100) * 6;
        assert_eq!(
            summarize([(u32::MAX, false); ORDER_COUNT]),
            (6, 0, 0, gross, discount, gross - discount)
        );
    }

    #[test]
    fn excluded_amounts_never_enter_totals() {
        let orders = [
            (1000, false),
            (u32::MAX, true),
            (0, false),
            (0, true),
            (0, false),
            (u32::MAX, true),
        ];
        assert_eq!(summarize(orders), (1, 3, 2, 1000, 50, 950));
    }

    #[test]
    fn counts_and_amounts_balance() {
        let orders = [
            (10, false),
            (1001, false),
            (0, false),
            (5001, false),
            (9000, true),
            (0, true),
        ];
        let (accepted, rejected, invalid, gross, discount, net) = summarize(orders);
        assert_eq!(accepted + rejected + invalid, ORDER_COUNT);
        assert_eq!(gross, discount + net);
    }
}
