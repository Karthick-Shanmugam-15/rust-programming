# rust-programming

## Create a new project with Cargo

To create a new Rust project, use Cargo, Rust's package manager and build system. Open your terminal and run:

```bash
cargo new rust-programming
```

## Run the project

```bash
cargo run
```

To run the project without printing Cargo's build output, use the `-q` (quiet) flag:

```bash
cargo run -q
```

## Common Cargo commands

| Command | What it does |
|---|---|
| `cargo build` | Compile in debug mode (fast to build, slower to run). Output goes to `target/debug/` |
| `cargo build --release` | Compile with optimizations (slower to build, fast to run). Output goes to `target/release/` |
| `cargo run` | Build and run in debug mode |
| `cargo run --release` | Build and run with optimizations |
| `cargo run -q` | Run without printing Cargo's build output |
| `cargo check` | Check the code for errors without producing a binary (fastest feedback) |
| `cargo test` | Run all tests |
| `cargo test <name>` | Run only tests whose name contains `<name>` |
| `cargo fmt` | Format the code using the standard Rust style |
| `cargo clippy` | Run the linter to catch common mistakes and suggest improvements |
| `cargo doc --open` | Build documentation and open it in the browser |
| `cargo clean` | Delete the `target/` folder (all build output) |
| `cargo add <crate>` | Add a dependency to `Cargo.toml` |
| `cargo update` | Update dependencies to the latest compatible versions |

## Useful flags

| Flag | What it does | Example |
|---|---|---|
| `--release` | Build with optimizations | `cargo build --release` |
| `-q`, `--quiet` | Hide Cargo's output | `cargo run -q` |
| `-v`, `--verbose` | Show detailed output | `cargo build -v` |
| `--bin <name>` | Choose which binary to run | `cargo run --bin rust-programming` |
| `--` | Pass the arguments after it to your program | `cargo run -- arg1 arg2` |
| `-- --nocapture` | Show `println!` output during tests | `cargo test -- --nocapture` |
