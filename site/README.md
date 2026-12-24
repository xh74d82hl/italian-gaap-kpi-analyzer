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

1. `cargo build`, then starts the app. The app always listens on
   `http://127.0.0.1:5001` (the constant `BIND_ADDRESS` in `src/main.rs`), so
   that port must be free.
2. Drives headless Chromium through select KPIs → input → results, filling the
   form with the synthetic balance sheet in `tools/demo-balance.json` (an
   invented company; assets and liabilities + equity both total 13,470,000).
3. Writes `assets/app-1-selezione.png`, `app-2-inserimento.png` and
   `app-3-risultati.png` (1024×640).
4. Rewrites the indicator list in `index.html`, between the `kpi:list`
   markers, with the group and indicator names shown by the app.
5. Stops the app.

It fails, without touching `index.html`, if the selection page has no
checkboxes, a position of the demo balance sheet is missing from the form, the
number of result cards differs from the number of selected indicators, or the
demo balance sheet is not reported as balanced.

Variants:

```sh
# the app is already running on its fixed address
KPI_URL=http://127.0.0.1:5001 site/tools/screenshots.sh

# use an existing binary instead of building
KPI_BIN=path/to/italian-gaap-kpi-analyzer site/tools/screenshots.sh
```

Requirements: cargo, Node 22 or later, Chromium (`CHROMIUM=/path/to/binary` if
it is not `chromium-browser`) and network access, because the app pages load
Bootstrap from a CDN.

After running it, check the alt texts and captions in `index.html` against the
new screenshots: they describe the screens in words and are not generated.
