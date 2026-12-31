# Day 07 — Fundamentals Revision and CLI Project

[Course home](../../README.md) · [Day 06](../day-06-loops/README.md) · [Course index](../README.md)

**Stage 1 checkpoint** · **Level:** Beginner · **Suggested time:** 3–5 hours, split into sessions.

This is the final lesson of our first stage. We do not just memorize syntax: we combine what we know to build a small terminal application, predict behavior, debug mistakes and verify results.

The next stage (Days 08–15) introduces memory, ownership and borrowing in depth. Day 07 intentionally previews a few standard-library features needed for a real command-line interface; you do not need to master those advanced concepts yet.

## Learning plan

1. Revise the six previous lessons.
2. Predict the outputs and diagnose intentional errors.
3. Learn the minimum new terminal-input tools.
4. Build the Order Desk CLI independently.
5. Run tests, try invalid commands and check boundary conditions.
6. Complete the [Stage 1 assessment](./ASSESSMENT.md); only then compare [solutions](./SOLUTIONS.md).

## 1. Recap Days 01–06

| Day | Core skills | Review |
|---|---|---|
| 01 | Toolchain, Cargo, binary entry point, println! and diagnostics | [Day 01](../day-01-setup-and-hello-world/README.md) |
| 02 | Bindings, mutability, constants, shadowing | [Day 02](../day-02-variables-and-mutability/README.md) |
| 03 | Scalar and compound types, conversions, overflow, arrays and tuples | [Day 03](../day-03-data-types/README.md) |
| 04 | Functions, parameters, results, expressions and scope | [Day 04](../day-04-functions/README.md) |
| 05 | Conditions, logical operators, match and guard clauses | [Day 05](../day-05-control-flow/README.md) |
| 06 | Loops, ranges, iteration, break, continue and accumulators | [Day 06](../day-06-loops/README.md) |

## 2. Start a practice project

From the cloned repository:

```bash
cd 01-fundamentals/day-07-revision-cli
cargo test
cargo run
```

The application reads commands until exit or end-of-input. Type help for instructions. To experiment without editing the reference, create a separate package:

```powershell
cd "$HOME/rust-learning"
cargo new day_07_practice --edition 2024
cd day_07_practice
code .
```

In a terminal, use cargo check, cargo run, cargo fmt, cargo clippy and cargo test. For broken examples, run cargo check and read the diagnostic. Replace src/main.rs with one example at a time; do not paste multiple main functions into a single binary.

## 3. Day 01 revision: how Rust programs run

```rust
fn main() {
    println!("My Rust journey");
    println!("Day {}", 7);
}
```

Expected output: My Rust journey, then Day 7. Cargo manages packages, dependencies, builds and tests. rustc is the compiler, and rustup manages toolchains.

| Command | Use |
|---|---|
| rustc --version | Show compiler version |
| cargo --version | Show Cargo version |
| cargo new name | Create a package |
| cargo check | Type-check and check compilation without producing the final executable |
| cargo run | Build and run |
| cargo build --release | Build optimized release executable |
| cargo test | Run tests |
| cargo fmt | Format Rust source |
| cargo clippy | Check common code-quality issues |


### A — Macro versus function

```rust,compile_fail
fn main() {
    println("Hello");
}
```

Intentionally broken: println! is a macro, invoked with !. A normal function call does not use !.


### B — Duplicate entry point

```rust,compile_fail
fn main() {}
fn main() {}
```

Intentionally broken: this single binary cannot define two functions named main in the same module. A package can have multiple separate binaries, each with its own main.


## 4. Day 02 revision: change a value or shadow it

```rust
fn main() {
    const MAX_ORDERS: u32 = 1000;
    let mut completed = 0;
    completed += 1;

    let text = "7";
    let text: u32 = text.parse().expect("example contains a number");

    assert_eq!(completed, 1);
    assert_eq!(text, 7);
    assert_eq!(MAX_ORDERS, 1000);
}
```

The second text is a new binding with a different type. This is shadowing, not assigning a string and integer to the same mutable variable. parse and expect are previews; do not use expect for untrusted user input.


### A — Immutable binding

```rust,compile_fail
fn main() {
    let score = 10;
    score = 20;
    println!("{score}");
}
```

Intentionally broken: use mut if you want reassignment.


