# Day 06 — Loops and iteration quick reference

[Lesson](./README.md) · [Exercises](./EXERCISES.md) · [Solutions](./SOLUTIONS.md)

## Loop constructs

```rust
fn main() {
    let mut n = 0;
    loop {
        n += 1;
        if n == 3 {
            break;
        }
    }

    let mut remaining = 3;
    while remaining > 0 {
        remaining -= 1;
    }

    for n in 1..=3 {
        println!("{n}");
    }
}
```

| Construct | Rule |
|---|---|
| loop | Repeat until break, return or other exit |
| while | Repeat while bool is true |
| for | Iterate items |
| break | Exit innermost loop |
| continue | Skip rest of current iteration |
| break value | Supply a loop expression result (not while or for) |
| 'label: | Name a loop |
| break 'label | Exit named loop |
| continue 'label | Advance named loop |

## Ranges

| Syntax | Values |
|---|---|
| 1..5 | 1, 2, 3, 4 |
| 1..=5 | 1, 2, 3, 4, 5 |
| (1..=5).rev() | 5, 4, 3, 2, 1 |
| (0..=6).step_by(2) | 0, 2, 4, 6 |
| 0..array.len() | Valid array indices |

## Loop result

```rust
fn main() {
    let mut count = 0;
    let value = loop {
        count += 1;
        if count == 3 {
            break count * 2;
        }
    };
    assert_eq!(value, 6);
}
```

## Iterating and borrowing

```rust
fn main() {
    let mut items = [1, 2, 3];
    for value in &items {
        println!("{value}");
    }
    for value in &mut items {
        *value *= 2;
    }
    for (index, value) in items.iter().enumerate() {
        println!("{index}: {value}");
    }
    assert_eq!(items, [2, 4, 6]);
}
```

## Accumulator

```rust
fn sum(values: &[u8]) -> u64 {
    let mut total = 0u64;
    for &value in values {
        total = total.checked_add(u64::from(value))
            .expect("sum exceeds u64");
    }
    total
}

fn main() {
    assert_eq!(sum(&[200, 200]), 400);
    assert_eq!(sum(&[]), 0);
}
```

## Diagnose mistakes

| Symptom | Check |
|---|---|
| Cannot assign twice | Declare manually updated counter mut |
| Expected bool | Use a Boolean while condition |
| Index out of bounds | Use exclusive upper bound or direct iteration |
| Infinite loop | Confirm progress occurs even on continue paths |
| Scope error | Loop binding is local to its body |
| Invalid break value | Only loop permits a value break to that loop |
| Use of moved value | Borrow owned data instead of consuming it |
| Cannot mutate through reference | Use a mutable binding and mutable borrow |
| Incorrect total | Check condition order, initialization and overflow |

[Back to course index](../README.md).
