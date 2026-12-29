# Day 06 — Solutions

[Lesson](./README.md) · [Exercises](./EXERCISES.md) · [Quick reference](./CHEATSHEET.md)

Try independently first. These are possible answers and each Rust example is tested by CI.

## A. Write programs

### 1. Three loop constructs

```rust
fn main() {
    let mut n = 1;
    loop {
        println!("{n}");
        if n == 5 {
            break;
        }
        n += 1;
    }

    let mut n = 1;
    while n <= 5 {
        println!("{n}");
        n += 1;
    }

    for n in 1..=5 {
        println!("{n}");
    }
}
```

loop exits when a break is reached. while exits when its condition becomes false. The for loop finishes when the range is exhausted. The output is the same sequence three times.

### 2. Countdown

```rust
fn countdown(mut remaining: u8) -> Vec<u8> {
    let mut numbers = Vec::new();
    while remaining > 0 {
        numbers.push(remaining);
        remaining -= 1;
    }
    numbers
}

fn main() {
    assert_eq!(countdown(0), []);
    assert_eq!(countdown(1), [1]);
    assert_eq!(countdown(5), [5, 4, 3, 2, 1]);
    for n in countdown(5) {
        println!("{n}");
    }
}
```

Vec is a growable collection, a preview of a later lesson; it lets us test the sequence. You can use a simple println! in the while body instead.

### 3. Sum from 1 through n

```rust
fn sum_to(n: u32) -> u64 {
    let mut sum = 0u64;
    for value in 1..=n {
        sum += u64::from(value);
    }
    sum
}

fn main() {
    assert_eq!(sum_to(0), 0);
    assert_eq!(sum_to(1), 1);
    assert_eq!(sum_to(5), 15);
}
```

The sum of 1 through n is n(n+1)/2. At u32::MAX this is (2^32 - 1) × 2^31, which is less than u64::MAX. Running billions of iterations is slow, so we reason about that boundary rather than execute it in a normal beginner test. A formula would be more efficient.

### 4. Loop result

```rust
fn twice_at_five() -> i32 {
    let mut count = 0;
    loop {
        count += 1;
        if count == 5 {
            break count * 2;
        }
    }
}

fn main() {
    assert_eq!(twice_at_five(), 10);
}
```

The loop is the function's tail expression. break supplies its result.

### 5. Continue and break

```rust
fn main() {
    for n in 1..=10 {
        if n % 2 != 0 {
            continue;
        }
        println!("{n}");
    }

    for n in 1..=10 {
        if n >= 6 {
            break;
        }
        println!("{n}");
    }
}
```

First sequence: 2, 4, 6, 8, 10. Second sequence: 1, 2, 3, 4, 5.

### 6. Nested iteration and labels

```rust
fn main() {
    let mut count = 0;
    for row in 1..=3 {
        for col in 1..=2 {
            println!("({row}, {col})");
            count += 1;
        }
    }
    assert_eq!(count, 6);

    let mut count = 0;
    'outer: for row in 1..=3 {
        for col in 1..=2 {
            if (row, col) == (2, 2) {
                break 'outer;
            }
            println!("({row}, {col})");
            count += 1;
        }
    }
    assert_eq!(count, 3);
}
```

The second loop prints (1,1), (1,2), (2,1). Because break occurs before printing, (2,2) is not printed.

### 7. Slice subtotal

```rust
fn sum_prices(values: &[u32]) -> u64 {
    let mut subtotal = 0u64;
    for &price in values {
        subtotal = subtotal.checked_add(u64::from(price))
            .expect("subtotal exceeds u64");
    }
    subtotal
}

fn main() {
    assert_eq!(sum_prices(&[]), 0);
    assert_eq!(sum_prices(&[10]), 10);
    assert_eq!(sum_prices(&[10, 20, 30, 40]), 100);
    assert_eq!(
        sum_prices(&[u32::MAX, u32::MAX]),
        2 * u64::from(u32::MAX)
    );
}
```

The checked addition panics with a descriptive message if the sum cannot fit, rather than returning a wrapped result. Later lessons will teach returning errors instead of panicking.

### 8. Counting signs

```rust
fn count_signs(values: &[i32]) -> (usize, usize, usize) {
    let (mut positive, mut negative, mut zero) = (0, 0, 0);
    for &value in values {
        match value {
            n if n > 0 => positive += 1,
            n if n < 0 => negative += 1,
            _ => zero += 1,
        }
    }
    (positive, negative, zero)
}

fn main() {
    assert_eq!(count_signs(&[1, -2, 0, 3]), (2, 1, 1));
    assert_eq!(count_signs(&[]), (0, 0, 0));
}
```

### 9. First matching index

```rust
fn find_first(values: &[i32], target: i32) -> Option<usize> {
    for (index, &value) in values.iter().enumerate() {
        if value == target {
            return Some(index);
        }
    }
    None
}

fn main() {
    assert_eq!(find_first(&[3, 7, 7, 9], 7), Some(1));
    assert_eq!(find_first(&[3, 7, 9], 5), None);
    assert_eq!(find_first(&[], 5), None);
}
```

### 10. Mutate elements

```rust
fn main() {
    let mut values = [1, 2, 3];
    for value in values.iter_mut() {
        *value *= 2;
    }
    assert_eq!(values, [2, 4, 6]);
}
```

### 11. Borrow strings

```rust
fn main() {
    let words = [String::from("Hello"), String::from("Rust")];
    for word in &words {
        println!("{word}");
    }
    assert_eq!(words[1], "Rust");
}
```

### 12. Optional iterator pipeline

