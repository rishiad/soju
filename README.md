# Soju

Soju is a Rust core for managing a macOS Windows-game compatibility layer.

The current scope is intentionally UI-free:

- inspect host compatibility;
- detect required tools/runtimes;
- produce an install plan;
- install the base compatibility layer through system/Homebrew tools.

## Commands

```bash
cargo run -p cli -- doctor
cargo run -p cli -- check
cargo run -p cli -- install --dry-run
cargo run -p cli -- install
```

The `cli` package builds a `soju` binary. All real logic lives in the `soju` library package under `crates/lib`.
