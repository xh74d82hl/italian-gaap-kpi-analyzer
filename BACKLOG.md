# BACKLOG

Parked work, decisions and closed history. One line per item.

## Parked

- Release: the source shows `0.5.0-dev`; choose the number, tag it, then update the landing page and READMEs, which say the published binaries have the old formulas.
- Repository description on GitHub still says "Flask"; the app is Rust.
- Input page shows every position, not only those the chosen ratios need, because the balance check needs them all. Reverse: see the comment on `input_page_shows_every_position_whatever_the_selection` in `tests/http_flow.rs`.
- Abbreviated and micro statements (art. 2435-bis, 2435-ter): no dedicated mode; some ratios are approximate or "n.d.".
- Printed results carry neither the company name nor the year: add two optional fields that are printed and not stored.
- Form fields show the app's own position numbers ("Pos. 44"), formulas show the art. 2424 codes ("C.II.5-ter"): show both in the form.
- Extensions not started: Italian/English interface, custom mappings, income-statement ratios (art. 2425), net debt and debt service, Altman variants, XBRL / CSV / JSON.
- Other accounting standards (IFRS, US GAAP): not started.
- Host header is not checked: low risk while the app stores nothing; revisit if it ever saves data.
- Not tested: screen readers, a real phone, Firefox, Safari, a real paste from Excel or a PDF.

## 2026-12-25

- Linked the project website in both READMEs and narrowed the landing download note to say only the 0.4.0 binaries are old, since the source is current. Rejected: keeping the stale note about the cloned source.

## 2026-12-24

- Rescued the uncommitted November work as it was, in its own commits. Rejected: rewriting it before saving it.
- 19 ratios redefined from sources, with five balance sheets calculated outside the code; 13 defects found, all handled. Rejected: keeping names that did not match what was calculated.
- KPI 18 and 19 use D + E and new names. Rejected: `D - C.IV` and `D / PN`, which the old names suggested.
- Quick ratio leaves accrued income out, so 3 of 95 reference values differ and one test is ignored. Rejected: including it.
- Reading notes sourced for every ratio; three show the CNDCEC 2019 sector table as history. Rejected: the old ranges, which had no source.
- Amounts read in Italian notation, at most two decimals, `1.234` = 1234 with a notice. Rejected: guessing between Italian and English silently.
- Printed formulas compared with the engine for all 19 ratios (two were wrong, one incomplete) and pinned by a test that recomputes from the text. Rejected: checking only the two reported.
- Amounts survive every page change and never appear in a URL; Bootstrap served locally; CSP without inline scripts.
- CI on pull requests, release only on version tags, READMEs, changelog and landing page rewritten to match the code.