### B — Mutable type remains fixed

```rust,compile_fail
fn main() {
    let mut value = 10;
    value = "Ten";
    println!("{value}");
}
```

Intentionally broken: mut permits a change of value, not its type.


### C — Shadowing

```rust
fn main() {
    let number = 10;
    let number = "Ten";
    assert_eq!(number, "Ten");
}
```

Compiles. The second let creates a new binding.


## 5. Day 03 revision: data types and safe arithmetic

| Type | Example | Meaning |
|---|---|---|
| u8 | 255u8 | unsigned 8-bit, 0 through 255 |
| i8 | -128i8 | signed 8-bit, -128 through 127 |
| u32 | 5000u32 | unsigned 32-bit integer |
| f64 | 3.14f64 | approximate floating-point number |
| bool | true | Boolean |
| char | 'R' | Unicode scalar value |
| &str | "Rust" | borrowed string slice |
| String | String::from("Rust") | owned growable text |
| (u32, bool) | (5000, false) | tuple |
| [u32; 3] | [10, 20, 30] | fixed-length array |


### A — Value beyond the type range

```rust,compile_fail
fn main() {
    let value: u8 = 256;
    println!("{value}");
}
```

Intentionally broken: 256 lies outside the u8 range.


### B — Signed values in unsigned type

```rust,compile_fail
fn main() {
    let value: u8 = -1;
    println!("{value}");
}
```

Intentionally broken: u8 cannot represent negative numbers.


### C — Mismatched numeric types

```rust,compile_fail
fn main() {
    let a = 10u8;
    let b = 20i32;
    println!("{}", a + b);
}
```

Intentionally broken: no implicit general mixed-integer arithmetic. Use i32::from(a) to widen safely.


### D — Widen before addition

```rust
fn main() {
    let a = 200u8;
    let b = 200u8;
    let total = u16::from(a) + u16::from(b);
    assert_eq!(total, 400);
}
```

Widening before the operation protects the intermediate result. Converting after an overflowing u8 addition cannot recover the intended value.


### E — Destructure and index

```rust
fn main() {
    let order = (5000u32, false);
    let (amount, blocked) = order;
    let prices = [10, 20, 30];
    assert_eq!(amount, 5000);
    assert!(!blocked);
    assert_eq!(prices[1], 20);
}
```

Tuples may contain different types; array elements share a type, and indexing starts at zero.


### F — Array length is part of its type

```rust,compile_fail
fn main() {
    let prices: [u32; 3] = [10, 20];
    println!("{prices:?}");
}
```

Intentionally broken: two items do not satisfy a three-element array type.


## 6. Day 04 revision: reusable functions and expression results

```rust
fn subtotal(prices: [u32; 3]) -> u64 {
    u64::from(prices[0]) + u64::from(prices[1]) + u64::from(prices[2])
}

fn order(prices: [u32; 3], shipping: u32) -> (u64, u64) {
    let sub = subtotal(prices);
    (sub, sub + u64::from(shipping))
}

fn main() {
    let (sub, total) = order([10, 20, 30], 5);
    assert_eq!((sub, total), (60, 65));
}
```

A function may accept inputs and return a reusable value. Printing is a side effect; it returns unit. A function's local variables are not directly accessible in its caller.


### A — Semicolon changes the result

```rust,compile_fail
fn double(value: i32) -> i32 {
    value * 2;
}

fn main() {
    println!("{}", double(5));
}
```

Intentionally broken: the function body produces () rather than i32.


### B — Scope

```rust,compile_fail
fn make_number() {
    let number = 10;
    println!("{number}");
}

fn main() {
    make_number();
    println!("{number}");
}
```

Intentionally broken: number belongs to make_number. Return it or pass data explicitly.


### C — Block expression

```rust
fn main() {
    let total = {
        let base = 100;
        let shipping = 10;
        base + shipping
    };
    assert_eq!(total, 110);
}
```

The outer let statement ends with a semicolon, while the final expression within the block supplies 110.


## 7. Day 05 revision: valid decisions

```rust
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

fn main() {
    assert_eq!(discount_percentage(5000), 20);
    assert_eq!(discount_percentage(2000), 10);
    assert_eq!(discount_percentage(999), 0);
}
```

Check the highest threshold first. Only the first matching branch executes. A program can compile but still implement the wrong business logic.


