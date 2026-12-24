# Contributing to KPI CEE

Thank you for your interest in contributing to KPI CEE!

At this stage, the project is primarily maintained by the initial author. However, suggestions, bug reports, and feature requests are welcome.

## How to Contribute

1.  **Reporting Bugs:**
    *   Please open an issue on the [GitHub Issues page](https://github.com/VincenzoRocchi/kpi_cee/issues).
    *   Describe the bug in detail, including steps to reproduce, expected behavior, and actual behavior.
    *   Include your operating system and the output of `rustc --version` / `cargo --version` if relevant.

2.  **Suggesting Enhancements or Features:**
    *   Open an issue on GitHub to discuss your ideas before implementation.

3.  **Pull Requests:**
    *   For significant changes, please discuss them via an issue first.
    *   Fork the repository.
    *   Create a new branch for your feature or bug fix.
    *   Keep the code consistent with the existing Rust style, add tests where applicable, and make sure the checks below pass.
    *   Submit a pull request with a clear description of your changes.

## Development Setup

Install a stable Rust toolchain via [rustup](https://rustup.rs), clone the repository, and run the application with:

```bash
cargo run
```

See the [Installation Guide (Running from Source)](./01_installation.md#option-2-running-from-source-code) and [Building from Source](./02_building_from_source.md) for details.

## Before Submitting

Run the same checks as CI:

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

*   `cargo test` runs the Rust unit tests in `src/app_logic/`, which cover the KPI calculator, the balance-sheet check, the validators, and KPI requirements.
*   `tests/test_calculator.py.legacy` is the old Python suite. It is no longer part of the build and is kept only for historical reference; do not rely on it for verification.
*   Templates are compiled into the binary by Askama, so template changes are type-checked at build time and require a rebuild to appear.

## Code of Conduct (To be defined)

Please note that this project aims to maintain a welcoming and inclusive environment. A formal Code of Conduct may be added in the future.
