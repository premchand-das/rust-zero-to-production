# Rust Learning Roadmap

A structured path from Rust fundamentals to production engineering.

The day ranges are estimates, not deadlines. Entries without a lesson link are planned, not yet published. Understanding matters more than finishing on a particular date.

## Stage 0 — Repository and environment

- [x] Create the public GitHub repository.
- [x] Add project introduction and learning documentation.
- [x] Verify Rust and Cargo installation.
- [x] Configure VS Code with rust-analyzer.
- [x] Create and run the first Cargo project.
- [x] Learn the Git workflow used in this repository.

## Stage 1 — Rust fundamentals (Days 1–7)

- [Day 01: Rust introduction, installation, rustc, Cargo, Hello World](./01-fundamentals/day-01-setup-and-hello-world/README.md) — lesson available
- [Day 02: Variables, mutability, constants, shadowing](./01-fundamentals/day-02-variables-and-mutability/README.md) — lesson available
- [Day 03: Scalar and compound data types, representation, overflow and conversions](./01-fundamentals/day-03-data-types/README.md) — lesson available
- [Day 04: Functions, parameters, return values, expressions](./01-fundamentals/day-04-functions/README.md) — lesson available
- [Day 05: Conditions and control flow](./01-fundamentals/day-05-control-flow/README.md) — lesson available
- [Day 06: Loops and iteration](./01-fundamentals/day-06-loops/README.md) — lesson available
- [Day 07: Revision and CLI project](./01-fundamentals/day-07-revision-cli/README.md) — lesson available; Stage 1 learning materials complete

## Stage 2 — Ownership and borrowing (Days 8–15)

- [Day 08 — Stack, heap, scope and memory basics](./02-ownership-and-borrowing/day-08-memory-basics/README.md) — lesson available
- Day 09: Ownership rules
- Day 10: Move semantics and cloning
- Day 11: Borrowing and references
- Day 12: Mutable and immutable references
- Day 13: Slices and string slices
- Day 14: Introduction to lifetimes
- Day 15: Ownership and borrowing exercises

## Stage 3 — Intermediate Rust (Days 16–25)

- Day 16: String and String methods
- Day 17: Tuples, arrays, and vectors
- Day 18: Hash maps and collections
- Day 19: Structs and methods
- Day 20: Enums and pattern matching
- Day 21: Option and absent values
- Day 22: Result and error handling
- Day 23: Modules, visibility, and project organisation
- Day 24: Packages, crates, and dependencies
- Day 25: Intermediate revision project

## Stage 4 — Advanced Rust (Days 26–40)

- Day 26: Generics
- Day 27: Traits and trait bounds
- Day 28: Lifetimes in depth
- Day 29: Iterators and closures
- Day 30: Smart pointers
- Day 31: Box, Rc, Arc, and interior mutability
- Day 32: Threads and concurrency fundamentals
- Day 33: Shared state, Mutex, and synchronization
- Day 34: Channels and message passing
- Day 35: Send and Sync
- Day 36: Async programming fundamentals
- Day 37: Futures and async/await
- Day 38: Tokio runtime and tasks
- Day 39: Error handling in larger applications
- Day 40: Advanced Rust project

## Stage 5 — Backend development (Days 41–55)

- Day 41: Backend architecture and Rust ecosystem
- Day 42: HTTP fundamentals and Axum introduction
- Day 43: Routing, handlers, and extractors
- Day 44: Request validation and response design
- Day 45: Application state and configuration
- Day 46: PostgreSQL integration
- Day 47: Database migrations and query design
- Day 48: Authentication and password security
- Day 49: Authorisation and middleware
- Day 50: Redis and caching
- Day 51: WebSockets and real-time communication
- Day 52: Logging, tracing, and error responses
- Day 53: Integration and API testing
- Day 54: Backend security and performance
- Day 55: Build a complete REST API

## Stage 6 — Systems programming (Days 56–70)

- Day 56: Processes, environment, and command-line arguments
- Day 57: File and directory operations
- Day 58: Reading, writing, and buffered I/O
- Day 59: Building command-line applications
- Day 60: Serialization and deserialization
- Day 61: Networking fundamentals
- Day 62: TCP and UDP programming
- Day 63: Working with sockets
- Day 64: Operating-system interfaces and system calls
- Day 65: FFI and interoperability overview
- Day 66: Unsafe Rust and its responsibilities
- Day 67: Memory layout and performance investigation
- Day 68: Profiling and benchmarking
- Day 69: Systems programming exercises
- Day 70: Build a systems-oriented project

## Stage 7 — Production engineering (Days 71–90)

- Day 71: Unit, integration, and documentation tests
- Day 72: Test organisation and fixtures
- Day 73: Benchmarking and performance analysis
- Day 74: Dependency management and auditing
- Day 75: Secure configuration and secrets
- Day 76: Structured logging and observability
- Day 77: Health checks and graceful shutdown
- Day 78: Docker fundamentals for Rust applications
- Day 79: Multi-stage Docker builds
- Day 80: CI with GitHub Actions
- Day 81: Release builds and cross-compilation
- Day 82: Deployment architecture
- Day 83: Database reliability and production migrations
- Day 84: Load testing and performance evaluation
- Day 85: Security review
- Day 86: Documentation and API contracts
- Day 87: Production project planning
- Day 88: Implement the final project
- Day 89: Test, review, and optimise
- Day 90: Document and release the final project

## Projects

1. **CLI utilities:** practise input, output, files, arguments, and errors.
2. **Data-processing tool:** practise collections, iterators, and performance.
3. **REST API:** practise Axum, PostgreSQL, authentication, and testing.
4. **Real-time service:** practise async Rust, WebSockets, and concurrency.
5. **Final production project:** combine architecture, testing, security, Docker, CI/CD, and deployment.

Project scope will be defined before implementation.

## Completion principles

A topic is not complete just because its code compiles.

Before marking a day complete:

- [ ] Read and understand the explanation.
- [ ] Run the examples locally.
- [ ] Attempt the exercises independently.
- [ ] Understand and resolve compiler errors.
- [ ] Add useful notes and examples.
- [ ] Review the work.
- [ ] Commit and push the completed lesson.

See [PROGRESS.md](./PROGRESS.md) for current status.
