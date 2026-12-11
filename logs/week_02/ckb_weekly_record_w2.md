## Builder Track Weekly Report — Week 2

**Name:** Socha Pradypta  
**Week Ending:** 12-12-2026

### Courses Completed

- Studied the **[CCC (Common Chain Connector) code examples](https://docs.ckbccc.com/docs/code-examples)**
- Ran the examples in the **[CCC Playground](https://docs.ckbccc.com/en/docs/guides/playground)**
- Studied Rust basics from **[The Rust Programming Language](https://doc.rust-lang.org/book/)** book:
  - Ch. 1 Getting Started: Installation, Hello World (project setup, program anatomy, compiling and running)
  - Ch. 3 Common Programming Concepts: variables and mutability, data types, functions, comments, control flow
- Started the **[CKB Rust SDK](https://docs.nervos.org/docs/sdk-and-devtool/rust)** guide (`ckb-sdk` crate): setup client and get block info

### Key Learnings

#### 1. What the Rust SDK is

`ckb-sdk` is the official Rust library for talking to CKB. I add it to `Cargo.toml` like any other crate, and it gives me four main things:

- **RPC access:** connect to a CKB node (devnet, testnet or mainnet) and call it from code, e.g. get a block or send a transaction
- **CKB data types:** Rust structs for things like blocks, transactions, cells, scripts and addresses, so I don't have to handle raw JSON myself
- **Building transactions:** helpers to put together inputs, outputs and cell deps, and to balance capacity and fees
- **Signing:** ready-made unlockers for common lock scripts (like the default secp256k1 lock), so I don't have to write the witness by hand

#### 2. Rust basics (The Rust Book, Ch. 1 & 3)

Coming from Dart/Flutter, these were the things that stood out:

**Getting started (Ch. 1)**

- **Cargo** is Rust's build tool and package manager, like `flutter` + `pub` together: `cargo new` creates a project, `cargo build` compiles it, `cargo run` builds and runs it
- `Cargo.toml` is like `pubspec.yaml`: it lists the project's dependencies (crates)
- Every program starts at `fn main()`
- Rust is compiled ahead of time into a binary (`target/debug/...`), so errors show up when I build, not when I run

**Common concepts (Ch. 3)**

- **Variables are immutable by default.** `let x = 5;` can't change; I need `let mut x = 5;` to change it. This is the opposite of Dart, where `var` can change and `final` can't
- **Shadowing:** I can declare `let x` again with the same name, even with a different type
- **Data types:** scalar types (integers like `i32`/`u64`, floats, `bool`, `char`) and compound types (tuples and arrays). Rust usually infers the type, but it's always statically typed
- **Functions:** declared with `fn`, names in `snake_case`, and parameter types are required. The last expression **without a semicolon** is the return value
- **Comments:** `//` for normal comments, `///` for doc comments
- **Control flow:** `if` is an expression, so `let n = if ok { 1 } else { 0 };` works. Loops are `loop`, `while` and `for` (`for i in 0..5`)

This made the SDK code much easier to read, e.g. what `let mut ckb_client` means and why `main.rs` starts with `fn main()`.

### Practical Progress

#### 1. Rust SDK: project setup

Followed the [Rust SDK guide](https://docs.nervos.org/docs/sdk-and-devtool/rust). Checked my Rust version first (the guide needs 1.71.1 or newer); I have **1.96.0**:

<img src="./images/week_02_rust_version.png" alt="rustc --version" width="400">

Created a new binary project with `cargo new --bin ckb-rust-example`:

<img src="./images/week_02_rust_create_project.png" alt="cargo new ckb-rust-example" width="600">

Added `ckb-sdk = "3.2.0"` to `Cargo.toml` as the guide says, then ran `cargo build`. Cargo resolved it to **ckb-sdk v3.7.0** (the latest 3.x) and downloaded 280 packages. It also showed v5.1.0 is available.

<img src="./images/week_02_rust_build.png" alt="cargo build" width="600">

#### 2. Rust SDK: setup client and get block info

Connected to testnet with `CkbRpcClient` and fetched block #0 (the genesis block). Added `serde_json` (`cargo add serde_json`) to print the block as JSON:

<img src="./images/week_02_rust_setup_client.png" alt="Setup client code" width="600">

The output filled my terminal, so I saved it with `cargo run > genesis_block.json` and read it in my editor. The file shows the **genesis block**, the very first block of the network the client is connected to (testnet here). Each network has its own first block, so switching the URL to devnet or mainnet gives a different one:

<img src="./images/week_02_rust_run.png" alt="cargo run" width="600">

### Challenges

- The guide uses `serde_json` but never says to add it, so I had to run `cargo add serde_json` myself. It turns the Rust `block` struct into JSON text so I can print it (like `jsonEncode` in Dart).
- The guide's snippets aren't full programs: the code has to go inside `fn main()`, and I forgot the `use ckb_sdk::rpc::CkbRpcClient;` import:

<img src="./images/week_02_rust_missing_import.png" alt="error E0433 cannot find type CkbRpcClient" width="600">

- My first `cargo run` printed "Hello, world!" because I hadn't saved `main.rs`; cargo only reads the file on disk.
- The genesis block filled my terminal so I couldn't scroll up, because it holds whole script binaries as hex. Saving the output to a file fixed it.

### Next Week

- Keep learning Rust with The Rust Book: ownership, structs, enums and error handling (`Result`, `unwrap`), which the CKB SDK uses a lot
- Continue the Rust SDK guide: generate and parse addresses, then build and send a CKB transfer on testnet
- Explore `ckb-cli`: manage accounts, query cells and balances, and build and send transactions from the command line
- Payment channels: Fiber Network / Perun