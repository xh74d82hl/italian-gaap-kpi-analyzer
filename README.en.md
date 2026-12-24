# italian-gaap-kpi-analyzer (KPI Calculator for Italian Financial Statements) - Version 0.4.0

<!-- Badges: License, Rust Version, Axum Version -->
![License](https://img.shields.io/github/license/xh74d82hl/italian-gaap-kpi-analyzer)
![Rust Version](https://img.shields.io/badge/rust-2021%20edition-orange)
![Axum Version](https://img.shields.io/badge/axum-0.7-blue)

**A web application to calculate Key Performance Indicators (KPIs) from Italian GAAP-compliant financial statements.**

## Table of Contents
- [About The Project](#about-the-project)
- [Features](#features)
- [Demo Screenshots](#demo-screenshots)
- [Getting Started](#getting-started)
- [How to Use](#how-to-use)
- [Building Your Own Executable](#building-your-own-executable)
- [Documentation](#documentation)
- [Dependencies](#dependencies)
- [License](#license)
- [Contributing](#contributing)
- [Development](#development)
- [CI/CD Pipeline (Checks and Automated Releases)](#cicd-pipeline-checks-and-automated-releases)
- [Roadmap / Future Enhancements](#roadmap--future-enhancements)
- [Contact](#contact)

## About The Project

KPI CEE is a web tool written in Rust (Axum + Askama) for financial analysts, accountants, students, and business owners. It simplifies the analysis of financial statements by automatically calculating key financial ratios and KPIs based on the structure defined by the Italian Civil Code (Art. 2424 Codice Civile - CEE format).

This is an open-source project, free to use, modify, and distribute. Use it as a learning tool, a quick calculator, or adapt it to your specific needs!

## Features

- **Italian GAAP Compliance**: Structured around the official CEE format.
- **19 KPIs available**: Current Ratio, Quick Ratio, Cash Ratio, Debt to Equity, Debt Ratio, Working Capital, asset rigidity and elasticity indices, fixed asset coverage, tangible net worth, and more.
- **Intuitive Web Interface**: Easily select KPIs and input financial data.
- **Detailed Results**: View each KPI value with a short description of the indicator and the outcome of the balance-sheet check.
- **PDF Export**: The "Stampa PDF" button opens the browser print dialog, from which the results page can be saved as PDF.
- **Self-contained binary**: CSS and templates are compiled into the executable, so no external files are needed.

## Demo Screenshots

Below are example screenshots demonstrating the main features and workflow of the KPI Analyzer:

*The data utilized in these screenshots is available in the `demo-screenshots/data` folder.*

### KPI Selection

![Screenshot of KPI selection page, showing available KPIs to choose](demo-screenshots/selezione%20kpi.png)
*Choose which KPIs to calculate from the available list.*

### KPI Selection (Scrolled)

![Screenshot of KPI selection page after scrolling, showing more KPI options](demo-screenshots/selezione%20kpi_1.png)
*View of the KPI selection page after scrolling down to see more options.*

### Data Entry

![Screenshot of data entry page, where users input financial statement data](demo-screenshots/inserimento%20dati.png)
*Enter the required financial statement data for KPI calculation.*

### Results

![Screenshot of results page, displaying calculated KPIs and their interpretations](demo-screenshots/risultati.png)
*View the calculated KPIs and their interpretations.*

## Getting Started

There are two main ways to use KPI CEE:

### 1. Using Pre-built Releases (Windows & Linux)

Download ready-to-run binaries for Windows and Linux. The current release workflow only produces native builds for these two platforms: there are no pre-built macOS binaries, so macOS users should run from source (see below).

1. Go to the **[Releases Page](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/releases)**.
2. Download the archive for your OS (e.g., `kpi_cee-windows.zip` or `kpi_cee-linux.tar.gz`).
3. Extract the archive.
4. Run the executable: `kpi_cee` inside the extracted `kpi_cee/` folder on Linux, `italian-gaap-kpi-analyzer.exe` on Windows. No other files are required: templates and CSS are embedded in the binary.
5. Open your browser at `http://127.0.0.1:5001`.

For more detailed OS-specific instructions, see the **[Installation Guide in our Docs](./docs/01_installation.md)**.

### 2. Running from Source Code (Recommended for macOS, also for Windows/Linux)

This gives you more flexibility, is the best way to get the latest updates, and is great if you want to see the code or modify it.

#### Installing Rust

The project requires a stable Rust toolchain. The recommended way to install it is [`rustup`](https://rustup.rs):

- **macOS/Linux:**

    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```

- **Windows:** download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs).

After installation, verify the toolchain:

```bash
rustc --version
cargo --version
```

Python, virtual environments, `pip`, `uv`, and environment variables such as `SECRET_KEY` are not required.

#### Setup Steps

1. **Prerequisites:**
    - **Stable Rust** installed via [rustup](https://rustup.rs).
    - **Git:** To clone the repository. ([Install Git](https://git-scm.com/book/en/v2/Getting-Started-Installing-Git)).

2. **Clone the repository:**

    ```bash
    git clone https://github.com/xh74d82hl/italian-gaap-kpi-analyzer.git
    cd italian-gaap-kpi-analyzer
    ```

3. **Run the application:**

    ```bash
    cargo run
    ```

    Cargo downloads and compiles the dependencies declared in `Cargo.toml`. When the build finishes, the server listens on `http://127.0.0.1:5001`: open your browser at that address.

    If port 5001 is already in use, the process prints a friendly message and exits with status 1 instead of panicking.

For further details, refer to the **[Installation Guide for Running from Source](./docs/01_installation.md#option-2-running-from-source-code)**.

## How to Use

1. Open your browser and go to `http://127.0.0.1:5001` after starting the application.
2. Select the KPIs you want to calculate from the list (19 available).
3. Enter the required financial statement data on the `/input` page.
4. Submit the form: the calculated KPIs and their descriptions appear on the results page.
5. Optionally, save the results as PDF with the "Stampa PDF" button (browser print).

Page flow: `/` (KPI selection) → `POST /input` → `/input` (balance-sheet data) → `POST /calculate` → results page. A `GET /calculate` request redirects to the home page. If no KPI is selected, a friendly error page is shown.

## Building Your Own Executable

If you've modified the code or want to package it yourself, build an optimized release binary:

```bash
cargo build --release
```

The binary is produced at `target/release/italian-gaap-kpi-analyzer` (on Windows `target/release/italian-gaap-kpi-analyzer.exe`). It is self-contained and can be copied and launched from any working directory.

Detailed instructions are available in the **[Building from Source Guide](./docs/02_building_from_source.md)**.

## Documentation

For more in-depth information, including project structure and contribution guidelines, please visit our main **[Documentation Hub](./docs/README.md)**.

## Dependencies

- Rust (2021 edition) with a stable toolchain via [rustup](https://rustup.rs)
- [Axum](https://github.com/tokio-rs/axum) 0.7 (HTTP server)
- [Askama](https://github.com/askama-rs/askama) 0.12 (compiled templates)
- [Tokio](https://github.com/tokio-rs/tokio) (async runtime), `serde` and `url`
- `Cargo.toml` also declares crates (`chrono`, `validator`, `thiserror`, `anyhow`) that the current code does not use: Cargo reports this with a warning at build time

## License

This project is licensed under the terms detailed in the [LICENSE](./LICENSE) file.

## Contributing

Contributions, suggestions, and bug reports are welcome! Please see our **[Contributing Guide](./docs/04_contributing.md)** for more details.

## Development

If you're contributing or modifying the code:

- Follow the "Running from Source" steps above to install the Rust toolchain.
- Run tests with Cargo:

    ```bash
    cargo test
    ```

    The suite covers the KPI calculator, the balance-sheet check, the validators, and KPI requirements. The old Python suite has been removed from the repository (it remains in the Git history).

- Before submitting a change, format and lint the code:

    ```bash
    cargo fmt --all -- --check
    cargo clippy --all-targets -- -D warnings
    cargo test --all
    ```

    These are the same checks CI runs (`cargo fmt` without `--check` applies the formatting).

## CI/CD Pipeline (Checks and Automated Releases)

- **Checks ([ci.yml](./.github/workflows/ci.yml)):** on every pull request and on every push to `main` and `xh74d82hl/dev`, GitHub Actions runs `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all` and a `cargo build --release` build.
- **Releases ([release.yml](./.github/workflows/release.yml)):** when a version tag of the form `v*.*.*` is pushed (e.g., `v0.4.0`), GitHub Actions builds native binaries for Windows and Linux and creates a GitHub Release. A tag with a hyphen (e.g., `v0.5.0-rc.1`) is published as a pre-release. No release is created in forks.

The published archives contain only the executable; no external template or static files are needed.

## Roadmap / Future Enhancements

Planned features and improvements:
- Double language support (English/Italian)
- Possible support for additional balance sheet standards (e.g., IFRS)
- More mappings and the ability to standardize them for various use cases
- User-customizable mappings (users can implement their own mapping logic if needed)

## Contact

For questions, support, or suggestions, please open an issue on the [GitHub Issues page](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/issues) or contact the maintainer via the email listed in the repository profile.