```rust
fn main() {
    let values = [1, 2, 3, 4, 5];
    let mut total = 0;
    for value in values {
        if value % 2 == 0 {
            total += value * value;
        }
    }
    let pipeline_total: i32 = values.iter().copied()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * n)
        .sum();
    assert_eq!(total, 20);
    assert_eq!(pipeline_total, total);
}
```

## B. Fix the compiler errors

### B1 and B2

Make the counter mutable and use a Boolean condition.

```rust
fn main() {
    let mut n = 0;
    while n < 3 {
        n += 1;
    }
    assert_eq!(n, 3);
}
```

### B3 and B4

Use loop-local variables inside their scope, or return a result separately. Use loop if you want break with a value.

```rust
fn main() {
    let mut last = 0;
    for i in 0..3 {
        last = i;
    }
    assert_eq!(last, 2);

    let n = loop {
        break 10;
    };
    assert_eq!(n, 10);
}
```

### B5

Choose compatible break result types.

```rust
fn main() {
    let result = loop {
        if std::hint::black_box(true) {
            break 10;
        }
        break 20;
    };
    assert_eq!(result, 10);
}
```

### B6 and B7

Use a mutable borrow to change elements, or a shared borrow to preserve an owned array after iterating.

```rust
fn main() {
    let mut values = [1, 2, 3];
    for value in &mut values {
        *value += 1;
    }
    assert_eq!(values, [2, 3, 4]);

    let words = [String::from("Hello"), String::from("Rust")];
    for word in &words {
        println!("{word}");
    }
    println!("{words:?}");
}
```

### B8

continue needs an enclosing loop.

```rust
fn main() {
    for n in 1..=3 {
        if n == 2 {
            continue;
        }
        println!("{n}");
    }
}
```

## C. Trace and debug

13. Exclusive range 1..5 visits 1, 2, 3, 4. Inclusive range 1..=5 also visits 5.
14. break prints 1, 2 and stops; continue prints 1, 2, 4, 5.
15. 5..1 is empty. Use (1..=5).rev().
16. Use 0..length, not 0..=length. Direct iteration avoids index mistakes.

```rust
fn main() {
    let values = [10, 20, 30];
    for index in 0..values.len() {
        println!("{}", values[index]);
    }
    for value in values {
        println!("{value}");
    }
}
```

17. At n == 2, continue skips the increment forever. Increment before the check while ensuring the bounds remain correct.

```rust
fn main() {
    let mut n = 0;
    while n < 5 {
        n += 1;
        if n == 2 {
            continue;
        }
        println!("{n}");
    }
    assert_eq!(n, 5);
}
```

18. mut value only changes the local copy for Copy elements. &mut values gives mutable references to the original elements.
19. 200 + 200 is 400, too large for u8. Convert to u16 before adding.

```rust
fn main() {
    let mut sum = 0u16;
    for n in [200u8, 200] {
        sum += u16::from(n);
    }
    assert_eq!(sum, 400);
}
```

20. Zero isn't a member of the all-negative input and would incorrectly exceed every element. Use absence initially; match the current best.

```rust
fn maximum(values: &[i32]) -> Option<i32> {
    let mut best = None;
    for &value in values {
        best = Some(match best {
            Some(previous) if previous >= value => previous,
            _ => value,
        });
    }
    best
}

fn main() {
    assert_eq!(maximum(&[-9, -4, -7]), Some(-4));
    assert_eq!(maximum(&[]), None);
}
```

## D. Project explanation

[Complete program](./src/main.rs) · [Integration test](./tests/output.rs)

The summary loop examines each tuple. A blocked record increments rejected and continues before checking amount. An unblocked zero increments invalid and continues. Accepted records increment accepted and accumulate the original amount and individually rounded discount. Net is gross - discounts. Each accepted discount is at most its original amount, so subtraction is safe. Six u32 inputs fit into u64 even at maximum.

The sample accepted amounts are 5000, 2000, 1000 and 999. Gross is 8999. Discounts are 1000, 200, 50 and 0, totaling 1250. Net is 7749.

```bash
cargo fmt --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked
```

## E. Assessment answers

1. One execution of a loop body.
2. loop for explicit exit; while for a Boolean condition; for to process iterable values.
3. Its body executes zero times.
4. Conditions must evaluate to bool; integers have no implicit truthiness.
5. Reassigning or incrementing an immutable local binding is not allowed.
6. The exclusive range excludes 5; the inclusive range includes 5.
7. (1..=5).rev().
8. An array of length n has valid indices 0 through n-1; index n is invalid.
9. An exit condition may never become true or program progress may be missing.
10. break exits the loop; continue skips to the next iteration.
11. It can skip a required counter update, leaving the same condition true indefinitely.
12. loop.
13. Rust rejects incompatible result types.
14. The innermost enclosing loop.
15. Declare 'outer: and use break 'outer (or continue 'outer).
16. The binding is local to the loop body.
17. Successive (index, item) tuples, where iter supplies shared references.
18. By-value iteration consumes non-Copy input or copies Copy input; borrowed iteration keeps the original available.
19. i32 is Copy, so its arrays are Copy. String is not Copy.
20. Iterate via &mut array or iter_mut and dereference to assign.
21. A borrowed view of elements without a fixed length in the slice type; functions can accept arrays of varying lengths.
22. Repeated addition or multiplication can exceed the original element type.
23. Use return on the first matching item.
24. The business rules exclude rejected or invalid amounts; early continue keeps them out of calculations.
25. Assert counts sum to batch length and gross equals discount plus net. Test empty-equivalent, boundary, rejected, invalid and maximum-value cases.

[Back to the lesson](./README.md).
