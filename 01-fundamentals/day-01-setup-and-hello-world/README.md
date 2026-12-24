# Day 01 — Rust Setup and Hello World

> Stage 1: Rust Fundamentals

## Learning objectives

By the end of this lesson, you should be able to:

- Explain what Rust is and what the compiler does.
- Distinguish `rustc`, `Cargo`, and `rustup`.
- Understand the basic structure of a Cargo project.
- Build and run a small Rust program.
- Explain the difference between compiling and running a program.

## 1. What is Rust?

Rust is a statically typed, compiled programming language designed for performance, reliability, and memory safety.

It is used for systems software, command-line tools, backend services, networking, embedded software, and other applications where control over performance and resources is important.

A key feature of Rust is its ownership system. The compiler checks how values are used and how references access data. We will study ownership in depth in Stage 2.

## 2. Your Rust toolchain

You have verified these tools on your Windows machine:

| Tool | Your version | What it does |
|---|---|---|
| `rustc` | 1.100.1 | Compiles Rust source code |
| `cargo` | 1.100.1 | Creates projects, manages dependencies, builds, tests, and runs code |
| `rustup` | 1.29.4 | Installs and manages Rust toolchains and components |

### How they work together

- **rustup** manages which Rust toolchain is installed and active.
- **Cargo** manages your project and invokes the compiler when needed.
- **rustc** compiles Rust source code.

A useful mental model:

```text
You write Rust code
       |
       v
     Cargo
       |
       v
     rustc
       |
       v
Compiled program
       |
       v
     Run it
```

Cargo does more than compile: it also manages dependencies, runs tests, and provides standard project commands.

## 3. Create the first project

Open the VS Code terminal in the folder where you keep your projects. Do not create project files inside `C:\Windows\System32`.

Run:

```powershell
cargo new hello_rust
cd hello_rust
```

Cargo creates this structure:

```text
hello_rust/
├── Cargo.toml
└── src/
    └── main.rs
```

### What are these files?

- `Cargo.toml`: project manifest. It contains package information and, later, dependency declarations.
- `src/main.rs`: the default entry point for a binary Rust application.

## 4. Your first Rust program

Open `src/main.rs`. Cargo creates a starter program:

```rust
fn main() {
    println!("Hello, world!");
}
```

Understand each part:

- `fn` declares a function.
- `main` is the conventional entry point of a binary program.
- `()` means this function takes no parameters.
- `{` and `}` mark the function body.
- `println!` prints text followed by a newline.
- The `!` indicates that `println!` is a macro, not an ordinary function.
- The semicolon ends this statement.

### Why is println! a macro?

Rust macros can generate code and support patterns that ordinary functions cannot express in the same way. For now, remember that `println!` is the standard beginner-friendly way to print formatted output. We will explore macros later.

## 5. Build and run

From the project directory, run:

```powershell
cargo run
```

Expected output includes:

```text
Hello, world!
```

Now try the commands separately:

```powershell
cargo check
cargo build
cargo run
cargo build --release
```

| Command | Purpose |
|---|---|
| `cargo check` | Checks your code for compilation errors without producing the final executable |
| `cargo build` | Compiles the project using the development profile |
| `cargo run` | Builds if needed and runs the program |
| `cargo build --release` | Builds an optimised release version |

Cargo stores build output in the `target/` directory. That directory is ignored by this repository's `.gitignore`.

## 6. Rust compared with Node.js

You already know the Node.js workflow, so compare the basic experience:

| Task | Node.js | Rust |
|---|---|---|
| Run a source file | `node app.js` | Usually build with Cargo, then run |
| Create a project | `npm init` | `cargo new` |
| Add dependencies | `npm install` | Add a crate in `Cargo.toml`, then use Cargo |
| Check/build | Runtime execution or tooling | `cargo check` / `cargo build` |
| Package metadata | `package.json` | `Cargo.toml` |

This is only a workflow comparison. Rust and Node.js have different execution models and runtime characteristics; we will unpack those differences as we progress.

## 7. Exercises

Try these before looking at the suggested solutions.

### Exercise 1 — Change the message

Change the program to print:

```text
I am learning Rust.
Today is Day 01.
```

Hint: use two `println!` statements.

### Exercise 2 — Print a mini introduction

Print three lines containing:

- Your name or a nickname.
- Why you are learning Rust.
- One kind of software you want to build with Rust.

### Exercise 3 — Explore Cargo

Run each command and write one sentence explaining what happened:

- `cargo check`
- `cargo build`
- `cargo run`
- `cargo build --release`

### Exercise 4 — Understand the project

Open `Cargo.toml` and `src/main.rs`. Explain in your own words what each file is responsible for.

## 8. Common beginner mistakes

**Running Cargo from the wrong directory**

Cargo expects to find a `Cargo.toml` in the current directory or a parent directory. Use `cd hello_rust` before running project commands.

**Confusing rustup and rustc**

They are not the same tool. rustup manages toolchains; rustc compiles Rust code.

**Forgetting the exclamation mark**

The printing macro is `println!`, including the exclamation mark.

**Editing the wrong file**

For the default binary project, edit `src/main.rs`.

## 9. Revision notes

- Rust is compiled and statically typed.
- rustup manages toolchains.
- Cargo manages projects, dependencies, builds, and tests.
- rustc compiles Rust code.
- `Cargo.toml` describes the package.
- `src/main.rs` contains the default binary entry point.
- `println!` is a macro.
- `cargo check` checks code; `cargo build` compiles; `cargo run` builds and executes.

## 10. Completion checklist

- [ ] I understand the roles of rustup, Cargo, and rustc.
- [ ] I created a Cargo project locally.
- [ ] I ran the Hello World program.
- [ ] I tried all four Cargo commands.
- [ ] I completed the exercises.
- [ ] I can explain the project structure without copying this page.

## Further reading

- [The Rust Book — Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html)
- [Cargo Book — Getting Started](https://doc.rust-lang.org/cargo/getting-started/first-steps.html)
- [Rust installation](https://www.rust-lang.org/tools/install)

---

**Next lesson:** [Day 02 — Variables and Mutability](../day-02-variables-and-mutability/README.md)