### A — Boolean guard

```rust
fn safe_divide(a: u32, b: u32) -> bool {
    b != 0 && a / b > 2
}

fn main() {
    assert!(!safe_divide(10, 0));
    assert!(safe_divide(10, 2));
}
```

The divisor check comes first. The right operand is skipped when the left operand is false.


### B — Incompatible if result types

```rust,compile_fail
fn main() {
    let result = if true { 10 } else { "Ten" };
    println!("{result}");
}
```

Intentionally broken: the two branch result types are incompatible.


### C — Non-exhaustive match

```rust,compile_fail
fn main() {
    let amount = 10u32;
    match amount {
        0 => println!("Zero"),
        10 => println!("Ten"),
    }
}
```

Intentionally broken: other u32 values are not covered.


### D — Match on a tuple

```rust
fn main() {
    let record = (5000u32, false);
    let status = match record {
        (_, true) => "Rejected",
        (0, false) => "Invalid",
        (_, false) => "Accepted",
    };
    assert_eq!(status, "Accepted");
}
```

The wildcard ignores the amount when blocked. The patterns are exhaustive and the first matching arm wins.


## 8. Day 06 revision: process repeated input

```rust
fn main() {
    let records = [(5000u32, false), (0, false), (3000, true), (1000, false)];
    let mut gross = 0u64;
    let mut accepted = 0;
    for (amount, blocked) in records {
        if blocked || amount == 0 {
            continue;
        }
        accepted += 1;
        gross += u64::from(amount);
    }
    assert_eq!((accepted, gross), (2, 6000));
}
```


### A — Exclusive or inclusive

```rust
fn main() {
    let mut sum = 0;
    for n in 1..5 {
        sum += n;
    }
    assert_eq!(sum, 10);

    let mut sum = 0;
    for n in 1..=5 {
        sum += n;
    }
    assert_eq!(sum, 15);
}
```

Exclusive range ends before 5; inclusive range includes it.


### B — Break or continue

```rust
fn main() {
    for n in 1..=5 {
        if n == 3 {
            continue;
        }
        if n == 5 {
            break;
        }
        println!("{n}");
    }
}
```

Prints 1, 2, 4. continue skips 3; break stops before printing 5.


### C — Loop result

```rust
fn main() {
    let mut n = 0;
    let result = loop {
        n += 1;
        if n == 3 {
            break n * 10;
        }
    };
    assert_eq!(result, 30);
}
```

loop expressions can return a value using break value.


### D — Return value from for

```rust,compile_fail
fn main() {
    let result = for n in 0..3 {
        break n;
    };
    println!("{result}");
}
```

Intentionally broken: a for (or while) loop does not support a value-bearing break to that loop.


### E — Indexing at length

```rust,should_panic
fn main() {
    let prices = [10, 20, 30];
    let n = std::hint::black_box(prices.len());
    println!("{}", prices[n]);
}
```

Intentionally panics at runtime. An array of length 3 has indices 0, 1, 2. Direct iteration avoids this error.


### F — Iteration and mutation

```rust
fn main() {
    let mut values = [1, 2, 3];
    for n in &mut values {
        *n *= 2;
    }
    assert_eq!(values, [2, 4, 6]);
}
```

Mutable references allow updating the original array elements. Ownership and borrowing will be explored properly in Stage 2.


## 9. Terminal input: minimum new concepts

Until now our programs mostly used fixed inputs. A CLI accepts commands from a terminal or redirected input. Every character typed by a user begins as text; parse and validate it before arithmetic.

### Reading one line

```rust,no_run
use std::io;

fn main() -> io::Result<()> {
    let mut input = String::new();
    println!("Enter a word:");
    io::stdin().read_line(&mut input)?;
    println!("You entered: {}", input.trim());
    Ok(())
}
```

This example waits for input when run manually (rustdoc compiles it without running). String stores the input; &mut lets read_line append to it. trim removes leading and trailing whitespace, including newline characters. The result type io::Result<()> and ? are previews of error handling: if an I/O operation fails, ? returns the error. The final Ok(()) means the operation succeeded. We will revisit these after enums and Result.

### Parse instead of guessing

