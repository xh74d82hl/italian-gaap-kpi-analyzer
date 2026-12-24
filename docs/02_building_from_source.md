# Building from Source

The project is a Rust application (Axum 0.7 + Askama). Building it produces a single self-contained executable; there is no packaging step and no PyInstaller involved.

## Prerequisites

1.  **Stable Rust toolchain** installed via [rustup](https://rustup.rs) and available on your `PATH` (`rustc`, `cargo`).
2.  **Project cloned** and the repository root as your working directory.
3.  Network access for the first build, so that Cargo can fetch the crates listed in `Cargo.toml`.

## Build Command

From the project root:

```bash
cargo build --release
```

## Output

After a successful build:

*   **Linux/macOS:** `target/release/italian-gaap-kpi-analyzer`
*   **Windows:** `target\release\italian-gaap-kpi-analyzer.exe`

The binary is self-contained. Askama templates are compiled into it at build time and `static/css/custom.css` is embedded with `include_str!`, so the executable can be copied anywhere and launched from any working directory — no `templates/` or `static/` folder needs to ship alongside it.

Run it with:

```bash
./target/release/italian-gaap-kpi-analyzer
```

Then open `http://127.0.0.1:5001`.

## Development Build

For everyday development, `cargo run` builds a debug binary and starts the server in one step:

```bash
cargo run
```

## Checks Before Shipping a Build

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The `cargo test` suite covers the KPI calculator, the balance-sheet check, the validators, and KPI requirements. The legacy `tests/test_calculator.py.legacy` file is the old Python suite; it is not executed by Cargo and is kept only for historical reference.

## Automated Releases

The GitHub Actions workflow in `.github/workflows/release.yml` runs `cargo build --release` on `ubuntu-latest` and `windows-latest` for tags matching `v0.4.*`, packages the resulting binaries as `kpi_cee-linux.tar.gz` and `kpi_cee-windows.zip`, and publishes a GitHub Release. No macOS build is produced.

## Troubleshooting Build Issues

*   Make sure `rustc --version` reports a stable toolchain; update it with `rustup update stable`.
*   Delete `target/` and rebuild if you hit stale or corrupted artifacts.
*   Read the compiler and Clippy diagnostics: the project enforces `-D warnings` in CI, so warnings become errors.
*   For Cargo-specific problems, consult the [Cargo Book](https://doc.rust-lang.org/cargo/).
