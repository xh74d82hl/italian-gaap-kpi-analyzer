# Changelog

All notable changes to this project are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

Formula audit and new web layer. Nothing in this section has been released: the published binaries are still version 0.4.0. Builds from this source show version `0.5.0-dev`, so that their results are not mistaken for those of 0.4.0.

### Added

- Sourced definition of each of the 19 KPIs, with the alternatives considered (`docs/kpi/definitions.md`), and five invented balance sheets worked out independently of the code (`docs/kpi/golden-cases.md`, `tests/golden/cases.json`)
- Golden tests that compare the program with those reference values: 92 of 95 are reproduced; the other three are the quick ratio (see "Known issues")
- Property tests that check accounting identities and invariants on generated balance sheets, and unit tests for the formulas, the balance check, the validators and the positions each KPI needs
- Library target (`src/lib.rs`) exposing `build_router()`, and HTTP flow tests that drive the router in memory (`tests/http_flow.rs`)
- Balance-sheet positions that were missing: receivables from shareholders (called and not called), the within/beyond 12 months split of B.III.2, optional "beyond 12 months" parts of accrued income/prepayments and of accrued expenses/deferred income, and further splits on payables (D)
- "n.s." (not meaningful) for KPIs that have no meaning when equity is zero or negative, and "n.d." (cannot be determined) when a denominator is zero, each with its reason
- Warnings when an amount is unexpectedly negative and when the sign of the negative reserve for treasury shares has been normalised
- Results page: the formula applied and the warnings for each KPI. The formulas name aggregates such as "Attivo fisso" or "Passività correnti"; each one is defined once on the page with its art. 2424 items. A test recomputes every KPI from the printed text and compares it with the calculator
- Results page: "Modifica dati", "Cambia selezione KPI" and "Stampa PDF" are at the top as well as at the bottom, and the printout shows the application version
- Sourced reading notes for each KPI (`docs/kpi/interpretation.md`), shown on the results page under "Come leggerlo"; three KPIs carry a historical CNDCEC 2019 sector reference, the other sixteen carry no threshold. The sources are listed once, at the end of the page
- Results page: one line above the results says how many amounts with a single dot were read as thousands, and a list after the summary shows each of them, in the order of the form, with the text typed and the value used
- "Cambia selezione KPI" on the results page: goes back to the selection with the current KPIs ticked and keeps the amounts typed so far. "Indietro" on the input page does the same, including amounts that are not valid yet
- Input errors: a summary at the top with a link to each field, a message at each invalid field, and the typed values kept
- Accessibility: a label for every input, fieldsets that follow art. 2424, page landmarks, a skip link, and states written as text instead of colour alone
- Layout usable at 390 px wide, and a print stylesheet for the results page
- In the input form, a tag on the positions the selected KPIs use
- Screenshots of the new interface at 1280 and 390 px (`demo-screenshots/`)
- Continuous integration workflow (`.github/workflows/ci.yml`): `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all` and `cargo build --release` on every pull request and on pushes to `main` and `xh74d82hl/dev`, with read-only token permissions
- `.gitignore` entries for operating-system files, editor files, local environment files and the `_target/` build directory

### Changed

- **KPI names and several results differ from version 0.4.0.** The formulas were audited against sourced definitions, and the same balance sheet can now give a different value. The reasons, KPI by KPI, are in `docs/kpi/definitions.md`. In short:
  - renamed to say what they compute: KPI 3 "Indice di Liquidità di Cassa" (was "Liquidità Ciclica"), KPI 4 "Indice di Indebitamento Complessivo" (was "Indebitamento Netto"), KPI 12 "Moltiplicatore del Capitale Proprio" (was "Moltiplicatore di Equità"), KPI 13 "Debiti Finanziari oltre 12 mesi su Patrimonio Netto" (was "Indebitamento a Lungo Termine su Equità"), KPI 18 and 19 "Indice di Indebitamento (debiti e ratei, escl. fondi e TFR)" on equity and on total assets (were "Indebitamento Netto (escl. TFR)" and "Indice di Indebitamento (escl. TFR)")
  - KPI 18 and 19 are now payables plus accrued expenses and deferred income (D + E), over equity and over total assets
  - accrued income and prepayments count as current assets; the quick ratio leaves them out and also leaves out deferred tax assets
  - KPI 7, 9 and 16 use one fixed-asset aggregate, which includes receivables due beyond 12 months; KPI 16 counts provisions, employee severance and all payables due beyond 12 months as long-term funding
  - KPI 13 counts financial payables due beyond 12 months only: advances from customers and trade payables are excluded
  - KPI 10 uses tax payables and social-security payables (D.12 + D.13) and is "n.d." when none of those fields is filled in
  - the negative reserve for treasury shares always reduces equity, whatever sign is typed
