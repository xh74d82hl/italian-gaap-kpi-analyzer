# Changelog

All notable changes to this project are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Rust unit tests for the KPI formulas, balance-sheet check, input validators and KPI requirements (31 tests, run with `cargo test`)
- `src/app_logic/positions.rs`: one place for the balance-sheet position codes used by the calculator and the KPI requirements
- Friendly error page (`templates/error.html`) for invalid or empty KPI selections
- Continuous integration workflow (`.github/workflows/ci.yml`): `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all` and `cargo build --release` on every pull request and on pushes to `main` and `xh74d82hl/dev`, with read-only token permissions, dependency caching and one run per branch or pull request
- `.gitignore` entries for operating-system files, editor files, local environment files and the `_target/` build directory

### Changed

- Release workflow now runs for any `v*.*.*` tag instead of only `v0.4.*`
- Release title is the tag name (it used to end with "- Rust port"), and a tag containing a hyphen (for example `v0.5.0-rc.1`) is published as a pre-release
- Release notes now name the Windows executable that is really inside the archive (`italian-gaap-kpi-analyzer.exe`)
- README, English README and docs: links point to `https://github.com/xh74d82hl/italian-gaap-kpi-analyzer` (the repository was previously named `kpi_cee`), the clone instructions use the new folder name, and the feature list, dependency list and CI section describe what the code does today
- Removed the unused `tower` and `tower-http` dependencies

### Fixed

- Quick Ratio now includes current financial assets and cash (positions 46-50)
- Tax/Social Debt Ratio now uses tax payables (85) + social security payables (86) instead of TFR
- Fixed Asset Coverage Ratio now checks the fixed-assets denominator, avoiding `inf` results
- Non-current Assets Coverage now includes long-term debt in the numerator
- Financial Assets Ratio now includes both fixed (26-30) and current (46-48) financial assets
- Long-term Debt now excludes customer advances (75) and trade payables (76)
- Total assets now include prepaid expenses (51) and receivables over 12 months (`*.NCA`)
- Balance-sheet check now computes and displays real asset/liability totals instead of `0 / 0`
- Input form: empty optional fields are treated as zero, decimal commas are accepted, and invalid values are shown inline with the submitted data preserved
- Empty KPI selection, invalid selections and `GET /calculate` now return friendly redirects/errors instead of bare HTML or placeholders
- Restored Bootstrap-based layout across all Askama templates; added Select all / Deselect all buttons
- Embedded the stylesheet in the binary so release executables work from any directory
- Busy port now prints a clear message and exits with status 1 instead of panicking
- Updated README and docs for the Rust port

### Removed

- Tracked `.DS_Store` files
- Python leftovers: `.python-version`, `tests/__init__.py` and the historical test suite `tests/test_calculator.py.legacy` (nothing ran them; they remain in the Git history)
- `templates/partials/_input_field.html`, no longer used by the input form

### Security

- The release job runs only for a tag pushed to the original repository, never in a fork
- Release build jobs get a read-only token; only the publishing job can write repository contents
- The tag name reaches the release script through an environment variable instead of being expanded inside the script

### Known issues

- Cargo warns at build time that `anyhow`, `chrono`, `thiserror` and `validator` are declared in `Cargo.toml` but not used
- The server always listens on `127.0.0.1:5001`; the address cannot be changed without rebuilding
- The Linux archive ships the executable as `kpi_cee`, the Windows archive as `italian-gaap-kpi-analyzer.exe`
- The results page shows a short description of each KPI; the interpretation notes stored in the KPI configuration are not displayed yet

## [0.4.0] - 2026-04-28

### Added

- Complete Rust port from Python/Flask to Rust/Axum/Askama
- 19 KPI finanziari: current_ratio, quick_ratio, cash_ratio, debt_to_equity, debt_ratio, working_capital, asset_rigidity_index, asset_elasticity_index, fixed_asset_coverage_ratio, tax_social_debt_on_assets_ratio, tangible_net_worth, equity_multiplier, long_term_debt_to_equity, intangible_assets_ratio, financial_assets_ratio, non_current_assets_coverage, net_working_capital_ratio, debt_to_equity_excl_tfr, debt_ratio_excl_tfr
- Askama templates for KPI selection, balance sheet input, and results display
- Native binary builds for Linux and Windows via GitHub Actions

### Changed

