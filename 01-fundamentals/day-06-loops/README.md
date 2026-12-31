# Day 06 — Loops and Iteration

[Course home](../../README.md) · [Day 05](../day-05-control-flow/README.md) · [Course index](../README.md)

**Level:** Beginner · **Suggested study time:** 2–3 hours, at your own pace.

Day 05 taught decisions. Today we learn repetition: process every item in an order, count results, search for an item, and repeat work without copying statements.

## Learning outcomes

- Use loop, while and for, and choose the appropriate construct.
- Understand iteration, counters, conditions, termination, ranges and boundaries.
- Use break, continue, loop result values, nested loops and labels.
- Traverse arrays directly, with indices, and with references.
- Preview slices, iter, iter_mut, into_iter and enumerate.
- Recognize infinite loops, off-by-one errors, indexing panics, overflow and ownership mistakes.
- Combine loops with earlier functions, tuples, arrays, Boolean conditions and match.
- Build and test a batch order summary using all the fundamentals.

## Start here

From the cloned repository:

```bash
cd 01-fundamentals/day-06-loops
cargo run
cargo test
```

For independent experiments, create a package outside the course repository:

```powershell
cd "$HOME/rust-learning"
cargo new day_06_loops --edition 2024
cd day_06_loops
code .
```

Replace src/main.rs with one complete example at a time. Predict the outcome, run cargo check or cargo run, then explain why. Examples marked intentionally broken will not compile; expected-panic examples deliberately fail at runtime. Do not run an unbounded loop without a plan to stop it (Ctrl+C in the terminal). The runnable examples below all terminate or intentionally panic.

[Exercises](./EXERCISES.md) · [Solutions](./SOLUTIONS.md) · [Quick reference](./CHEATSHEET.md)

## 1. Why loops?

Imagine printing the numbers 1 to 5. Repeating five println! statements works, but a loop expresses what changes and what stays the same.

```rust
fn main() {
    for number in 1..=5 {
        println!("{number}");
    }
}
```

```text
1
2
3
4
5
```

An iteration is one execution of the loop body. You can iterate over numbers or items, accumulate a result, search for a match or repeat until a condition changes.

| Construct | Best when |
|---|---|
| loop | You want to repeat until an explicit break or other exit |
| while | Repeat while a Boolean condition is true |
| for | Visit each item from an iterator or iterable value |

## 2. loop: repeat until an exit

```rust
fn main() {
    let mut count = 1;
    loop {
        println!("{count}");
        if count == 5 {
            break;
        }
        count += 1;
    }
    println!("Finished");
}
```

Output: 1 through 5, followed by Finished.

```text
enter loop
            |
        execute body
            |
       break reached?
        /         \
       yes         no
        |           |
       exit     repeat body
```

loop has no built-in condition. An explicit break leaves the innermost loop (unless a label selects another one). return leaves the current function; panic interrupts execution. A loop that never exits can keep running indefinitely, so make progress toward termination.

### Counter trace

| Iteration | count at entry | Prints | break? |
|---:|---:|---:|---|
| 1 | 1 | 1 | No |
| 2 | 2 | 2 | No |
| 3 | 3 | 3 | No |
| 4 | 4 | 4 | No |
| 5 | 5 | 5 | Yes |


### A — Starting from zero

```rust
fn main() {
    let mut count = 0;
    loop {
        println!("{count}");
        if count == 3 {
            break;
        }
        count += 1;
    }
}
```

Prints 0, 1, 2, 3. Starting at zero adds a fourth iteration.


### B — Immutable counter

```rust,compile_fail
fn main() {
    let count = 0;
    loop {
        if count == 3 {
            break;
        }
        count += 1;
    }
}
```

Intentionally broken: changing the binding requires mut. Connect this to Day 02.


### C — Breaking before printing

```rust
fn main() {
    let mut count = 0;
    loop {
        if count == 3 {
            break;
        }
        println!("{count}");
        count += 1;
    }
}
```

Prints 0, 1, 2. The terminating value is not printed because break runs first.


### Missing progress: a logic bug

The following is only an illustration, not a runnable test:

```text
let count = 0;
loop {
    if count == 3 {
        break;
    }
    // No update, so the condition remains false forever.
}
```

A program may compile yet fail to terminate. Always identify what changes on each iteration and how that leads to an exit.

