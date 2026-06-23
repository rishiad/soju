# Soju

Soju is a Rust core for managing a macOS Windows-game compatibility layer.

The current scope is intentionally UI-free:

- inspect host compatibility;
- detect required tools/runtimes;
- produce an install plan;
- install the base compatibility layer through system/Homebrew tools;
- create, inspect, and run commands in Wine bottles/prefixes.

## Commands

```bash
cargo run -p cli -- doctor
cargo run -p cli -- check
cargo run -p cli -- install --dry-run
cargo run -p cli -- install
cargo run -p cli -- bottle create Steam
cargo run -p cli -- bottle create Steam --windows-version win11 --sync esync
cargo run -p cli -- bottle create Steam --runtime /opt/homebrew/bin/wine64 --root ~/Games/SojuBottles
cargo run -p cli -- bottle create Steam --env FOO=bar --env BAZ=qux
cargo run -p cli -- bottle list
cargo run -p cli -- bottle show Steam
cargo run -p cli -- bottle shellenv Steam
cargo run -p cli -- bottle run Steam ~/Downloads/Setup.exe
```

The `cli` package builds a `soju` binary. All real logic lives in the `soju` library package under `crates/lib`.

Bottle state is stored as TOML under `~/Library/Application Support/app.Soju.Soju/`:

```text
state.toml
bottles/<bottle-id>/bottle.toml
bottles/<bottle-id>/prefix/
bottles/<bottle-id>/logs/
```
