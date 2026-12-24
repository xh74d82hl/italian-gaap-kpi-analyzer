# TODO — run 2026-12-24 (autonomous)

In-progress job: bring the analyzer to a verified, documented state. One checkbox per step.

- [ ] Rescue the uncommitted November working tree on `agents/rescue_local_changes` (exact rsync copy, commit, push)
- [ ] Green baseline: `cargo test`, `cargo clippy`, `cargo fmt --check` on the rescued tree
- [ ] Audit the 19 KPI formulas: independent derivation (law, OIC, literature) vs code extraction, then reconciliation
- [ ] Golden cases computed independently of the code, plus HTTP flow tests
- [ ] Review interpretation texts: source every threshold, mark sector dependence
- [ ] Extensions (only after the above): IT/EN UI, custom mappings, art. 2425 income statement KPIs, Altman private variants, XBRL / CSV / JSON import-export
- [ ] Interface: accessibility, mobile, print, clear errors, new screenshots
- [ ] CI for tests, clippy, fmt; fix release trigger, docs, links, changelog; drop tracked `.DS_Store`
- [ ] Static landing page in `site/` ready for GitHub Pages
- [ ] End-to-end run of the app with headless chromium by a fresh agent
