# Building from Source

The project is a Rust application (Axum 0.7 + Askama) with a library target (`src/lib.rs`) and a small binary (`src/main.rs`). Building it gives one self-contained executable.

## Prerequisites

1.  A **stable Rust toolchain** installed with [rustup](https://rustup.rs) (`rustc` and `cargo` on your `PATH`).
2.  The repository cloned, with its root as your working directory.
3.  Network access for the first build, so that Cargo can fetch the crates listed in `Cargo.toml`.

## Build

```bash
cargo build --release
```

The result is:

*   **Linux/macOS:** `target/release/italian-gaap-kpi-analyzer`
*   **Windows:** `target\release\italian-gaap-kpi-analyzer.exe`

Askama compiles the templates into the executable, and the stylesheet, Bootstrap and the icon font under `static/` are embedded with `include_str!` and `include_bytes!`. No `templates/` or `static/` folder has to ship next to the executable.

Start it with:

```bash
./target/release/italian-gaap-kpi-analyzer
```

Then open `http://127.0.0.1:5001`.

## Development build

`cargo run` builds a debug executable and starts the server in one step:

```bash
cargo run
```

Templates and static files are compiled in, so a change to them shows up only after a rebuild.

## Checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release
```

CI (`.github/workflows/ci.yml`) runs these four commands on every pull request and on pushes to `main` and `xh74d82hl/dev`.

`cargo test` runs four kinds of tests:

*   unit tests next to the code in `src/` (formulas, balance check, how amounts are read, validators, required positions, reading notes);
*   golden tests (`src/app_logic/golden_tests.rs`), which compare the program with the reference values in `tests/golden/cases.json`;
*   property tests (`src/app_logic/property_tests.rs`), which check accounting identities and invariants on generated balance sheets;
*   HTTP flow tests (`tests/http_flow.rs`), which drive the router in memory without opening a port.

One test is ignored on purpose: it documents an open question, the quick-ratio numerator. `cargo test -- --ignored` runs it, and it is expected to fail.

## Automated releases

`.github/workflows/release.yml` runs for tags matching `v*.*.*`. It builds on `ubuntu-latest` and `windows-latest`, packages `kpi_cee-linux.tar.gz` (containing `kpi_cee/kpi_cee`) and `kpi_cee-windows.zip` (containing `italian-gaap-kpi-analyzer.exe`) and publishes a GitHub Release. A tag with a hyphen, such as `v0.5.0-rc.1`, is published as a pre-release. The release job does not run in forks. No macOS build is produced.

The latest published release is 0.4.0, which predates the formula audit.

## Troubleshooting

*   Check that `rustc --version` reports a stable toolchain; update it with `rustup update stable`.
*   Delete `target/` and rebuild if the build artefacts look stale or corrupted.
*   CI turns Clippy warnings into errors (`-D warnings`), so fix warnings before opening a pull request.
*   For Cargo problems, see the [Cargo Book](https://doc.rust-lang.org/cargo/).
