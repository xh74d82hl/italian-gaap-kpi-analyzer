# Project Structure

The application is written in Rust (edition 2021) with Axum 0.7 for HTTP and Askama for server-side templates. It is one crate with a library target and a binary target.

```
italian-gaap-kpi-analyzer/
├── Cargo.toml                 # Package metadata and dependencies
├── Cargo.lock                 # Locked dependency versions
├── src/
│   ├── main.rs                # Binary: binds 127.0.0.1:5001 and serves the router
│   ├── lib.rs                 # Library: build_router(), handlers, template structs, response headers
│   ├── interpretations.rs     # Loads the reading notes from docs/kpi/interpretation.json
│   └── app_logic/             # Calculation logic, no HTTP
│       ├── mod.rs             # Module declarations
│       ├── amounts.rs         # Reads and writes amounts in Italian notation
│       ├── positions.rs       # Position codes and the aggregates built from them
│       ├── balance_sheet_config.rs   # Names and layout of the art. 2424 positions
│       ├── formulas.rs        # Definitions of the aggregates named in the printed formulas
│       ├── kpi_config.rs      # The 19 KPIs: key, name, category, description, formula text
│       ├── kpi_requirements_logic.rs # Which positions each KPI needs
│       ├── calculator.rs      # KPI formulas, balance check, value formatting, notes
│       ├── validators.rs      # Form values and KPI selection validation
│       ├── golden_tests.rs    # Tests against tests/golden/cases.json
│       ├── property_tests.rs  # Identities and invariants on generated balance sheets
│       ├── constants.rs       # Shared application state
│       └── mappings_config.rs # Placeholder, no code yet
├── templates/                 # Askama templates, compiled into the executable
│   ├── base.html              # Common layout, landmarks, skip link
│   ├── select_kpi.html        # KPI selection page
│   ├── input.html             # Balance-sheet input form
│   ├── results.html           # Results page
│   └── error.html             # Error page (400, 404, 413, 415)
├── static/
│   ├── css/custom.css         # Application stylesheet, including print rules
│   ├── js/app.js              # The only script: select all, print, focus on the error summary
│   └── vendor/                # Bootstrap 5.3.3 and Bootstrap Icons 1.11.3, with their licences
├── tests/
│   ├── http_flow.rs           # HTTP tests that drive the router in memory
│   └── golden/                # cases.json, mapping.json and the script that recomputed KPI 18 and 19
├── docs/
│   ├── README.md              # Documentation index
│   ├── 01_installation.md … 04_contributing.md
│   └── kpi/                   # Definitions with sources, golden cases, reading notes (Italian)
├── demo-screenshots/          # Screenshots used in the READMEs
├── site/                      # Landing page (Italian), not part of the application
│   ├── index.html             # The whole page: inline CSS, no JavaScript
│   ├── README.md              # How to regenerate its screenshots and indicator list
│   ├── assets/                # Screenshots of the application
│   └── tools/                 # screenshots.sh, the headless Chromium driver and a demo balance sheet
├── .github/workflows/
│   ├── ci.yml                 # fmt, clippy, tests and a release build
│   ├── pages.yml              # Publishes site/ to GitHub Pages, only when started by hand
│   └── release.yml            # Linux and Windows binaries on version tags
├── README.md                  # Italian README
├── README.en.md               # English README
├── CHANGELOG.md               # Release history
└── LICENSE                    # MIT
```

## Key components

*   **`src/main.rs`** only binds the listener on the constant `BIND_ADDRESS` (`127.0.0.1:5001`) and serves the router. If the port is taken it prints a message and exits with status 1.
*   **`src/lib.rs`** exposes `build_router()`. It holds the handlers and the Askama template structs, and serves the stylesheet, the script and the vendored Bootstrap files, which are embedded with `include_str!` and `include_bytes!`. It also adds the security headers to every response: the Content Security Policy forbids inline scripts and styles, so new page code belongs in `static/js/app.js` and `static/css/custom.css`. Because the router is a library function, the tests in `tests/http_flow.rs` call it directly.
*   **`src/app_logic/positions.rs`** is the single source of the aggregates (current assets, fixed assets, equity, current and long-term liabilities and so on). The KPIs and the balance check use the same aggregates, so an amount cannot pass the check and be left out of the KPIs.
*   **`src/app_logic/calculator.rs`** computes the KPIs. A KPI whose denominator is zero is reported as "n.d.", and a KPI that has no meaning with equity at or below zero as "n.s."; neither is ever shown as 0 or infinity.
*   **`src/interpretations.rs`** loads the sourced reading notes from `docs/kpi/interpretation.json`, which is compiled into the executable. If the file is malformed or lacks a KPI, its tests fail.
*   **`src/app_logic/amounts.rs`** defines how an amount is read and shown; the full grammar is in the comment at the top of the file. Italian notation comes first: `1.234,56` and `1.234.567` are accepted, and a single dot followed by exactly three digits is a thousands separator (`1.234` is 1234), which the results page reports in one line above the results and lists after the summary. `1234.56` is still a decimal. An amount has at most two decimals, so `1,234`, `0.500` and `1234.567` are rejected. English notation, negatives in parentheses, exponents, `+`, currency symbols, letters, inner spaces or apostrophes, misplaced dots and amounts of 10^15 or more are rejected too, each with its own message.
*   **`src/app_logic/formulas.rs`** defines the aggregates that the printed formulas name, item by item. Its tests read the text shown to the user, add up the items it names and compare the result with the calculator, changing one field at a time: a text that no longer matches the calculation fails the build.
*   **`src/app_logic/validators.rs`** applies that reading to the form, reports each invalid field and finds form fields that are not balance-sheet positions.
*   **`docs/kpi/definitions.md`** is the reference for every formula. The code follows it; where the code makes a debatable choice, the "Decisioni" table says so and how to reverse it.
*   **`tests/golden/cases.json`** holds five invented balance sheets with the expected value of every KPI, worked out without reading the code. `docs/kpi/golden-cases.md` shows the same cases step by step.

## Request flow

1. `GET /` shows the KPI selection page.
2. `POST /input` reads the selection and redirects (303) to `GET /input` with the selected keys in the query string. An empty selection redirects back to `/` with a message. If the form also carries amounts (step 6) there is no redirect: the filled-in form is returned directly (200), or the selection page with a message (422) if no KPI is ticked.
3. `GET /input` shows the balance-sheet form, grouped as in art. 2424.
4. `POST /calculate` validates the form:
    *   valid data: the results page (200) with value, formula, warnings and the balance check;
    *   an invalid value: the form again (422) with an error summary, a message at each field and the typed values kept;
    *   an unknown field, a repeated position or no valid KPI: an error page (400).
5. `POST /edit` ("Modifica dati" on the results page) returns the form with the amounts as typed.
6. `POST /select` ("Cambia selezione KPI" on the results page, "Indietro" on the form) returns the selection page with the current KPIs ticked and the amounts in hidden fields.
7. `GET /calculate`, `GET /edit` and `GET /select` redirect to `/`.
8. Any other path returns the error page with status 404.
9. `GET /static/css/custom.css`, `GET /static/js/app.js` and `GET /static/vendor/...` serve the embedded files.

Amounts are confidential: they travel only in request bodies, never in an address. A request body that is too large (413) or not a form (415) gets the error page.