## 3. Returning a value from loop

Unlike while and for, a loop expression can return a value through break value. Each value-producing break targeting that loop needs a compatible result type.

```rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 5 {
            break count * 2;
        }
    };
    assert_eq!(result, 10);
    println!("{result}");
}
```

This is another expression, just like a block, if or match. The semicolon terminates the let statement, not the break result.


### D — Incompatible break types

```rust,compile_fail
fn main() {
    let result = loop {
        if std::hint::black_box(true) {
            break 10;
        }
        break "Ten";
    };
    println!("{result}");
}
```

Intentionally broken: integer and string break values are incompatible, even if only one path executes.


### E — break without a value

```rust
fn main() {
    let result = loop {
        break;
    };
    assert_eq!(result, ());
}
```

A bare break supplies unit, so the loop result is ().


## 4. while: repeat while a condition is true

```rust
fn main() {
    let mut number = 3;
    while number > 0 {
        println!("{number}");
        number -= 1;
    }
    println!("Liftoff!");
}
```

```text
3
2
1
Liftoff!
```

The condition is checked before every iteration, including the first. The body might execute zero times. The condition must be Boolean.


### A — Zero iterations

```rust
fn main() {
    let number = 0;
    while number > 0 {
        println!("Inside");
    }
    println!("Outside");
}
```

Only prints Outside.


### B — Inclusive versus strict condition

```rust
fn main() {
    let mut number = 1;
    while number <= 3 {
        println!("{number}");
        number += 1;
    }
    assert_eq!(number, 4);
}
```

Prints 1, 2, 3; after the final increment, the condition is false.


### C — Non-Boolean condition

```rust,compile_fail
fn main() {
    let number = 3;
    while number {
        println!("Inside");
    }
}
```

Intentionally broken: Rust does not convert integers to bool implicitly.


### D — Value break in while

```rust,compile_fail
fn main() {
    let mut count = 0;
    let result = while count < 3 {
        count += 1;
        if count == 2 {
            break count;
        }
    };
    println!("{result}");
}
```

Intentionally broken: while does not support break with a value. Use loop, a variable outside the while, or return from a function.


### A bounded countdown with unsigned values

```rust
fn main() {
    let mut remaining: u8 = 3;
    while remaining > 0 {
        println!("{remaining}");
        remaining -= 1;
    }
    assert_eq!(remaining, 0);
}
```

The condition protects subtraction from underflow. Do not use remaining >= 0 as the condition for an unsigned type; it is always true.

## 5. for and ranges

for visits each item from an iterable value, using Rust's iterator protocol. The loop variable gets a new binding for each item. You do not need to manually increment a counter just to visit a range.

```rust
fn main() {
    for number in 1..5 {
        println!("{number}");
    }
}
```

Prints 1, 2, 3, 4. The ending 5 is excluded.

| Range | Values |
|---|---|
| 0..3 | 0, 1, 2 |
| 0..=3 | 0, 1, 2, 3 |
| 3..3 | none |
| 3..=3 | 3 |
| 5..1 | none (not a descending range) |


### A — Exclusive upper bound

```rust
fn main() {
    let mut sum = 0;
    for n in 1..5 {
        sum += n;
    }
    assert_eq!(sum, 10);
}
```

Visits 1, 2, 3, 4; sum is 10.


### B — Inclusive upper bound

```rust
fn main() {
    let mut sum = 0;
    for n in 1..=5 {
        sum += n;
    }
    assert_eq!(sum, 15);
}
```

Visits 1 through 5; sum is 15.


### C — Empty range

```rust
fn main() {
    let mut count = 0;
    for _ in 5..1 {
        count += 1;
    }
    assert_eq!(count, 0);
}
```

The body never executes. A descending sequence needs reversal.


### D — Reverse iteration

```rust
fn main() {
    for n in (1..=5).rev() {
        println!("{n}");
    }
}
```

Prints 5, 4, 3, 2, 1. rev is an iterator method that reverses an iterable range capable of double-ended iteration.


### E — Skip by two

```rust
fn main() {
    for n in (0..=10).step_by(2) {
        println!("{n}");
    }
}
```

Prints 0, 2, 4, 6, 8, 10. step_by uses a positive step; zero would panic.


### F — Loop variable scope

