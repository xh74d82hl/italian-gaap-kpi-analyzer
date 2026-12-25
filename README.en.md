# italian-gaap-kpi-analyzer — balance-sheet ratios from the Italian statutory format (art. 2424 of the Civil Code)

Versione italiana: [README.md](./README.md)

**Project website** (in Italian): <https://xh74d82hl.github.io/italian-gaap-kpi-analyzer/>

![License](https://img.shields.io/github/license/xh74d82hl/italian-gaap-kpi-analyzer)
![Rust edition](https://img.shields.io/badge/rust-2021%20edition-orange)
![Axum](https://img.shields.io/badge/axum-0.7-blue)

A local web application, written in Rust (Axum + Askama), that computes 19 balance-sheet ratios from the line items of the Italian statutory balance sheet (art. 2424 of the Italian Civil Code).

## Contents

- [What it is and who it is for](#what-it-is-and-who-it-is-for)
- [Limits and known issues](#limits-and-known-issues)
- [What it computes](#what-it-computes)
- [Screenshots](#screenshots)
- [Install and run](#install-and-run)
- [How to use it](#how-to-use-it)
- [Privacy](#privacy)
- [Tests](#tests)
- [Documentation](#documentation)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Licence](#licence)

## What it is and who it is for

You pick the ratios, type in the balance-sheet items and get, for each ratio, its value, the formula applied with the balance-sheet items it is made of, and any warnings. It is meant for people who read Italian financial statements drawn up in the ordinary (full) format: accountants, auditors, analysts, students, business owners.

It is a calculator, not an opinion on the company: it gives no scores and applies no thresholds that lack a source.

## Limits and known issues

**Check a formula before you quote its result.** Every ratio has several definitions in the literature and in practice: the one applied here, with its sources and the alternatives that were set aside, is in [docs/kpi/definitions.md](./docs/kpi/definitions.md) (in Italian).

- **Balance sheet only.** No ratio uses the income statement (art. 2425): no ROE, ROI, EBITDA, net financial position or DSCR.
- **Abbreviated (art. 2435-bis) and micro (art. 2435-ter) statements are not fully supported.** There is no dedicated mode; some ratios come out approximate or as "n.d.". The cases are listed at the end of [docs/kpi/definitions.md](./docs/kpi/definitions.md).
- **Quick ratio.** Accrued income and prepayments stay out of the numerator, by a documented choice. Three of the 95 reference values (the golden cases) use the opposite reading and are not reproduced: an ignored test keeps the question open.
- **Reversible choices.** Some classifications (provisions and employee severance treated as due entirely after 12 months, the treatment of receivables from shareholders, the numerator of the "payables and accruals" ratios) are reasoned but debatable: they are listed in the "Decisioni" table of [docs/kpi/definitions.md](./docs/kpi/definitions.md), each with the way to reverse it.
- **The version 0.4.0 binaries contain the old formulas.** The names and results of several ratios changed after that version (see [CHANGELOG.md](./CHANGELOG.md)). To get the formulas described here, build from source.
- **The input page shows every item** of the format, not only the ones the selected ratios need.
- **Careful when pasting amounts with a dot: `1.234` means 1234 here.** A single dot followed by exactly three digits is read as a thousands separator; version 0.4.0 read it as a decimal (just over one). The results page says so at the top and lists, after the summary, every amount read this way. The opposite form, `1,234`, is ambiguous and is rejected. The full rules are in [How to use it](#how-to-use-it).
- **Fixed address.** The server always listens on `127.0.0.1:5001`; changing it means rebuilding.
- **The interface is in Italian only.**
- **Nothing is saved.** Data is not kept between sessions and there is no file import or export. The "Stampa PDF" button opens the browser's print dialog.

## What it computes

Nineteen ratios, all from the balance sheet reclassified by liquidity and maturity:

- **Liquidity:** current ratio, quick ratio, cash ratio, net working capital and its share of total assets.
- **Debt:** total debt to equity, debt to total assets, equity multiplier, financial debt due after 12 months to equity, the two "payables and accruals" ratios (excluding provisions and employee severance) to equity and to total assets, tax and social-security payables to assets.
- **Structure and coverage:** asset rigidity and elasticity, fixed-asset coverage, non-current asset coverage, tangible net worth, share of intangible assets and of financial assets.

Definitions, formulas on the item codes and sources: [docs/kpi/definitions.md](./docs/kpi/definitions.md). Five invented balance sheets worked out step by step, independently of the code: [docs/kpi/golden-cases.md](./docs/kpi/golden-cases.md).

Also:

- **Balance check** to the cent (assets = liabilities and equity) on the same totals the ratios use.
- **Explicit states:** "n.s." (not meaningful) when equity is negative or zero, "n.d." (cannot be determined) when the denominator is zero. Never zero or infinity in place of a value that does not exist.
- **Warnings** on negative values and on the sign of the negative reserve for treasury shares, which is normalised.
- **Sourced reading notes:** the texts in [docs/kpi/interpretation.md](./docs/kpi/interpretation.md) are shown on the results page, in the "Come leggerlo" section of each ratio. Three ratios carry a historical sector reference (CNDCEC 2019); the other sixteen have no threshold at all.

## Screenshots

At 1280 px and 390 px wide.

### Selecting the ratios

![Selection page: the ratios grouped by category, each with a checkbox and a description](demo-screenshots/select-kpi-1280.png)

![The same selection page at 390 px](demo-screenshots/select-kpi-390.png)

### Entering the data

![Input page: the balance-sheet items grouped as in art. 2424](demo-screenshots/input-data-1280.png)

![The same input page at 390 px](demo-screenshots/input-data-390.png)

### Input errors

![Input page with the error summary at the top and a message next to each invalid field](demo-screenshots/input-errors-1280.png)

![The same input errors at 390 px](demo-screenshots/input-errors-390.png)

### Results

![Results page: value, formula and warnings for each ratio, with the outcome of the balance check](demo-screenshots/results-1280.png)

![The same results page at 390 px](demo-screenshots/results-390.png)

![Results at 390 px with ratios in the "n.s." and "n.d." states](demo-screenshots/results-states-390.png)

## Install and run

### From source (recommended)

You need [Git](https://git-scm.com/) and a stable Rust toolchain installed with [rustup](https://rustup.rs).

```bash
git clone https://github.com/xh74d82hl/italian-gaap-kpi-analyzer.git
cd italian-gaap-kpi-analyzer
cargo run --release
```

When `Server running on http://127.0.0.1:5001` appears, open that address in your browser. If port 5001 is taken, the program says so and exits with status 1.

To get just the executable:

```bash
cargo build --release
./target/release/italian-gaap-kpi-analyzer
```

The executable is self-contained: templates, stylesheets, Bootstrap and the icons are compiled into it, so it can be copied and started from any folder.

### Pre-built binaries (version 0.4.0, old formulas)

The [Releases page](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/releases) has the 0.4.0 binaries for Linux and Windows (not macOS). **They contain the formulas and the interface from before the revision this README describes**: use them only knowing that the names and results of several ratios differ. Details in [docs/01_installation.md](./docs/01_installation.md).

## How to use it

1. Open `http://127.0.0.1:5001` and pick the ratios.
2. Enter the balance-sheet items. A field left empty counts as zero in the sums; the exception is the tax and social-security payables ratio, which is "n.d." when none of its fields is filled in.
   Amounts are typed in Italian notation:
   - `1234,56`, `1.234,56` and `1.234.567` are read as an Italian reader expects;
   - `1.234` (a single dot followed by exactly three digits) means 1234 and is reported on the results page;
   - `1234.56` is still a decimal: the dot cannot be a thousands separator there;
   - at most two decimals: `1,234`, `150,000`, `0.500` and `1234.567` are rejected, with the right way to write them;
   - a negative amount takes a minus sign in front (`-1.234,56`), not parentheses;
   - also rejected: English notation (`1,234.56`), more than one comma, misplaced dots (`1.23.456`), exponent notation (`1e5`), a `+` sign, currency symbols, letters, spaces and apostrophes inside the number, and amounts of 10<sup>15</sup> euro or more.
3. If a value is not valid, the page comes back with an error summary at the top, a message next to each field and the values you already typed.
4. Read the results: value, formula, warnings and balance check.
5. To correct an amount use "Modifica dati", to compute other ratios "Cambia selezione KPI": either way the amounts stay as you typed them. "Nuova analisi" starts from scratch.
6. To keep the result use "Stampa PDF": it opens the browser's print dialog, with a dedicated print stylesheet.

## Privacy

The server listens only on `127.0.0.1`, that is, on your own computer. The pages load nothing from third parties: Bootstrap and the icons are inside the executable. The data you enter is neither written to disk nor sent anywhere else. Amounts never appear in a page address, so they do not end up in the browser history, and the browser is told not to cache the pages.

## Tests

```bash
cargo test
```

The suite includes:

- a test that recomputes every ratio from the formula printed on the page and compares it with the program's result, so text and calculation cannot drift apart (`src/app_logic/formulas.rs`);
- unit tests on the formulas, the balance check, how amounts are read, the validators and the items each ratio requires;
- "golden" tests: the five balance sheets of [docs/kpi/golden-cases.md](./docs/kpi/golden-cases.md), worked out without reading the code, compared with the program's results (`tests/golden/cases.json`);
- property tests: accounting identities and invariants checked on generated balance sheets (`src/app_logic/property_tests.rs`);
- HTTP flow tests run in memory, without opening a port (`tests/http_flow.rs`): pages, status codes, error messages, typed values kept, no third-party requests.

One test is ignored on purpose and documents an open question: the quick-ratio numerator.

The checks CI runs on every pull request are:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release
```

## Documentation

- [docs/README.md](./docs/README.md): documentation index.
- [docs/kpi/definitions.md](./docs/kpi/definitions.md): definitions, sources and reversible decisions (in Italian).
- [docs/kpi/golden-cases.md](./docs/kpi/golden-cases.md): reference cases (in Italian).
- [CHANGELOG.md](./CHANGELOG.md): what changed since 0.4.0.

## Roadmap

Not done yet:

- Italian and English interface;
- custom item mappings;
- income-statement ratios (art. 2425);
- net financial position and debt-service ratios;
- Altman Z-score variants;
- XBRL, CSV and JSON import and export;
- a mode for abbreviated statements;
- other accounting standards (IFRS, for example).

## Contributing

Bug reports and proposals: [GitHub Issues](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/issues). Contribution rules, including how to add a ratio: [docs/04_contributing.md](./docs/04_contributing.md).

## Licence

MIT: see [LICENSE](./LICENSE). Bootstrap and Bootstrap Icons, included under `static/vendor/`, come with their own MIT licences, in their folders.