- Web framework: Flask (Python) → Axum (Rust)
- Templating: Jinja2 → Askama
- Binary build: PyInstaller → cargo build --release
- Application server now binds on `127.0.0.1:5001`

### Removed

- All Python source files (`app.py`, `app_logic/*.py`, `requirements.txt`, `pyproject.toml`, `kpi_cee.spec`)
- Python dependencies and virtual environment configuration
- Flask session management (to be reimplemented in Rust if needed)

## [0.3.4 Beta] - 2025-05-21

### Added

- **UI (KPI Selection Page):**
  - Added "Select All" and "Deselect All" buttons for KPI selection.
  - Added a "Procedi all'Inserimento Dati" button at the top of the KPI selection page, positioned on the same horizontal line as the "Select/Deselect All" buttons (select/deselect on the left, proceed on the right).

### Changed

- **Refactoring:** Split the main `app_logic/constants.py` file into multiple, more focused configuration files (`balance_sheet_config.py`, `kpi_config.py`, `mappings_config.py`, `kpi_requirements_logic.py`) to improve code organization and maintainability. The original `constants.py` now imports from these new files.

### Fixed

- **UI (Print):** Resolved vertical overlap issue in the KPI summary print view, ensuring KPI cards stack correctly.

## [0.3.3 Beta] - 2025-05-21

### Added

- Implemented server-side session management using Flask-Session to resolve browser cookie size limitations
- Added functionality to preserve user input data when validation errors occur
- Added visual feedback for validation errors by highlighting invalid input fields in red
- Improved user experience with field-specific error messages that clear when the user starts typing

### Fixed

- Resolved issue with data not being kept in memory when validation errors occur
- Updated deprecated datetime.utcnow() to use timezone-aware datetime.now(UTC)
- Fixed print layout issues with overlapping KPI tiles when printing complete reports
- Improved position name display in results page to avoid "Nome non trovato" messages

## [0.3.2 Beta] - 2025-05-14

### Changed

- **Core Architecture:** Migrated CEE balance sheet position keys from integers to strings throughout the application (e.g., in `app_logic/constants.py`, `app.py`, `templates/input.html`). This foundational change allows for more flexible position definitions, such as `'39'` for current and `'39.NCA'` for non-current assets.
- Refined `quick_ratio` definition in `app_logic/constants.py` for closer alignment with standard financial practices by ensuring the numerator correctly combines liquid assets, cash, and current financial assets, and the denominator uses current liabilities.

### Fixed

- Resolved `NameError` in `app_logic/constants.py` where `_kpi_req_total_assets` was used before its definition; corrected by reordering variable initializations.
- Addressed various `TypeError` and `KeyError` issues in `app.py` and `app_logic/constants.py` stemming from the transition to string-based position keys.
- Corrected logic in `app.py` for building `required_structure` to accurately handle nested dictionary structures for receivables in `templates/input.html` after the string key migration.
- General review and confirmation of other KPI definitions in `app_logic/constants.py` against financial standards.

## [0.3.1] - 2025-05-14

### Added

- New KPIs: `debt_to_equity_excl_tfr` and `debt_ratio_excl_tfr` to provide financial insights excluding the Employee Severance Indemnity (TFR).

### Changed

- Updated `app_logic/constants.py` to include `POS_TOTAL_LIABILITIES_EXCL_TFR` and new entries in `KPI_REQUIREMENTS` for the TFR-exclusive KPIs.
- Modified `app_logic/calculator.py` to implement the calculation logic for `debt_to_equity_excl_tfr` and `debt_ratio_excl_tfr`.

## [0.3.0 Beta] - 2025-05-14

### Added

- **PDF Export Functionality:**
  - Users can now print the KPI results page to PDF directly from their browser.
  - Added two print modes accessible via buttons on the results page:
    - **Stampa Riepilogo KPI:** Prints a summary of the calculated KPI values, formatted for a clean, full-page overview.
    - **Stampa Report Completo:** Prints the KPI results followed by the detailed input data used for each KPI (in a two-column layout under each respective KPI card) and the "Controllo Quadratura" section at the end.
  - Implemented client-side printing using `window.print()` and CSS `@media print` rules to style the output for both modes, ensuring a good user experience without server-side PDF generation dependencies.
- Updated application version to 0.3.0 Beta in `app.py` and relevant documentation.

### Changed

- Minor CSS adjustments for print layout and on-screen display consistency.

### Fixed

- Resolved various template rendering issues related to the print functionality development.