```rust,compile_fail
fn main() {
    for n in 1..=3 {
        println!("{n}");
    }
    println!("{n}");
}
```

Intentionally broken: n exists only inside the for body.


### G — break value from for

```rust,compile_fail
fn main() {
    let result = for n in 1..=3 {
        if n == 2 {
            break n;
        }
    };
    println!("{result}");
}
```

Intentionally broken: for does not return values using break value.


### Off-by-one errors

If an array has length 3, its indices are 0, 1, 2. Using 0..=len includes index 3, which is out of bounds. A range of indices should normally be 0..len.

## 6. break and continue

break stops the current loop. continue skips the remainder of the current iteration and goes to the next one (or rechecks the condition for while). Code after the loop still executes.


### A — Stop at three

```rust
fn main() {
    for n in 1..=5 {
        if n == 3 {
            break;
        }
        println!("{n}");
    }
}
```

Prints 1, 2. The loop stops completely at 3.


### B — Skip three

```rust
fn main() {
    for n in 1..=5 {
        if n == 3 {
            continue;
        }
        println!("{n}");
    }
}
```

Prints 1, 2, 4, 5. Only that iteration is skipped.


### C — Print even numbers only

```rust
fn main() {
    for n in 1..=10 {
        if n % 2 != 0 {
            continue;
        }
        println!("{n}");
    }
}
```

Prints 2, 4, 6, 8, 10.


### D — while progress before continue

```rust
fn main() {
    let mut n = 0;
    while n < 5 {
        n += 1;
        if n == 3 {
            continue;
        }
        println!("{n}");
    }
}
```

Prints 1, 2, 4, 5. Updating before continue avoids skipping progress. If the increment were after continue, the loop could become stuck at 3.


### E — break outside a loop

```rust,compile_fail
fn main() {
    break;
}
```

Intentionally broken: break requires an enclosing loop or an appropriately labeled block (advanced).


## 7. Nested loops and labels

A loop can contain another loop. The inner loop repeats for every outer iteration.

```rust
fn main() {
    for row in 1..=2 {
        for col in 1..=3 {
            println!("({row}, {col})");
        }
    }
}
```

```text
(1, 1)
(1, 2)
(1, 3)
(2, 1)
(2, 2)
(2, 3)
```

The total number of inner-body executions here is 2 × 3 = 6. With large ranges nested iteration can be expensive.


### A — Ordinary break

```rust
fn main() {
    for row in 1..=3 {
        for col in 1..=3 {
            if col == 2 {
                break;
            }
            println!("({row}, {col})");
        }
    }
}
```

Prints (1, 1), (2, 1), (3, 1). Only the inner loop is stopped.


### B — Labeled break

```rust
fn main() {
    'outer: for row in 1..=3 {
        for col in 1..=3 {
            if row == 2 && col == 2 {
                break 'outer;
            }
            println!("({row}, {col})");
        }
    }
}
```

Prints (1, 1), (1, 2), (1, 3), (2, 1). The label selects the outer loop, so both loops end.


### C — Labeled continue

```rust
fn main() {
    'outer: for row in 1..=3 {
        for col in 1..=3 {
            if col == 2 {
                continue 'outer;
            }
            println!("({row}, {col})");
        }
    }
}
```

Prints (1, 1), (2, 1), (3, 1). Each time col reaches 2 it advances the outer loop.


Labels begin with an apostrophe followed by a name, and the declaration ends with a colon. Use labels when they make multi-loop control flow clearer.


## 8. Iterating over arrays and tuples

From Day 03, an array stores elements of one type and has a fixed length. Instead of hard-coding every index, process all elements with for.

```rust
fn main() {
    let prices = [10, 20, 30];
    let mut subtotal = 0;
    for price in prices {
        subtotal += price;
    }
    assert_eq!(subtotal, 60);
}
```

The subtotal is an accumulator: its value represents the total of the elements processed so far.

| Price | Previous subtotal | New subtotal |
|---:|---:|---:|
| 10 | 0 | 10 |
| 20 | 10 | 30 |
| 30 | 30 | 60 |

### Iterate over indices only when you need them

```rust
fn main() {
    let prices = [10, 20, 30];
    for index in 0..prices.len() {
        println!("Index {index}: {}", prices[index]);
    }
}
```

Output: Index 0: 10, Index 1: 20, Index 2: 30.


