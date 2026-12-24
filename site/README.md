# Landing page

`index.html` is the whole page: inline CSS, no JavaScript, no external fonts,
scripts or trackers. The images in `assets/` are real screenshots of the app.
`.github/workflows/pages.yml` publishes this folder to GitHub Pages; it runs
only when started by hand (see the comment at the top of that file).

## Regenerating the screenshots and the indicator list

One command, from the repository root:

```sh
site/tools/screenshots.sh
```

What it does:

1. `cargo build`, then starts the app and waits up to 30 seconds for it to
   answer. The app always listens on `http://127.0.0.1:5001` (the constant
   `BIND_ADDRESS` in `src/main.rs`), so that port must be free: if something
   already answers there, the script stops and says so.
2. Drives headless Chromium through select KPIs → input → results, filling the
   form with the synthetic balance sheet in `tools/demo-balance.json` (an
   invented company; assets and liabilities + equity both total 13,470,000).
   Amounts are typed in Italian notation with two decimals (`180.000,00`).
3. Writes `assets/app-1-selezione.png`, `app-2-inserimento.png` and
   `app-3-risultati.png` (a 480×600 window saved at double density, so
   960×1200 pixels) and `app-0-sintesi.png`, used in the hero: the results page
   from the balance check down, at most 340 px tall. The window is narrow on purpose: the
   page shows the images at most 480 px wide, so the interface text stays
   readable on a phone. The settings are the `SHOT_*` constants at the top of
   `tools/app-shots.mjs`.
4. Rewrites the indicator list in `index.html`, between the `kpi:list`
   markers, with the group and indicator names shown by the app, and updates
   the `width`/`height` of the four `<img>` tags.
5. Stops the app it started, also when a step fails, so port 5001 is free
   again.

It fails, without touching `index.html`, if the selection page has no
checkboxes, a position of the demo balance sheet is missing from the form, the
number of result cards differs from the number of selected indicators, or the
demo balance sheet is not reported as balanced.

The build step touches `src/main.rs` and `src/lib.rs` first. When several checkouts share one
`CARGO_TARGET_DIR`, cargo can otherwise report "Finished" and leave in place a
binary built from another checkout, and the screenshots would show that one.
With `KPI_BIN` or `KPI_URL` nothing is built: the screenshots show whatever
that binary or server is.

Variants:

```sh
# the app is already running on its fixed address
KPI_URL=http://127.0.0.1:5001 site/tools/screenshots.sh

# use an existing binary instead of building
KPI_BIN=path/to/italian-gaap-kpi-analyzer site/tools/screenshots.sh
```

Requirements: cargo, Node 22 or later and Chromium (`CHROMIUM=/path/to/binary`
if it is not `chromium-browser`). No network access is needed once cargo has the
dependencies: the app serves its own styles and icons.

After running it, check the alt texts and captions in `index.html` against the
new screenshots: they describe the screens in words and are not generated.
