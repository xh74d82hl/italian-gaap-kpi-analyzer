# Contributing

Suggestions, bug reports and pull requests are welcome. The project is maintained by its original author.

## Reporting a bug or proposing a change

*   Open an issue on the [GitHub Issues page](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/issues).
*   For a bug, give the steps to reproduce it, what you expected and what happened. If it is about a result, include the amounts you typed (invented figures only, never a real company's) and the KPI.
*   If you think a formula is wrong, quote the definition in [kpi/definitions.md](./kpi/definitions.md) and the source you are comparing it with.
*   For a larger change, open an issue before writing code.

## Development setup

Install a stable Rust toolchain with [rustup](https://rustup.rs), clone the repository and start the application:

```bash
cargo run
```

See [Installation](./01_installation.md) and [Building from source](./02_building_from_source.md).

## Commits

Use `type(scope): summary`: imperative, lowercase, no trailing period. The types are `feat`, `fix`, `docs` and `chore`. Examples:

```
fix(calculator): keep deferred tax assets out of the quick ratio
docs(kpi): add the source for the equity multiplier
```

Keep each commit to one change.

## Before opening a pull request

Run the checks CI runs:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release
```

`cargo fmt --all` without `--check` applies the formatting. Clippy warnings fail the build.

Add an entry under "Unreleased" in [CHANGELOG.md](../CHANGELOG.md) for anything a user would notice.

## Adding or changing a KPI

A KPI is accepted only with a sourced definition, a reference case worked out independently of the code and a test. In this order:

1.  **Definition.** Add a section to [kpi/definitions.md](./kpi/definitions.md): name, formula on the position codes, sources, the alternatives you considered, and what happens when equity is at or below zero or the denominator is zero. Do not add a threshold or a rule of thumb without a source.
2.  **Golden case.** Work the expected values out by hand or with a separate script, without running the application, for the five cases in `tests/golden/cases.json`. Add them there and show the steps in [kpi/golden-cases.md](./kpi/golden-cases.md).
3.  **Code.**
    *   `src/app_logic/positions.rs`: reuse the existing aggregates; add one only if the definition needs it.
    *   `src/app_logic/kpi_config.rs`: key, name, category, description and formula text. The text may only name aggregates defined in `src/app_logic/formulas.rs` or balance-sheet items: a test recomputes the KPI from it.
    *   `src/app_logic/kpi_requirements_logic.rs`: the positions the KPI needs.
    *   `src/app_logic/calculator.rs`: the formula, with "n.d." for a zero denominator and "n.s." where the KPI has no meaning.
4.  **Tests.** A unit test next to the formula, the golden comparison in `src/app_logic/golden_tests.rs`, and the HTTP tests in `tests/http_flow.rs` that count or list the KPIs.
5.  **Documentation.** Update both READMEs and the changelog. If the change alters the result of an existing KPI, say so in the "Changed" section.

If a test has to be ignored because a question is open, give the `#[ignore]` attribute a reason that states the question.

## Templates and static files

Templates are compiled by Askama and static files are embedded in the executable, so a change shows up only after a rebuild. Pages must not load anything from another host: a test fails if they do. Keep every input labelled and inside a `fieldset`, and do not convey a state by colour alone; tests check these too.