### A — Direct iteration

```rust
fn main() {
    let values = [3, 6, 9];
    let mut sum = 0;
    for value in values {
        sum += value;
    }
    assert_eq!(sum, 18);
}
```

Use direct iteration when you only need each value, not the index.


### B — Indexing out of bounds

```rust,should_panic
fn main() {
    let values = [3, 6, 9];
    let last_index = std::hint::black_box(values.len());
    println!("{}", values[last_index]);
}
```

Expected runtime panic: valid indices are 0, 1, 2, not 3. black_box ensures the example demonstrates a runtime error rather than a known-out-of-bounds compiler diagnostic. Using 0..=values.len() in an indexing loop makes the same off-by-one mistake.


### C — Enumerate

```rust
fn main() {
    let prices = [10, 20, 30];
    for (index, price) in prices.iter().enumerate() {
        println!("#{index}: {price}");
    }
}
```

enumerate supplies a tuple (usize index, item), which we destructure. Index starts at zero. The iter method yields shared references (more below).


### D — Destructure array elements

```rust
fn main() {
    let items = [(10, 2), (20, 3), (30, 1)];
    let mut sum = 0;
    for (price, quantity) in items {
        sum += price * quantity;
    }
    assert_eq!(sum, 110);
}
```

Each element is a tuple. Its price and quantity are unpacked into local bindings. Inputs are small here; widen before arithmetic for wider integer input types.


## 9. Iteration by value, shared reference and mutable reference

This section previews ownership and borrowing, which we will study in depth later. It matters because iterating through data can either consume it, read it or mutate it.

| Syntax | Item for an array of T | Effect |
|---|---|---|
| for value in array | T | IntoIterator by value; moves non-Copy arrays or copies Copy arrays |
| for value in &array | &T | Shared borrow; read each element |
| for value in &mut array | &mut T | Mutable borrow; modify each element |
| array.iter() | &T | Explicit shared iterator |
| array.iter_mut() | &mut T | Explicit mutable iterator |
| array.into_iter() | T (Rust 2024) | Explicit by-value iterator |

### Copy values

```rust
fn main() {
    let numbers = [10, 20, 30];
    for number in numbers {
        println!("{number}");
    }
    println!("{numbers:?}");
}
```

An array of Copy values such as i32 is Copy. The original array remains available after by-value iteration. Do not assume all arrays are Copy.


### A — Moving non-Copy data

```rust,compile_fail
fn main() {
    let words = [String::from("Rust"), String::from("Loops")];
    for word in words {
        println!("{word}");
    }
    println!("{words:?}");
}
```

Intentionally broken: iterating by value consumes the array of owned Strings. The original cannot be used afterward.


### B — Borrow instead

```rust
fn main() {
    let words = [String::from("Rust"), String::from("Loops")];
    for word in &words {
        println!("{word}");
    }
    assert_eq!(words[0], "Rust");
}
```

Borrowing keeps the original owned array available. word is a shared reference, not an owned String.


### C — Explicit shared iteration

```rust
fn main() {
    let values = [10, 20, 30];
    let mut sum = 0;
    for value in values.iter() {
        sum += *value;
    }
    assert_eq!(sum, 60);
    assert_eq!(values[0], 10);
}
```

The * operator dereferences a shared reference to read the i32 value. References are covered fully in later ownership lessons.


### D — Mutate elements

```rust
fn main() {
    let mut values = [1, 2, 3];
    for value in &mut values {
        *value *= 2;
    }
    assert_eq!(values, [2, 4, 6]);
}
```

A mutable reference lets us update each existing element. The array binding must be mutable.


### E — Shared borrow cannot mutate

```rust,compile_fail
fn main() {
    let values = [1, 2, 3];
    for value in &values {
        *value *= 2;
    }
}
```

Intentionally broken: shared references do not permit this mutation. Use a mutable array and a mutable reference.


### F — Changing a local copy

```rust
fn main() {
    let values = [1, 2, 3];
    for mut value in values {
        value *= 2;
        println!("{value}");
    }
    assert_eq!(values, [1, 2, 3]);
}
```

Prints 2, 4, 6, but the original array is unchanged. value is a copied element, not a mutable reference to the array.


## 10. Slices: accept varying lengths

