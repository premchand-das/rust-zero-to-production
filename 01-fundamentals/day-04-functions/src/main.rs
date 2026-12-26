// Each function has a single responsibility.
// Prices are in paise, and quantities are whole numbers.

fn line_total(unit_price: u32, quantity: u16) -> u64 {
    // Widen BEFORE multiplying so even the largest permitted inputs fit.
    u64::from(unit_price) * u64::from(quantity)
}

fn subtotal(items: [(u32, u16); 3]) -> u64 {
    let [
        (price_a, quantity_a),
        (price_b, quantity_b),
        (price_c, quantity_c),
    ] = items;
    line_total(price_a, quantity_a)
        + line_total(price_b, quantity_b)
        + line_total(price_c, quantity_c)
}

fn quote(items: [(u32, u16); 3], shipping: u32) -> (u64, u64) {
    let subtotal = subtotal(items);
    (subtotal, subtotal + u64::from(shipping))
}

fn format_amount(paise: u64) -> String {
    format!("INR {}.{:02}", paise / 100, paise % 100)
}

fn main() {
    let items = [(2500, 2), (1500, 3), (8000, 1)];
    let shipping = 2500;
    let (subtotal, total) = quote(items, shipping);

    println!("Order Summary");
    println!("Subtotal: {}", format_amount(subtotal));
    println!("Shipping: {}", format_amount(u64::from(shipping)));
    println!("Total: {}", format_amount(total));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_line_total() {
        assert_eq!(line_total(2500, 2), 5000);
    }

    #[test]
    fn zero_quantity_costs_nothing() {
        assert_eq!(line_total(2500, 0), 0);
    }

    #[test]
    fn adds_three_items() {
        assert_eq!(subtotal([(2500, 2), (1500, 3), (8000, 1)]), 17500);
    }

    #[test]
    fn adds_shipping() {
        let result = quote([(2500, 2), (1500, 3), (8000, 1)], 2500);
        assert_eq!(result, (17500, 20000));
    }

    #[test]
    fn empty_order_with_no_shipping() {
        assert_eq!(quote([(0, 0); 3], 0), (0, 0));
    }

    #[test]
    fn shipping_only_quote() {
        assert_eq!(quote([(0, 0); 3], 2500), (0, 2500));
    }

    #[test]
    fn largest_allowed_inputs_fit() {
        let maximum_line = u64::from(u32::MAX) * u64::from(u16::MAX);
        let maximum_subtotal = maximum_line * 3;
        assert_eq!(line_total(u32::MAX, u16::MAX), maximum_line);
        assert_eq!(
            quote([(u32::MAX, u16::MAX); 3], u32::MAX),
            (maximum_subtotal, maximum_subtotal + u64::from(u32::MAX))
        );
    }

    #[test]
    fn formats_paise_with_two_digits() {
        assert_eq!(format_amount(0), "INR 0.00");
        assert_eq!(format_amount(7), "INR 0.07");
        assert_eq!(format_amount(105), "INR 1.05");
        assert_eq!(format_amount(17500), "INR 175.00");
    }
}