```rust
fn main() {
    let raw = "5000";
    let amount = match raw.parse::<u32>() {
        Ok(number) => number,
        Err(_) => {
            println!("Invalid amount");
            return;
        }
    };
    assert_eq!(amount, 5000);
}
```

parse attempts to convert text to the requested type. An unsigned integer parser rejects a negative number and values beyond u32::MAX. A Boolean parser accepts the exact lowercase words true and false. Never blindly unwrap user input: malformed text is normal, not a reason for your program to panic.


### A — Invalid input is recoverable

```rust
fn main() {
    for input in ["abc", "-1", "4294967296"] {
        assert!(input.parse::<u32>().is_err());
    }
    assert_eq!("4294967295".parse::<u32>().ok(), Some(u32::MAX));
}
```

Each invalid input fails to parse; the maximum valid u32 succeeds. ok turns a successful Result into Some and an error into None, an optional preview.


### B — Split a command

```rust
fn main() {
    let line = "quote   5000 false";
    let mut words = line.split_whitespace();
    assert_eq!(words.next(), Some("quote"));
    assert_eq!(words.next(), Some("5000"));
    assert_eq!(words.next(), Some("false"));
    assert_eq!(words.next(), None);
}
```

split_whitespace returns an iterator of words. next returns Some(word) when available and None after it finishes. Multiple spaces do not create empty operands.


For this course project, command names and Boolean values are case-sensitive. The amount is parsed as u32 by the standard library. We do not implement quoted arguments or arbitrary text commands.

### Reading lines repeatedly

```rust,no_run
use std::io::{self, BufRead};

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    println!("Type exit to stop.");
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim() == "exit" {
            break;
        }
        println!("Echo: {}", line.trim());
    }
    Ok(())
}
```

The loop reads one line at a time until exit or end-of-input (EOF). Terminal I/O errors are propagated, while ordinary invalid commands should be handled and the program should keep running. We use a buffered reader and a writer in the reference implementation so tests can use in-memory input instead of waiting for keyboard input. The impl Trait signatures and I/O traits are previews, not required new theory today.


## 10. Stage 1 capstone: Order Desk CLI

Build a terminal application that processes orders repeatedly. This is the next step from Day 04's reusable functions, Day 05's order discount calculator, and Day 06's fixed batch report.

### Commands

| Command | Behavior |
|---|---|
| help | List available commands |
| quote 5000 false | Process a 5000-rupee order for an unblocked customer |
| quote 3000 true | Reject a blocked order |
| summary | Print running counts and monetary totals |
| exit | End the program |

The Boolean is explicitly supplied in this exercise. true means blocked; false means unblocked. No authentication or actual payments take place.

### Business rules

1. Parse the amount as u32 and the blocked flag as bool. A malformed command prints an error and does not change any counters.
2. Check blocked first: count a rejected order even if its amount is zero.
3. If unblocked and amount is zero, count an invalid order.
4. Otherwise, count it as accepted and determine its discount: 20% at 5000 or more, 10% at 2000 or more, 5% at 1000 or more, and 0% below.
5. All amounts are whole rupees; discounts round down per order. Widen to u64 before multiplication and accumulation.
6. Track accepted, rejected, invalid, gross, discount and net. Rejected and invalid orders never enter monetary totals.
7. Accept at most 1000 correctly parsed order records per session (including rejected/invalid ones); later quote commands receive a limit error and do not change state. Other commands still work.
8. Empty input lines are ignored; unknown commands or extra/missing arguments are rejected. EOF also finishes the session.

The order limit is a deliberate learning simplification: 1000 multiplied by the maximum u32 amount fits u64, and the count fits u32, so these totals cannot overflow. No real-world claims about safe transaction limits are implied.

### Design the program before coding

```text
start
  |
  v
read next line ---- EOF ----> goodbye
  |
  v
split command
  |
  +-- help ------> print available commands -> next line
  +-- summary ---> print totals ------------> next line
  +-- exit ------> goodbye
  +-- quote -----> parse amount / blocked
                       |
                       +-- malformed -> error -> next line
                       |
                       +-- blocked or zero -> count -> next line
                       |
                       +-- accepted -> discount, update totals -> next line
  +-- other -----> error -------------------> next line
```

Keep calculations separate from I/O so they can be tested.