In Day 04, our functions accepted arrays of exactly three elements. A shared slice is a borrowed view of a sequence. The length is not part of the slice type.

```rust
fn subtotal(items: &[u32]) -> u64 {
    let mut total = 0u64;
    for &item in items {
        total = total.checked_add(u64::from(item))
            .expect("sum exceeds u64");
    }
    total
}

fn main() {
    let three = [10, 20, 30];
    let four = [10, 20, 30, 40];
    assert_eq!(subtotal(&three), 60);
    assert_eq!(subtotal(&four), 100);
    assert_eq!(subtotal(&[]), 0);
}
```

The pattern &item unpacks a shared reference to a Copy u32. The function accepts arrays of different lengths via slice borrowing, including an empty slice. The checked addition prevents silent overflow, but expect will panic if the sum cannot fit; proper error handling is a later topic. For small known input sizes, widening before arithmetic is enough to prove a bound.

## 11. Accumulate, count and search

Combine the previous days' functions and conditions.


### A — Count matching values

```rust
fn main() {
    let values = [4, 7, 9, 12, 15, 20];
    let mut even_count = 0;
    for value in values {
        if value % 2 == 0 {
            even_count += 1;
        }
    }
    assert_eq!(even_count, 3);
}
```

The count changes only when the Boolean condition is true.


### B — Sum selected values

```rust
fn main() {
    let values = [10, 20, 30, 40];
    let mut sum = 0;
    for value in values {
        if value < 25 {
            continue;
        }
        sum += value;
    }
    assert_eq!(sum, 70);
}
```

Skips 10 and 20; adds only 30 and 40.


### C — Search and early return

```rust
fn contains(values: &[i32], target: i32) -> bool {
    for &value in values {
        if value == target {
            return true;
        }
    }
    false
}

fn main() {
    assert!(contains(&[10, 20, 30], 20));
    assert!(!contains(&[10, 20, 30], 40));
    assert!(!contains(&[], 10));
}
```

The function stops as soon as it finds the first match. No indexing is needed.


