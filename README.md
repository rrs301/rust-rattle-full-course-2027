# Rust & Rattle Full Course 2027

Source code for the **TubeGuruji** course: learn Rust from scratch and build 5 projects.

Every chapter has its own folder with a complete, working program. The code is the same as in the video, with comments added to explain it.

## The 5 projects

1. [Password generator](04-project-1-password-generator): choose a length and get a random password
2. [File organizer](09-project-2-file-organizer): sorts a messy folder
3. [Live system monitor](11-project-3-system-monitor): CPU, memory and uptime, updated every second
4. [AI terminal assistant](15-project-4-ai-assistant): chat with an AI, with every conversation saved in a database
5. [Safe digital wallet](17-project-5-digital-wallet): never pays out more than it holds, and tested with thousands of combinations

## Start here

1. Install Rust from [rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). You need version 1.85 or newer. Check it with `cargo --version`.
2. Get the code:

   ```bash
   git clone https://github.com/rrs301/rust-rattle-full-course-2027.git
   ```

   Or click **Code**, then **Download ZIP** on this page.
3. Go into a chapter and run it:

   ```bash
   cd rust-rattle-full-course-2027/01-cargo-setup
   cargo run
   ```

The first run of a chapter can take a few minutes, because Cargo downloads and builds what it needs. After that it is fast.

## All chapters

| # | Chapter | Run it with | Needs |
|---|---|---|---|
| 1 | [Cargo Setup & First Program](01-cargo-setup) | `cargo run` |  |
| 2 | [Variables, Mutability & Data Types](02-variables-and-types) | `cargo run` |  |
| 3 | [If, Loops & User Input](03-loops-and-input) | `cargo run` |  |
| 4 | [Project 1: Password Generator](04-project-1-password-generator) | `cargo run` |  |
| 5 | [Ownership & Move Semantics](05-ownership) | `cargo run` |  |
| 6 | [Borrowing & References](06-borrowing) | `cargo run` |  |
| 7 | [Structs & Methods](07-structs-and-methods) | `cargo run` |  |
| 8 | [Error Handling: Option & Result](08-option-and-result) | `cargo run` |  |
| 9 | [Project 2: File Organizer](09-project-2-file-organizer) | `cargo run` |  |
| 10 | [Vectors, Enums & Pattern Matching](10-vectors-enums-match) | `cargo run` |  |
| 11 | [Project 3: Live System Monitor](11-project-3-system-monitor) | `cargo run` |  |
| 12 | [PostgreSQL Database with SQLx](12-postgres-database) | `cargo run` | `.env` |
| 13 | [Async Rust with Tokio & Reqwest](13-async-web-requests) | `cargo run` |  |
| 14 | [Connect Rust to an AI Model with Serde](14-ai-with-serde) | `cargo run` | `.env` |
| 15 | [Project 4: AI Terminal Assistant](15-project-4-ai-assistant) | `cargo run` | `.env` |
| 16 | [What is Rattle? Formal Verification Explained](16-formal-verification-intro) | `cargo test --lib` |  |
| 17 | [Project 5: Safe Digital Wallet](17-project-5-digital-wallet) | `cargo test --lib` and `cargo run --example wallet` |  |
| 18 | [Rattle Deep Dive 1: Reading Real Rattle Code](18-rattle-contracts) | `cargo test --lib` |  |
| 19 | [Rattle Deep Dive 2: Invariants, Loops & Proofs](19-rattle-invariants-and-loops) | `cargo test --lib` |  |
| 20 | [Rattle Deep Dive 3: When a Proof Is Not Enough](20-rattle-weak-rules) | `cargo test --lib` |  |

Each chapter also has a small **practice task** at the top of its `src/main.rs` or `src/lib.rs`.

## Chapters that need keys

Chapters 12, 14 and 15 use a database or an AI model. In the video we use [CloudHike](https://cloudhike.dev). Any PostgreSQL database, and any AI service that follows the OpenAI chat format, works too.

1. In the chapter's folder, copy `.env.example` to a new file named `.env`.
2. Put your own values in `.env`.
3. Run `cargo run`.

AI requests can cost money, depending on your service. **Never upload your `.env` file.** This project's `.gitignore` already keeps it out of Git.

## About Rattle

Rattle is a research preview of a new programming language from Anthropic. It is not ready for real products. Chapters 16 to 20 use its ideas (contracts, invariants and proofs) in **normal Rust**, so you do not need to install Rattle. Tests check many inputs, but they are not the same as a proof. The videos explain the difference.

This is an independent course and is not made by Anthropic.

## Small differences from the video

- In the video, all chapters are built in one project called `rust-bootcamp`. Here each chapter has its own folder, so you can open and run any of them.
- Each `Cargo.toml` lists only what that chapter uses, so it builds faster.

## If something goes wrong

- **`cargo: command not found`**: close the terminal and open it again after you install Rust.
- **`DATABASE_URL must be set`** or **`AI_API_KEY must be set`**: the `.env` file is missing, or it is in the wrong folder. It must be next to that chapter's `Cargo.toml`.
- **The file organizer moves nothing**: the files are already sorted. Put new files in `test_files` and run it again.
