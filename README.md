# Rust: Zero to Production

[![Rust](https://img.shields.io/badge/language-Rust-orange?logo=rust)](https://www.rust-lang.org/)
[![Learning in public](https://img.shields.io/badge/status-learning%20in%20public-blue)](./PROGRESS.md)
[![Roadmap](https://img.shields.io/badge/roadmap-90%20day%20plan-informational)](./ROADMAP.md)

A practical, day-by-day journey from **learning Rust fundamentals to building production-ready software**.

This repository is a learning journal and a free reference for developers who want to understand Rust through clear explanations, runnable examples, exercises, debugging, and real projects.

> Learn it. Build it. Explain it. Share it.

## Start learning

**New to Rust?** Begin with [Day 01 — Setup and Hello World](./01-fundamentals/day-01-setup-and-hello-world/README.md).

| Material | Link |
|---|---|
| Available lessons | [Fundamentals index](./01-fundamentals/README.md) |
| Day 01 | [Lesson](./01-fundamentals/day-01-setup-and-hello-world/README.md) · [Exercises](./01-fundamentals/day-01-setup-and-hello-world/EXERCISES.md) · [Solutions](./01-fundamentals/day-01-setup-and-hello-world/SOLUTIONS.md) · [Learning through mistakes](./01-fundamentals/day-01-setup-and-hello-world/DISCOVERIES.md) |
| Day 02 | [Lesson](./01-fundamentals/day-02-variables-and-mutability/README.md) · [Exercises](./01-fundamentals/day-02-variables-and-mutability/EXERCISES.md) · [Solutions](./01-fundamentals/day-02-variables-and-mutability/SOLUTIONS.md) |
| Day 03 | [Lesson](./01-fundamentals/day-03-data-types/README.md) · [Exercises](./01-fundamentals/day-03-data-types/EXERCISES.md) · [Solutions](./01-fundamentals/day-03-data-types/SOLUTIONS.md) · [Quick reference](./01-fundamentals/day-03-data-types/CHEATSHEET.md) |
| Day 04 | [Lesson](./01-fundamentals/day-04-functions/README.md) · [Exercises](./01-fundamentals/day-04-functions/EXERCISES.md) · [Solutions](./01-fundamentals/day-04-functions/SOLUTIONS.md) · [Quick reference](./01-fundamentals/day-04-functions/CHEATSHEET.md) |
| Day 05 | [Lesson](./01-fundamentals/day-05-control-flow/README.md) · [Exercises](./01-fundamentals/day-05-control-flow/EXERCISES.md) · [Solutions](./01-fundamentals/day-05-control-flow/SOLUTIONS.md) · [Quick reference](./01-fundamentals/day-05-control-flow/CHEATSHEET.md) |
| Day 06 | [Lesson](./01-fundamentals/day-06-loops/README.md) · [Exercises](./01-fundamentals/day-06-loops/EXERCISES.md) · [Solutions](./01-fundamentals/day-06-loops/SOLUTIONS.md) · [Quick reference](./01-fundamentals/day-06-loops/CHEATSHEET.md) |
| Day 07 | [Lesson](./01-fundamentals/day-07-revision-cli/README.md) · [Exercises](./01-fundamentals/day-07-revision-cli/EXERCISES.md) · [Assessment](./01-fundamentals/day-07-revision-cli/ASSESSMENT.md) · [Solutions](./01-fundamentals/day-07-revision-cli/SOLUTIONS.md) · [Quick reference](./01-fundamentals/day-07-revision-cli/CHEATSHEET.md) |
| Day 08 | [Lesson](./02-ownership-and-borrowing/day-08-memory-basics/README.md) · [Exercises](./02-ownership-and-borrowing/day-08-memory-basics/EXERCISES.md) · [Solutions](./02-ownership-and-borrowing/day-08-memory-basics/SOLUTIONS.md) · [Quick reference](./02-ownership-and-borrowing/day-08-memory-basics/CHEATSHEET.md) |
| Full learning plan | [90-day roadmap](./ROADMAP.md) |
| Author's personal learning log | [Progress tracker](./PROGRESS.md) |

This course is being written in public; Days 1–8 are available; subsequent lessons are planned. The 90-day schedule is flexible, not a promise that everyone will be production-ready in 90 days.

## Table of contents

- [Start learning](#start-learning)

- [About](#about)
- [Why learn Rust?](#why-learn-rust)
- [Why Rust matters in the real world](#why-rust-matters-in-the-real-world)
- [What makes Rust different?](#what-makes-rust-different)
- [Rust vs JavaScript and Node.js](#rust-vs-javascript-and-nodejs)
- [Who is this for?](#who-is-this-for)
- [How we learn](#how-we-learn)
- [Curriculum](#curriculum)
- [Repository structure](#repository-structure)
- [Getting started](#getting-started)
- [Resources](#resources)
- [Progress](#progress)
- [Contributing](#contributing)

## About

I'm learning Rust in public and documenting the journey one lesson at a time.

The goal is not to collect code snippets without context. Every lesson should help readers understand what a concept means, why it exists, how it works, when it is useful, and how to apply it.

The material will evolve as the learning journey progresses. Explanations and examples may be improved as understanding deepens. Corrections and constructive contributions are welcome.

## Why learn Rust?

Modern software often needs to be fast, reliable, secure, and efficient with computing resources. Rust is designed to help developers achieve these goals while retaining the control associated with systems programming.

Rust offers:

- **Performance:** compiled native programs and fine-grained control over resources.
- **Memory safety:** ownership and borrowing help prevent many memory errors at compile time.
- **Thread safety:** the type system helps prevent data races in safe Rust.
- **Reliability:** explicit types and error handling make assumptions visible.
- **Developer tooling:** Cargo, rustfmt, Clippy, documentation tools, and useful compiler diagnostics.

Rust does not make every bug impossible. Unsafe code still requires care, and testing, reviews, secure design, and operational practices remain essential.

## Why Rust matters in the real world

Rust is used in areas where performance, reliability, resource efficiency, or low-level control matter.

| Area | Examples of what Rust can build |
|---|---|
| Cloud infrastructure | Infrastructure components, networking software, efficient services |
| Backend engineering | APIs, network services, background workers |
| Operating systems | System components, kernel development, low-level utilities |
| Developer tools | CLIs, build tools, package managers, automation |
| WebAssembly | Modules that run in browser and other WebAssembly environments |
| Embedded systems | Firmware and software for resource-constrained devices |
| Security-sensitive software | Components where reducing memory-safety risks matters |
| Data and media processing | Fast parsers, transformations, and processing pipelines |

Examples of organisations and projects connected with Rust include AWS, Microsoft, Google, Cloudflare, Fastly, and Firefox. This demonstrates real adoption; it does not mean every product at these organisations is written in Rust.

Further reading:
- [Official Rust website](https://www.rust-lang.org/)
- [The Rust Programming Language — The Book](https://doc.rust-lang.org/book/)
- [AWS: Innovating with Rust](https://aws.amazon.com/blogs/opensource/innovating-with-rust/)
- [Microsoft: Why Rust for safe systems programming](https://www.microsoft.com/en-us/msrc/blog/2019/07/why-rust-for-safe-systems-programming/)

## What makes Rust different?

One of Rust's central ideas is **ownership**.

Some languages use garbage collection; others require programmers to manage memory manually. Rust uses ownership, borrowing, and lifetimes to check how memory is used at compile time.

These rules help prevent problems such as use-after-free, invalid references, conflicting mutable access, and many data races in safe concurrent code.

Ownership is a central part of this roadmap. We will study it carefully, with practical examples, rather than treating it as a small syntax topic.

## Rust vs JavaScript and Node.js

Knowing JavaScript and Node.js gives us useful reference points when learning Rust.

| Topic | JavaScript / Node.js | Rust |
|---|---|---|
| Typing | Dynamic by default | Static, with type inference |
| Memory management | Garbage-collected runtime | Ownership and borrowing |
| Execution | Runtime such as V8 | Compiled native executable |
| Concurrency | Event loop, workers, async I/O | Threads, async I/O, channels, synchronization |
| Package tooling | npm, pnpm, yarn | Cargo |
| Common uses | Web apps, APIs, automation | Systems, services, CLIs, embedded, performance-sensitive software |

This is a high-level comparison, not a claim that one language is universally better. Both solve different problems well and can be used together.

## Who is this for?

- Beginners who want a structured introduction to Rust.
- JavaScript, Node.js, Python, Java, Go, C, or C++ developers exploring Rust.
- Backend developers interested in systems programming and performance.
- Students who learn best through practical examples.
- Developers who want a revision reference they can revisit.

You do not need previous Rust experience. Basic programming knowledge is helpful, but early lessons explain concepts from the ground up.

## How we learn

Each learning day follows a consistent process:

1. **Understand** the concept and why it exists.
2. **Explore** small, focused examples.
3. **Code** and run the examples locally.
4. **Practise** with exercises before looking at solutions.
5. **Debug** compiler errors and understand the fixes.
6. **Document** explanations, examples, and mistakes.
7. **Review** previous concepts and connect them to real applications.
8. **Publish** the completed work to GitHub.

A lesson is complete when the code runs, exercises have been attempted, and the explanation is clear enough to teach someone else.

## Curriculum

The schedule is a guide, not a deadline. Difficult concepts may take more time.

| Stage | Topics |
|---|---|
| 01. Fundamentals | Installation, Cargo, variables, types, functions, conditions, loops |
| [02. Ownership and borrowing](./02-ownership-and-borrowing/README.md) | Ownership, moves, references, borrowing, slices, lifetimes |
| 03. Intermediate Rust | Structs, enums, pattern matching, collections, modules, error handling |
| 04. Advanced Rust | Generics, traits, smart pointers, concurrency, async |
| 05. Backend development | Axum, REST APIs, databases, authentication, Redis, WebSockets |
| 06. Systems programming | CLI tools, files, processes, networking, operating-system concepts |
| 07. Production engineering | Testing, benchmarking, observability, security, Docker, CI/CD, deployment |

See [ROADMAP.md](./ROADMAP.md) for the detailed plan.

## Repository structure

```text
rust-zero-to-production/
├── README.md
├── ROADMAP.md
├── PROGRESS.md
├── CONTRIBUTING.md
├── .gitignore
├── 01-fundamentals/
│   ├── day-01-setup-and-hello-world/
│   ├── day-02-variables-and-mutability/
│   ├── day-03-data-types/
│   ├── day-04-functions/
│   ├── day-05-control-flow/
│   ├── day-06-loops/
│   ├── day-07-revision-cli/
│   └── ...
├── 02-ownership-and-borrowing/
│   └── day-08-memory-basics/
├── 03-intermediate-rust/
├── 04-advanced-rust/
├── 05-backend-development/
├── 06-systems-programming/
├── 07-production-engineering/
├── projects/
└── resources/
```

Folders and lesson files will be added as their content is created. We will not create dozens of empty folders in advance.

## Getting started

### 1. Install Rust

Follow the official instructions at [rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). On Windows, start with rustup and follow the installer prompts. Install any required Windows build tools if prompted.

### 2. Verify the installation

Open a new terminal:

```powershell
rustc --version
cargo --version
```

### 3. Configure VS Code

Install the [rust-analyzer extension](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer).

### 4. Clone this repository

```bash
git clone https://github.com/premchand-das/rust-zero-to-production.git
cd rust-zero-to-production
```

### 5. Run the first course example

From the cloned repository root:

```bash
cd 01-fundamentals/day-01-setup-and-hello-world
cargo run
cargo test
```

Expected program output: `Hello, world!`. The test checks the executable's output. The [Day 1 lesson](./01-fundamentals/day-01-setup-and-hello-world/README.md) also shows how to create your own practice project.

Use stable Rust 1.85 or later for edition 2024. If needed, update the toolchain with `rustup update stable`. The course uses separate Cargo packages for lessons; run commands inside the appropriate lesson folder.

For practice without installation, try the [Rust Playground](https://play.rust-lang.org/).

## Resources

| Resource | Purpose |
|---|---|
| [The Rust Book](https://doc.rust-lang.org/book/) | Main language guide |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) | Learn through examples |
| [Rustlings](https://rustlings.rust-lang.org/) | Small practice exercises |
| [Cargo Book](https://doc.rust-lang.org/cargo/) | Project and package management |
| [Rust Standard Library](https://doc.rust-lang.org/std/) | Standard library documentation |
| [Rust Playground](https://play.rust-lang.org/) | Experiment in a browser |
| [Clippy](https://doc.rust-lang.org/clippy/) | Linting and code-quality suggestions |

## Progress

- [Learning progress](./PROGRESS.md)
- [Full roadmap](./ROADMAP.md)

**Current status:** Days 1–8 available; author learning progress is tracked separately.

## Contributing

Found an error or have an improvement? Contributions are welcome. Read [CONTRIBUTING.md](./CONTRIBUTING.md) before opening an issue or pull request.

You can also fork this repository, complete the exercises, and compare your approach with the examples.

---

## A note about this journey

This is a learning-in-public project. The aim is to become better at Rust by practising consistently, understanding the underlying concepts, building real software, and documenting the process honestly.

If this repository helps you, consider giving it a star ⭐ and sharing it with another developer.

**Start:** [Day 01](./01-fundamentals/day-01-setup-and-hello-world/README.md) · **Track progress:** [PROGRESS.md](./PROGRESS.md) · **Explore:** [ROADMAP.md](./ROADMAP.md)
