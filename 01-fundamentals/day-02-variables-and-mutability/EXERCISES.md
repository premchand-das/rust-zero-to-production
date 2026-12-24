# Day 02 — Practice and knowledge check

[Lesson](./README.md) | [Solutions (attempt first)](./SOLUTIONS.md)

Use your separate variables practice project. Replace src/main.rs for each task. Predict the result before running cargo check or cargo run.

## 1. Store information

Create bindings for your nickname, completed lessons, hours spent studying and whether you are learning Rust. Print all four. Annotate at least one type explicitly.

## 2. Fix an immutable binding

```rust,compile_fail
fn main() {
    let score = 10;
    println!("{score}");
    score = 15;
    println!("{score}");
}
```

Fix it without using shadowing. What did the compiler tell you?

## 3. Fixed types

```rust,compile_fail
fn main() {
    let mut count: u32 = 3;
    println!("{count}");
    count = "four";
    println!("{count}");
}
```

Fix it to print the number 4. Explain why mut does not allow a different type.

## 4. Shadow instead of reassigning

Start with the text "   Rust   ". Shadow the binding using trim and then uppercase it. Predict the three types and output; print the final text.

## 5. Predict block scope

```rust
fn main() {
    let progress = 10;
    {
        let progress = progress + 20;
        println!("{progress}");
    }
    println!("{progress}");
}
```

Write the expected two lines before running.

## 6. Constants

Define a module-level constant named DAILY_GOAL, type u32, value 3. Define a second one, WEEKLY_GOAL, using 7 times DAILY_GOAL. Print both.

Try removing the type annotation or adding mut to a constant in your practice project. Read the syntax errors and restore the working version.

## 7. Mini-project: Study progress tracker

Build a simple progress report from fixed example values. No interactive input or functions beyond main required.

Requirements:
- Declare const LESSON_TARGET: u32 = 10 at module level.
- Store a nickname in an immutable binding.
- Set a mutable completed lesson count to 2 and increment it twice by 1.
- Compute remaining lessons as the target minus completed lessons (keep the count within the target in this fixed example).
- Compute a whole-number progress percentage; use completed * 100 / target for these small positive example values.
- Shadow the nickname after trimming spaces.
- Print a report.

Example expected output:

```text
Study Progress
Learner: Alex
Completed: 4/10
Remaining: 6
Progress: 40%
```

Run cargo fmt, cargo check and cargo run. Compare with the included course program only after your attempt. The program does not persist progress or accept inputs; we'll add those features after learning more Rust.

## 8. Knowledge check

1. What does let do?
2. Does type inference mean dynamic typing?
3. What keyword permits reassigning a binding?
4. Can mut change an integer binding's type into a string slice?
5. Why can let x = "hello" follow let x = 5?
6. What happens when an inner shadowing scope ends?
7. Which two requirements distinguish const from an ordinary immutable let binding?
8. Why prefer immutable bindings by default?
9. What does += mean?
10. Can a local immutable binding hold a runtime-computed value?

[Check your solutions](./SOLUTIONS.md) after attempting the tasks.
