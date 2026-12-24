# Day 01 — Rust Setup and Hello World

[Course home](../../README.md) | [Roadmap](../../ROADMAP.md)

**Level:** Complete beginner · **Suggested time:** 60–90 minutes (take longer if needed)

## What you will learn

- What Rust is and why developers use it.
- What a compiler, executable, toolchain and package manager are.
- How to install Rust and run your first program.
- How to read the code, use Cargo and fix simple errors.

No previous programming experience is required for this lesson. You need a computer, a terminal (an application for typing commands), and an editor. You can try the first code in the [Rust Playground](https://play.rust-lang.org/) without installing anything.

## 1. What is Rust?

Rust is a programming language: a way to tell a computer what to do. It is commonly used to build command-line tools, web services, embedded software and systems software.

Rust is **statically typed**: the compiler checks the types of values before running the program. It can often infer types, so you do not always need to write them explicitly.

Rust is normally **compiled ahead of time**: the source code you write is translated into executable machine code for a target platform. For example, on Windows a program commonly becomes an `.exe` file. Rust can also compile to other targets such as WebAssembly.

Rust is designed for memory safety and performance. Its ownership rules help prevent invalid memory access in safe Rust without requiring a tracing garbage collector. This does not mean Rust prevents all bugs, security problems or memory leaks. We will learn ownership in Stage 2.

### A simple mental model

Think of source code as instructions written for humans, and the executable as instructions the computer can run. A compiler translates and checks those instructions. A linker combines compiled code and libraries into a final program.

```text
Rust source (.rs)
       |
       v
Compiler (rustc) and linker
       |
       v
Executable for your platform
       |
       v
Run the executable -> output
```

Cargo coordinates this process when you work on a project.

## 2. Install and verify Rust

Use the [official installation guide](https://www.rust-lang.org/tools/install).

- **Windows:** download and run rustup-init from the official site. For the usual MSVC toolchain, follow prompts for Microsoft C++ Build Tools and a Windows SDK if needed. Reopen PowerShell after installing.
- **macOS:** install command-line developer tools if needed (`xcode-select --install`), then follow the official Rust instructions.
- **Linux:** install your distribution's C compiler/linker tools (for example, `sudo apt install build-essential` on Debian/Ubuntu), then follow the official Rust instructions.
- **Editor:** any text editor works. VS Code with the [rust-analyzer extension](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer) is an optional convenience.

Use a normal projects folder, not a system directory such as C:\Windows\System32. Open a new terminal and type each command separately:

```text
rustup --version
rustc --version
cargo --version
rustup show
```

Version numbers will vary. This repository uses Rust edition 2024, which requires Rust 1.85 or later. Use a current stable toolchain. If you installed through rustup and your stable toolchain is outdated, run `rustup update stable` and `rustup default stable`.

| Tool | Job | Example |
|---|---|---|
| rustup | Installs and selects Rust toolchains | rustup update stable |
| rustc | Compiles Rust source code | rustc main.rs |
| Cargo | Creates, builds, runs, tests projects and manages dependencies | cargo run |
| rustfmt | Formats Rust source | cargo fmt |
| Clippy | Suggests code improvements | cargo clippy |
| rust-analyzer | Provides editor support | Autocomplete and diagnostics |

A toolchain is a collection of tools used to build software. rustup manages it; Cargo uses the compiler. They are not interchangeable.

## 3. Run the course example

Git is needed to clone; alternatively, download the repository ZIP and extract it. If you already have the repository, skip these two commands and open a terminal at its root.

```bash
git clone https://github.com/premchand-das/rust-zero-to-production.git
cd rust-zero-to-production
```

From the repository root:

```bash
cd 01-fundamentals/day-01-setup-and-hello-world
cargo run
```

The program should print this line (Cargo may also show build information):

```text
Hello, world!
```

You can also run `cargo test` here to check that the original example prints the expected output. Use your own separate practice project for exercises so this test continues to pass.

## 4. Create your own project

In a separate practice folder outside the course repository, run:

```bash
cargo new hello_rust --edition 2024
cd hello_rust
cargo run
```

Cargo creates a package with a manifest and source folder. It may also initialize Git if appropriate.

```text
hello_rust/
  Cargo.toml
  src/
    main.rs
```

After building, Cargo normally creates Cargo.lock and target/ as well.

| File or folder | Meaning |
|---|---|
| Cargo.toml | Package settings and dependency requirements |
| Cargo.lock | Records resolved dependency versions for reproducible builds; commit it for this application |
| src/main.rs | Source file containing the binary crate's main function |
| target/ | Generated build output; do not commit it |

The course package is named `day-01-hello-rust`; your practice package is named `hello_rust`.

Example manifest for your practice package:

```toml
[package]
name = "hello_rust"
version = "0.1.0"
edition = "2024"

[dependencies]
```

The version is the version of your package, not the Rust compiler. The edition selects language compatibility rules, not the compiler release. Dependencies are external packages your project uses; this program needs none.

## 5. Understand every line

Open src/main.rs:

```rust
fn main() {
    println!("Hello, world!");
}
```

| Part | Meaning |
|---|---|
| fn | Declares a function (a named block of code) |
| main | Function where execution of a normal Rust binary begins |
| () | Empty parameter list |
| { and } | Begin and end the function body |
| println! | A macro that prints formatted text followed by a newline |
| "Hello, world!" | A string literal: text written directly in the source |
| ; | Ends this statement |

A macro is a feature that expands into code during compilation. The exclamation mark distinguishes a macro invocation from a normal function call. You do not need to understand macro implementation today.

### Experiment: print multiple lines

```rust
fn main() {
    println!("I am learning Rust.");
    println!("Today is Day 01.");
}
```

Expected output:

```text
I am learning Rust.
Today is Day 01.
```

Statements here execute from top to bottom. You can also use comments, which explain code to humans and are ignored by the compiler:

```rust
fn main() {
    // This comment is not printed.
    println!("Hello, world!");
}
```

## 6. Compile vs run

Try these from inside your practice project:

| Command | What it does |
|---|---|
| cargo check | Checks compilation without generating the final executable |
| cargo build | Compiles the development build |
| cargo run | Builds if necessary and runs the program |
| cargo build --release | Builds with the release profile, optimized by default |
| cargo fmt | Formats the source (requires rustfmt) |
| cargo clippy | Checks common code-quality issues (requires Clippy) |
| cargo test | Runs available tests |

After cargo build, execute the already-built practice program directly:

**Windows PowerShell**

```powershell
.\target\debug\hello_rust.exe
```

**Linux/macOS**

```bash
./target/debug/hello_rust
```

Release executables are in target/release by default. These paths assume no custom target directory or cross-compilation settings. A release build is not automatically production-ready.

### Optional: use rustc without Cargo

In a separate empty scratch folder, create a file named main.rs containing the original Hello World program. Then run:

```bash
rustc main.rs
```

On Windows run `.\main.exe`; on Linux/macOS run `./main`. This demonstrates that compiling and executing are separate actions. Cargo is the usual workflow for real projects.

## 7. Learn from errors

Use your practice project, not the course's original example. Intentionally remove the semicolon **between two print statements**:

```rust
fn main() {
    println!("First")
    println!("Second");
}
```

Run `cargo check`. Read the filename, line number and suggestion. Add the missing semicolon and check again. Exact diagnostic wording varies with the compiler.

| Problem | What to try |
|---|---|
| cargo or rustc not recognized | Reopen terminal; verify installation and PATH |
| Could not find Cargo.toml | Change into the project directory |
| linker not found / link.exe missing | Install platform build tools described above |
| println used without ! | Write println! rather than println |
| Unclosed delimiter | Check matching quotes, parentheses and braces |
| Edition 2024 unsupported | Update to stable Rust 1.85 or newer |
| cargo fmt or clippy missing | rustup component add rustfmt clippy |

Compiler errors are learning feedback. Fix the first relevant error, rerun, then continue.

Want to explore more? Read [Learning through mistakes](./DISCOVERIES.md) for real first-day discoveries about duplicate main functions, semicolons, macros and joining strings.

## 8. Practice, mini-project and quiz

Work through [EXERCISES.md](./EXERCISES.md) without copying the solutions. It contains progressive tasks, a developer profile mini-project and a knowledge check. Compare against [SOLUTIONS.md](./SOLUTIONS.md) only after attempting them.

Optional background for JavaScript developers: Cargo plays some of the roles of npm and build tooling; Cargo.toml is broadly comparable to package.json. Node.js executes JavaScript through a runtime that can use JIT compilation. A normal Rust native binary is compiled ahead of time. Neither approach is universally better.

## 9. Completion checklist

- [ ] I installed and verified Rust, or understand what remains to install.
- [ ] I ran the provided example and created my own Cargo project.
- [ ] I can explain every part of fn main and println!.
- [ ] I can explain rustup vs rustc vs Cargo.
- [ ] I ran check, build, run and release build.
- [ ] I fixed an intentional compiler error.
- [ ] I attempted the exercises, mini-project and quiz independently.

Do not mark the course author's personal progress tracker unless you are the author and have completed the work. Other learners can track their progress in a local copy or fork.

## Further reading

- [The Rust Book — Installation](https://doc.rust-lang.org/book/ch01-01-installation.html)
- [The Rust Book — Hello, World!](https://doc.rust-lang.org/book/ch01-02-hello-world.html)
- [The Rust Book — Hello, Cargo!](https://doc.rust-lang.org/book/ch01-03-hello-cargo.html)
- [The Cargo Book — Cargo.toml vs Cargo.lock](https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html)

**Next:** [Day 02 — Variables, mutability, constants and shadowing](../day-02-variables-and-mutability/README.md). [Course index](../../README.md).
