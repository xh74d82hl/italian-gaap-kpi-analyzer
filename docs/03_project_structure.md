# Project Structure (Version 0.4.0)

This document outlines the main directories and files in the KPI CEE project. The application is written in Rust (edition 2021) using Axum 0.7 for HTTP and Askama for server-side templates.

```
italian-gaap-kpi-analyzer/
├── Cargo.toml                 # Package metadata and dependencies
├── Cargo.lock                 # Locked dependency versions
├── src/
│   ├── main.rs                # Axum router, handlers, and template structs
│   └── app_logic/             # Core application logic
│       ├── mod.rs             # Module declarations
│       ├── calculator.rs      # KPI calculation and balance-sheet check
│       ├── positions.rs       # Balance-sheet position definitions
│       ├── kpi_config.rs      # KPI definitions and the 19 available KPIs
│       ├── kpi_requirements_logic.rs # Which positions each KPI requires
│       ├── balance_sheet_config.rs   # Balance-sheet layout data
│       ├── validators.rs      # Financial data and KPI selection validation
│       ├── constants.rs       # Shared constants
│       └── mappings_config.rs # Mapping definitions
├── templates/                 # Askama templates, compiled into the binary
│   ├── base.html              # Common layout
│   ├── select_kpi.html        # KPI selection page (/)
│   ├── input.html             # Financial data input form (/input)
│   ├── results.html           # KPI results display (/calculate)
│   └── error.html             # Friendly error page
├── static/
│   └── css/
│       └── custom.css         # Stylesheet, embedded via include_str!
├── .github/
│   └── workflows/
│       ├── ci.yml             # fmt, clippy, tests and a release build on pull requests and pushes
│       └── release.yml        # Builds Linux/Windows binaries and publishes releases
├── docs/                      # Project documentation
│   ├── README.md              # Documentation overview
│   ├── 01_installation.md     # How to install and run
│   ├── 02_building_from_source.md # How to build the release binary
│   ├── 03_project_structure.md# This file
│   └── 04_contributing.md     # Guidelines for contributors
├── demo-screenshots/          # Screenshots (and sample data) used in the READMEs
├── README.md                  # Main project README (Italian)
├── README.en.md               # English README
├── CHANGELOG.md               # Release history
├── .gitignore                 # Intentionally untracked files
└── LICENSE                    # Project license information
```

## Key Components

*   **`src/main.rs`**: The entry point. It defines the Axum `Router`, the request handlers (`/`, `/input`, `/calculate`, `/static/css/custom.css`), the Askama template structs, and the server bootstrap. It binds to `127.0.0.1:5001`; if the port is taken, it prints a friendly message and exits with status 1. The stylesheet is embedded with `include_str!("../static/css/custom.css")`.
*   **`src/app_logic/`**: The business logic, tested through `#[cfg(test)]` modules.
    *   `calculator.rs`: Performs the KPI calculations and the balance-sheet integrity check.
    *   `kpi_config.rs`: Defines the KPIs, including the 19 available ones.
    *   `kpi_requirements_logic.rs`: Maps each KPI to the balance-sheet positions it needs.
    *   `positions.rs` / `balance_sheet_config.rs`: Define the CEE-format balance-sheet positions and layout.
    *   `validators.rs`: Validates user input and KPI selection.
    *   `constants.rs` / `mappings_config.rs`: Shared constants and mapping definitions.
*   **`templates/`**: Askama templates. They are compiled into the executable, so changes require a rebuild.
*   **`static/css/custom.css`**: The only static asset, embedded in the binary at compile time.
*   **Tests**: The unit tests live next to the code in `src/app_logic/` (`#[cfg(test)]` modules); run them with `cargo test`. The historical Python suite has been removed.
*   **`.github/workflows/ci.yml`**: Runs `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all` and `cargo build --release` on pull requests and on pushes to `main` and `xh74d82hl/dev`.
*   **`.github/workflows/release.yml`**: Release pipeline. On tags matching `v*.*.*` it builds native Linux and Windows binaries, packages them, and publishes a GitHub Release.
*   **`docs/`**: Detailed documentation for users and developers.

## Request Flow

1. `GET /` — KPI selection page (19 KPIs available from `kpi_config.rs`).
2. `POST /input` — validates the selected KPIs and renders the balance-sheet input form.
3. `POST /calculate` — validates the submitted data and renders the results page.
4. `GET /calculate` — redirects to `/`.
5. An empty KPI selection results in a friendly error page or redirect rather than a crash.