- discount_percentage(amount: u32) -> u32 returns a rate.
- calculate_order(amount: u32) -> (u64, u64, u64) returns original, discount and net.
- run(input, output) processes sequential commands; mutable counters are local to this function.
- main() connects the terminal to run.

The reference uses a small report helper and a testable I/O function; you can first build a simpler main using stdin and println!, then refactor.

### Example terminal session

Lines beginning with a command are inputs typed by the learner; they are not printed by the application. Whitespace and line endings may differ across terminals.

```text
Order Desk — type help
quote 5000 false
Accepted: original=5000 discount=1000 net=4000
quote 1000 false
Accepted: original=1000 discount=50 net=950
quote 0 false
Invalid order
quote 3000 true
Rejected
quote nope false
Error: amount must be u32 and blocked must be true or false
summary
Accepted: 2
Rejected: 1
Invalid: 1
Gross Amount: 6000
Discount: 1050
Net Amount: 4950
exit
Goodbye.
```

### Build in steps

1. Implement and test the discount function.
2. Write the quote calculation with integer widening.
3. Start a loop over lines and implement help and exit.
4. Match the command and argument count, parse and reject malformed values.
5. Use if and continue to handle valid but rejected/invalid records.
6. Accumulate accepted amounts and discounts; implement summary.
7. Apply the record limit before processing another valid quote.
8. Test boundaries, malformed input, EOF and repeated commands.
9. Run cargo fmt, cargo clippy --all-targets -- -D warnings, and cargo test.

Do not look at the full [reference](./src/main.rs) immediately. The [exercises](./EXERCISES.md) provide a checklist and [solutions](./SOLUTIONS.md) explain the implementation.

### Manual acceptance tests

| Scenario | Expected |
|---|---|
| summary on fresh session | All counts/totals zero |
| quote 999 false | No discount |
| quote 1000 false | Discount 50 |
| quote 1999 false | Discount 99 (round down) |
| quote 2000 false | Discount 200 |
| quote 5000 false | Discount 1000 |
| quote 0 false | Invalid counter increases |
| quote 0 true | Rejected counter increases |
| quote -1 false | Parse error; state unchanged |
| quote 4294967296 false | Parse error; state unchanged |
| quote 4294967295 false | Valid; no arithmetic overflow |
| quote 5000 maybe | Parse error; state unchanged |
| quote 5000 false extra | Command error; state unchanged |
| blank line | Ignored |
| exit | Stops, prints Goodbye |
| EOF | Stops without hanging |

Use tests to check behavior and invariants, not only whether the program compiles. The unit tests run an in-memory session, and integration tests run the actual binary with piped input.

### Scope and limitations

Order Desk is a local educational CLI, not a production checkout, payment processor or authorization system. State exists only for the current process. It does not use networking, a database, credentials, payments, refunds or persistent storage. Real systems need validated domain models, minor currency units, explicit rounding rules, authorization, checked limits, reliable storage and error handling. The line reader is suitable for local practice, not hardened against arbitrarily large input.

## 11. Before moving to Stage 2

Complete the [checkpoint assessment](./ASSESSMENT.md) without answers. Explain why the snippets work or fail. Test your own code and compare with the reference only after a first independent attempt.

- [ ] I can explain the build and execution process.
- [ ] I can distinguish mutability from shadowing.
- [ ] I can choose types and widen numeric values before arithmetic.
- [ ] I can combine functions, tuples and arrays without hard-coded results.
- [ ] I can predict conditional branches and identify logical bugs.
- [ ] I can choose an appropriate loop and reason about termination.
- [ ] I can parse user input and handle expected invalid data.
- [ ] I can build and test the CLI independently.
- [ ] I completed the cumulative assessment and reviewed any weak areas.

Finishing the lesson publication is different from demonstrating personal mastery. Work at your own pace.

## Further reading

- [The Rust Book — Common programming concepts](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html)
- [The Rust Book — Guessing game (input and parsing)](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html)
- [The Rust Book — Writing automated tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Rust standard library — BufRead](https://doc.rust-lang.org/std/io/trait.BufRead.html)
- [Rust standard library — str::parse](https://doc.rust-lang.org/std/primitive.str.html#method.parse)

**Next:** [Day 08 — Stack, heap, scope and memory basics](../../02-ownership-and-borrowing/day-08-memory-basics/README.md). [Roadmap](../../ROADMAP.md).