### D — Find a maximum safely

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
    assert_eq!(maximum(&[-8, -3, -10]), Some(-3));
    assert_eq!(maximum(&[]), None);
}
```

Option is a preview of a later lesson: Some carries a value, None represents absence. Initializing a maximum to 0 is wrong for an all-negative array; absence also handles an empty slice.


### E — Match inside a loop

```rust
fn main() {
    let values = [1, 0, -1, 2];
    let mut positive = 0;
    let mut zero = 0;
    let mut negative = 0;
    for value in values {
        match value {
            n if n > 0 => positive += 1,
            n if n < 0 => negative += 1,
            _ => zero += 1,
        }
    }
    assert_eq!((positive, zero, negative), (2, 1, 1));
}
```

Combine pattern matching, guards, mutation and tuple results.


### Overflow during repeated arithmetic

Even when each element fits the accumulator type, their sum may not. For example, adding two values of 200 in u8 would exceed 255. Choose a sufficiently wide accumulator and convert before adding, or use checked arithmetic.

```rust
fn main() {
    let values: [u8; 2] = [200, 200];
    let mut sum = 0u16;
    for value in values {
        sum += u16::from(value);
    }
    assert_eq!(sum, 400);
}
```

## 12. Iterator methods preview (optional)

An iterator is a value that can produce successive items. Rust's iterator methods are generally lazy: adapters such as map and filter do not execute their transformation until items are requested by a consumer such as sum, collect, or for. We will study the Iterator trait, closures and collections later.

```rust
fn main() {
    let values = [1, 2, 3, 4, 5];
    let total: i32 = values.iter()
        .copied()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * n)
        .sum();
    assert_eq!(total, 20);
}
```

For the small values here, this filters to 2 and 4, squares them (4 and 16), then sums 20. The vertical bars introduce a closure parameter; closures come later. The equivalent basic for version is:

```rust
fn main() {
    let values = [1, 2, 3, 4, 5];
    let mut total = 0;
    for value in values {
        if value % 2 == 0 {
            total += value * value;
        }
    }
    assert_eq!(total, 20);
}
```

### zip and while let (optional)

```rust
fn main() {
    let names = ["Notebook", "Pen"];
    let quantities = [2, 5];
    for (name, quantity) in names.iter().zip(quantities.iter()) {
        println!("{name}: {quantity}");
    }
}
```

zip pairs successive items from two iterators and stops when either ends. It does not guarantee equal lengths.

```rust
fn main() {
    let values = [10, 20, 30];
    let mut iterator = values.iter();
    let mut sum = 0;
    while let Some(value) = iterator.next() {
        sum += *value;
    }
    assert_eq!(sum, 60);
}
```

This is a preview of pattern-based repetition: next returns Some(item) until the iterator is exhausted here, then None ends the loop. For this task, prefer the simpler for loop.

## 13. Choosing a loop and avoiding bugs

| Problem | Choose |
|---|---|
| Process every element or known range | for |
| Repeat while a Boolean is true | while |
| Repeat until an explicit stop or return a break value | loop |
| Exit one loop entirely | break |
| Skip just one iteration | continue |
| Exit or advance a named enclosing loop | labeled break or continue |

- **Termination:** identify how the condition or break becomes reachable.
- **Boundaries:** distinguish inclusive versus exclusive ranges; test empty and single-item inputs.
- **Correctness:** check the accumulator after each iteration and test realistic examples.
- **Safety:** avoid indexing when direct iteration is clearer. Bounds are checked at runtime if not proved statically.
- **Overflow:** widen before arithmetic or handle checked results. Repetition can amplify overflow.
- **Ownership:** decide whether each item should be moved, copied, borrowed or mutated.
- **Performance:** nested loops multiply the amount of work; do not add extra loops without a reason.

## 14. Mini-project: Batch order summary

Extend Day 05. Instead of one order, process six order records. Each tuple contains (amount in whole rupees, is_blocked). The same discount thresholds apply:

| Amount (INR) | Blocked | Expected status |
|---:|:---:|---|
| 5000 | false | Accepted, 20% |
| 2000 | false | Accepted, 10% |
| 1000 | false | Accepted, 5% |
| 999 | false | Accepted, 0% |
| 0 | false | Invalid |
| 3000 | true | Rejected |

Business rules:

- Reject blocked customers first and count them.
- Count zero-amount orders as invalid unless already rejected.
- For accepted orders only, choose the discount in descending threshold order.
- Round discounts down to whole rupees using integer division.
- Use u64 for multiplication and monetary accumulators; with only six u32 amounts, all sums are provably representable.
- Return counts (accepted, rejected, invalid) and totals (gross, discount, net), then print the report.
- Use for and continue; do not repeat the same statements six times.

Create discount_percentage(amount: u32) -> u32 and summarize(orders: [(u32, bool); 6]) -> (usize, usize, usize, u64, u64, u64). Use main to supply the records, destructure the returned tuple and print.

Expected output:

```text
Batch Order Summary
Accepted: 4
Rejected: 1
Invalid: 1
Gross Amount: 8999
Discount: 1250
Net Amount: 7749
```

Try it independently before opening [the reference implementation](./src/main.rs). Test all rejected, all invalid, all accepted, thresholds, rounding and maximum allowed amounts. This fixed-size whole-rupee example is for learning; actual payment flows require minor units, validated domain models, currency policies and appropriate error handling. Do not use it as a production checkout system.

## Completion checklist

- [ ] I can choose loop, while or for and explain the termination condition.
- [ ] I can predict exclusive and inclusive range values.
- [ ] I understand break, continue, loop result values and labels.
- [ ] I can explain why an off-by-one error or bad progress can cause incorrect behavior.
- [ ] I can iterate over arrays and tuples, accumulate values and count items.
- [ ] I can explain the difference between copying, borrowing and moving elements.
- [ ] I can use a shared slice for arrays with varying lengths.
- [ ] I can combine functions, conditions and loops to search or summarize data.
- [ ] I completed the exercises and mini-project independently and ran tests.
- [ ] I attempted the final assessment.

## Further reading

- [The Rust Book — Control flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
- [The Rust Book — Slices](https://doc.rust-lang.org/book/ch04-03-slices.html)
- [The Rust Book — Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html)
- [Rust Reference — Loop expressions](https://doc.rust-lang.org/reference/expressions/loop-expr.html)
- [Iterator documentation](https://doc.rust-lang.org/std/iter/trait.Iterator.html)

**Next:** [Day 07 — Revision and a small command-line project](../day-07-revision-cli/README.md). [Course index](../README.md).
