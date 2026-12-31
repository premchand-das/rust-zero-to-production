use std::mem::size_of_val;

fn replace_line(buffer: &mut String, input: &str) {
    buffer.clear();
    buffer.push_str(input);
}

fn measurements(text: &str) -> (usize, usize) {
    (text.len(), text.chars().count())
}

fn main() {
    let commands = ["quote 5000 false", "summary", "exit"];
    let mut buffer = String::with_capacity(32);
    let mut saved = String::new();

    println!("String value in bytes = {}", size_of_val(&buffer));
    for (index, command) in commands.iter().enumerate() {
        replace_line(&mut buffer, command);
        if index == 0 {
            saved = buffer.clone();
        }
        let (bytes, scalars) = measurements(&buffer);
        let capacity = buffer.capacity();
        println!("{buffer} | bytes={bytes} scalars={scalars} capacity={capacity}");
    }

    buffer.clear();
    println!("After clear, bytes = {}", buffer.len());
    println!("Saved command = {saved}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_discards_previous_text() {
        let mut line = String::from("quote 5000 false");
        replace_line(&mut line, "exit");
        assert_eq!(line, "exit");
        replace_line(&mut line, "");
        assert!(line.is_empty());
    }

    #[test]
    fn scalar_count_differs_from_byte_length() {
        assert_eq!(measurements("Rust🦀"), (8, 5));
        assert_eq!(measurements("quote 5000 false"), (16, 16));
        assert_eq!(measurements(""), (0, 0));
    }

    #[test]
    fn clear_preserves_capacity_and_snapshot() {
        let mut line = String::with_capacity(32);
        replace_line(&mut line, "quote 5000 false");
        let saved = line.clone();
        let capacity = line.capacity();
        line.clear();
        assert_eq!(line.capacity(), capacity);
        assert_eq!(saved, "quote 5000 false");
        replace_line(&mut line, "summary");
        assert_eq!(line.capacity(), capacity);
        assert_eq!(saved, "quote 5000 false");
    }

    #[test]
    fn growth_preserves_value_size() {
        let mut line = String::new();
        let before = size_of_val(&line);
        replace_line(&mut line, &"R".repeat(100));
        assert_eq!(line.len(), 100);
        assert!(line.capacity() >= line.len());
        assert_eq!(size_of_val(&line), before);
    }
}
