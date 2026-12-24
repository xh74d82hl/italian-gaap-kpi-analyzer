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
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all
```

The same commands, plus `cargo build --release`, run in CI (`.github/workflows/ci.yml`) on every pull request and on pushes to `main` and `xh74d82hl/dev`.

The `cargo test` suite covers the KPI calculator, the balance-sheet check, the validators, and KPI requirements. The old Python suite has been removed from the repository.

## Automated Releases

The GitHub Actions workflow in `.github/workflows/release.yml` runs `cargo build --release` on `ubuntu-latest` and `windows-latest` for tags matching `v*.*.*`, packages the resulting binaries as `kpi_cee-linux.tar.gz` (containing `kpi_cee/kpi_cee`) and `kpi_cee-windows.zip` (containing `italian-gaap-kpi-analyzer.exe`), and publishes a GitHub Release. A tag with a hyphen (for example `v0.5.0-rc.1`) is published as a pre-release, and the release job does not run in forks. No macOS build is produced.

## Troubleshooting Build Issues

*   Make sure `rustc --version` reports a stable toolchain; update it with `rustup update stable`.
*   Delete `target/` and rebuild if you hit stale or corrupted artifacts.
*   Read the compiler and Clippy diagnostics: the project enforces `-D warnings` in CI, so warnings become errors.
*   For Cargo-specific problems, consult the [Cargo Book](https://doc.rust-lang.org/cargo/).
