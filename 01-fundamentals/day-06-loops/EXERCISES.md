# Day 06 — Exercises

[Lesson](./README.md) · [Quick reference](./CHEATSHEET.md) · [Solutions](./SOLUTIONS.md)

Try each program independently. Predict, run, change input, and explain the result. Compile-fail examples are intentionally broken and should be repaired in your practice project; should-panic examples deliberately panic. Restore working code before the next experiment.

## A. Write programs

1. Print 1 to 5 using each of loop, while and for. Explain where termination occurs.
2. Count down from an unsigned integer to 1 using while. Test start values 0, 1, 5. Never subtract from zero.
3. Write sum_to(n: u32) -> u64 using for and an inclusive range. Test 0, 1, 5. Explain why u64 can represent the sum of 1 through u32::MAX.
4. Return a loop result: increment a counter starting at zero until it reaches 5, then return twice the counter with break.
5. Print or collect the even numbers in 1 through 10 using continue. Then write a second version that stops when the first number >= 6 is reached.
6. Print all coordinates from rows 1–3 and columns 1–2 using nested loops. Add a label and stop both loops as soon as (2, 2) is reached.
7. Write sum_prices(values: &[u32]) -> u64. Iterate over shared values, convert before addition, and use checked_add with a clear expect message for an unrepresentable sum. Try empty, one-item and multi-item arrays.
8. Count positive, negative and zero numbers in an i32 slice using match and guards. Return a tuple (usize, usize, usize).
9. Write a function that searches a borrowed i32 slice and returns the first index as Option<usize>. Use iter().enumerate() and return Some(index) when found, None otherwise. Option is an optional preview. Test repeated values and missing values.
10. Given a mutable array [1, 2, 3], double every element using &mut or iter_mut. Verify the original array is updated.
11. Iterate over an array of owned Strings without consuming it. Print the array afterward. Explain how the outcome differs from iterating by value.
12. Optional: compute the sum of squares of even numbers using for with an if condition, then filter, map and sum for small input [1, 2, 3, 4, 5].

## B. Predict compiler errors

### B1 — Immutable counter

```rust,compile_fail
fn main() {
    let n = 0;
    while n < 3 {
        n += 1;
    }
}
```

### B2 — Non-Boolean condition

```rust,compile_fail
fn main() {
    while 1 {
        break;
    }
}
```

### B3 — Inaccessible loop binding

```rust,compile_fail
fn main() {
    for i in 0..3 {
        println!("{i}");
    }
    println!("{i}");
}
```

### B4 — break with a value in for

```rust,compile_fail
fn main() {
    let n = for i in 0..3 {
        break i;
    };
    println!("{n}");
}
```

### B5 — Mismatched loop result types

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

### B6 — Mutating through a shared reference

```rust,compile_fail
fn main() {
    let values = [1, 2, 3];
    for value in &values {
        *value += 1;
    }
}
```

### B7 — Moved array

```rust,compile_fail
fn main() {
    let words = [String::from("Hello"), String::from("Rust")];
    for word in words {
        println!("{word}");
    }
    println!("{words:?}");
}
```

### B8 — continue outside a loop

```rust,compile_fail
fn main() {
    continue;
}
```

## C. Logic bugs, panics and tracing

13. Predict the output of for n in 1..5 and for n in 1..=5. What is the difference?
14. Predict the following. What changes if break is replaced by continue?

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

15. Why does for n in 5..1 produce no output? Correct it to print 5 down to 1.
16. The snippet below deliberately panics. Correct the range to iterate all valid indices, then rewrite with direct iteration.

```rust,should_panic
fn main() {
    let values = [10, 20, 30];
    let length = std::hint::black_box(values.len());
    for index in 0..=length {
        println!("{}", values[index]);
    }
}
```

17. This illustration does not terminate; do not execute it as-is. Explain why, then move the increment to a safe location.

```text
let mut n = 0;
while n < 5 {
    if n == 2 {
        continue;
    }
    n += 1;
}
```

18. Predict which original array changes: for mut value in values versus for value in &mut values. Explain the distinction.
19. What could go wrong if you use a u8 accumulator for [200u8, 200]? Write a corrected version.
20. Why is initializing the maximum to zero wrong for [-9, -4, -7]? Handle an empty array as well (Option preview).

## D. Mini-project

Build the Batch Order Summary independently (see [rules](./README.md#14-mini-project-batch-order-summary)). Functions should use the Day 05 discount policy and process all six orders with a loop. Rejected and invalid orders must not contribute to monetary totals.

Use these test cases:

| Input batch | Expected counts (accepted/rejected/invalid) | Gross/discount/net |
|---|---|---|
| (5000,false), (2000,false), (1000,false), (999,false), (0,false), (3000,true) | 4/1/1 | 8999/1250/7749 |
| Six (0,false) | 0/0/6 | 0/0/0 |
| Six (0,true) | 0/6/0 | 0/0/0 |
| Six (999,false) | 6/0/0 | 5994/0/5994 |
| Six (1001,false) | 6/0/0 | 6006/300/5706 |
| Six (5000,false) | 6/0/0 | 30000/6000/24000 |

Also try six maximum u32 amounts and verify that widening safely handles the batch. Check that the counts sum to six and gross = discount + net.

## E. Final assessment

Answer in your own words before checking solutions.

1. What is an iteration?
2. When should you choose loop, while or for?
3. What happens if a while condition is false at entry?
4. Why does an integer as a while condition fail?
5. Why must a manually updated counter be mutable?
6. What is the difference between 1..5 and 1..=5?
7. How would you iterate from 5 down to 1?
8. What is an off-by-one error when indexing arrays?
9. How can a loop fail to terminate despite compiling?
10. What is the difference between break and continue?
11. Why can continue cause an infinite while loop?
12. Which loop expression can return a value using break value?
13. What happens if two break values have incompatible types?
14. Which loop does an unlabeled break stop inside nested loops?
15. How can a label select the outer loop?
16. Why does a for binding disappear after the loop?
17. What does iter().enumerate() yield?
18. What is the difference between by-value and borrowed iteration?
19. Why can an array of i32 remain usable after by-value iteration while an array of String cannot?
20. How can a loop modify array elements directly?
21. What is a slice, and why is it useful in a function?
22. Why should an accumulator sometimes use a wider type?
23. How can you stop a search function as soon as a match is found?
24. Why should the batch summary exclude invalid and blocked orders before calculating totals?
25. How would you verify the batch counts and totals?

[Check solutions](./SOLUTIONS.md).