- The balance check uses the same totals as the KPIs and shows them; fields that no KPI read were removed from the form
- **Amounts are read in Italian notation: `1.234` now means 1234.** Version 0.4.0 read it as a decimal (just over one). A single dot followed by exactly three digits is a thousands separator, and the results page reports each amount read this way; `1.234,56` and `1.234.567` are accepted; `1234.56` is still a decimal. The full grammar is documented in `src/app_logic/amounts.rs`
- **An amount has at most two decimals.** `1,234`, `150,000`, `0.500` and `1234.567` are rejected instead of being read as a small number: a balance sheet pasted in English notation used to come out a thousand times too small. The message for `1,234` shows how to write both readings
- Other text that version 0.4.0 accepted as a number is now rejected with a message that names the problem: exponent notation (`1e5`), `inf` and `nan`, a `+` sign, a missing digit before or after the separator (`.5`, `5.`), and amounts of 10^15 euro or more
- Negatives written as in printed accounts, `(1.234)` or with a typographic dash, are refused with the way to write them (`-1234,56`)
- Amounts and ratios are shown in Italian notation: ratios with four decimals (`1,4697`), amounts with two decimals and thousands dots (`4.170.000,00`)
- An empty field counts as zero in the sums but is no longer stored as a typed zero, so a KPI can tell "not filled in" from "zero" (used by KPI 10)
- Form fields that are not balance-sheet positions are rejected (status 400) instead of ignored; the same position sent twice is rejected too (400); an invalid value returns the form with status 422; a request body that is too large (413) or not a form (415) and an unknown path (404) show the Italian error page
- The message on the selection page is chosen by a code in the address (`/?error=no_kpi`); free text in the address is never shown
- Bootstrap and Bootstrap Icons are vendored under `static/vendor/` and compiled into the executable instead of being loaded from a CDN
- The ranges and interpretation texts without a source that were in the code (never shown on a page) are not used; a test fails if a template uses them
- Release workflow runs for any `v*.*.*` tag instead of only `v0.4.*`; the release title is the tag name; a tag with a hyphen (for example `v0.5.0-rc.1`) is published as a pre-release; the release notes name the Windows executable that is really in the archive
- READMEs and docs rewritten for the current code; links point to `https://github.com/xh74d82hl/italian-gaap-kpi-analyzer` (the repository was previously named `kpi_cee`)

### Fixed

- Balance check computed and displayed `0 / 0` instead of the real totals. The totals are compared to the cent, and a form without amounts says so instead of reporting a balance
- Total assets left out accrued income/prepayments and receivables due beyond 12 months
- KPIs with equity as denominator showed a number, as if it were meaningful, when equity was negative
- Amounts with thousands dots and a decimal comma (`1.234,56`) were refused
- "Modifica dati" on the results page opened an empty form; it now returns the amounts as typed
- An empty or invalid KPI selection and `GET /calculate` returned bare HTML or placeholders; they now redirect or show an error page
- The stylesheet was read from disk, so release executables failed outside the repository folder; it is now embedded
- A busy port caused a panic; the program now prints a message and exits with status 1

### Removed

- Bootstrap's JavaScript bundle: the pages use only its stylesheet and icons. One small script of the application (`static/js/app.js`) handles select all, print and the focus on the error summary; selecting, entering data and reading results work without JavaScript, and the buttons that need it are hidden when it is off
- Unused dependencies: `anyhow`, `thiserror`, `validator`, `tower-http`, `num-traits`, `askama_axum` (`tower` is now a development dependency only)
- The four screenshots of the old interface (`selezione kpi.png`, `selezione kpi_1.png`, `inserimento dati.png`, `risultati.png`)
- Tracked `.DS_Store` files
- Python leftovers: `.python-version`, `tests/__init__.py` and the old test suite `tests/test_calculator.py.legacy` (nothing ran them; they remain in the Git history)
- `templates/partials/_input_field.html`, no longer used by the input form

### Security

- Pages make no request to third-party hosts: all styles, scripts and fonts are served by the application itself, and a test checks it
- Every response carries `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer` and a Content Security Policy that allows only the application's own files, with no inline script or style; pages are sent with `Cache-Control: no-store`
- Amounts travel only in request bodies, never in an address, so they do not reach the browser history
- The release job runs only for a tag pushed to the original repository, never in a fork
- Release build jobs get a read-only token; only the publishing job can write repository contents
- The tag name reaches the release script through an environment variable instead of being expanded inside the script

### Known issues

- Abbreviated (art. 2435-bis) and micro (art. 2435-ter) statements are not fully supported: there is no dedicated mode, and some KPIs are approximate or "n.d." (see the end of `docs/kpi/definitions.md`)
- Quick ratio: the code keeps accrued income and prepayments out of the numerator, while three golden values include them; one ignored test documents the open question
- The input page shows every balance-sheet position, not only those the selected KPIs need
- Some classifications are decisions the owner may reverse; they are listed in the "Decisioni" table of `docs/kpi/definitions.md`
- The interface is in Italian only
- The server always listens on `127.0.0.1:5001`; the address cannot be changed without rebuilding
- The published 0.4.0 binaries contain the old formulas and interface
- The Linux release archive ships the executable as `kpi_cee`, the Windows archive as `italian-gaap-kpi-analyzer.exe`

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
