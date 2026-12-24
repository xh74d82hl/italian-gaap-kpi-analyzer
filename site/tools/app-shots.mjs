// Drives the running app through select KPIs -> input -> results, saves the
// screenshots used by the landing page and rewrites the indicator list in
// site/index.html (between the `kpi:list` markers) with the names the app
// shows. Called by screenshots.sh.
//
//   node app-shots.mjs <base-url> <output-dir>

import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch } from './cdp.mjs';

const [baseUrl = 'http://127.0.0.1:5001', outDir = '.'] = process.argv.slice(2);
const here = dirname(fileURLToPath(import.meta.url));
const demo = JSON.parse(readFileSync(join(here, 'demo-balance.json'), 'utf8'));
// Amounts as an Italian user types them: 180000 -> "180.000,00".
const italian = (amount) =>
  amount.toFixed(2).replace('.', ',').replace(/\B(?=(\d{3})+(?=,))/g, '.');
const values = Object.fromEntries(
  Object.entries({ ...demo.assets, ...demo.liabilities_equity }).map(([position, amount]) => [position, italian(amount)]),
);

const sum = (group) => Object.values(group).reduce((total, amount) => total + amount, 0);
if (sum(demo.assets) !== sum(demo.liabilities_equity)) {
  throw new Error('demo-balance.json does not balance');
}

// Capture settings. The landing page shows each screenshot at most
// SHOT_WIDTH CSS px wide, so the interface text stays readable on a phone;
// the files are saved at twice that density and linked full size.
const SHOT_WIDTH = 480;
const SHOT_HEIGHT = 600;
const SHOT_SCALE = 2;
// The hero image starts at the balance check and is never taller than this,
// whatever the results page looks like.
const HERO_MAX_HEIGHT = 340;

const page = await launch();
try {
  // 1. KPI selection, everything ticked.
  await page.viewport(SHOT_WIDTH, SHOT_HEIGHT, 'light', SHOT_SCALE);
  await page.goto(`${baseUrl}/`);
  const kpiCount = await page.eval(`(() => {
    const boxes = [...document.querySelectorAll('input[name="kpi_keys"]')];
    boxes.forEach((box) => { box.checked = true; });
    return boxes.length;
  })()`);
  if (!kpiCount) throw new Error('no KPI checkbox found: has the selection page changed?');
  await page.shot(join(outDir, 'app-1-selezione.png'));
  const groups = await page.eval(`[...document.querySelectorAll('.card')].map((card) => ({
    name: card.querySelector('.card-header')?.textContent.trim() || '',
    kpis: [...card.querySelectorAll('.form-check-label')].map((label) => label.textContent.trim()),
  })).filter((group) => group.name && group.kpis.length)`);
  const listed = groups.reduce((total, group) => total + group.kpis.length, 0);
  if (listed !== kpiCount) throw new Error(`found ${kpiCount} checkboxes but ${listed} labels in groups`);

  // 2. Input form, filled with the synthetic balance sheet.
  await page.evalAndWaitForLoad(`document.getElementById('kpi-form').submit()`);
  const missing = await page.eval(`(() => {
    const values = ${JSON.stringify(values)};
    const missing = [];
    for (const [position, amount] of Object.entries(values)) {
      const field = document.querySelector('input[name="pos_' + position + '"]');
      if (field) field.value = amount;
      else missing.push(position);
    }
    return missing;
  })()`);
  if (missing.length) throw new Error(`positions not in the form: ${missing.join(', ')}`);
  // Show amounts, not the introduction: start at the first group that has one.
  await page.eval(`(() => {
    const filled = [...document.querySelectorAll('input[name^="pos_"]')].find((field) => field.value);
    (filled.closest('fieldset') || filled).scrollIntoView({ behavior: 'instant', block: 'start' });
  })()`);
  await page.shot(join(outDir, 'app-2-inserimento.png'));

  // 3. Results.
  await page.evalAndWaitForLoad(`document.getElementById('input-data-form').submit()`);
  const heading = await page.eval(`document.querySelector('h1')?.textContent || ''`);
  if (!/Risultati/.test(heading)) throw new Error(`unexpected page after submit: "${heading}"`);
  const balance = await page.eval(`document.querySelector('.alert')?.textContent.trim() || ''`);
  const results = await page.eval(`document.querySelectorAll('.kpi-result-card').length`);
  await page.shot(join(outDir, 'app-3-risultati.png'));
  // Hero image: the balance check and what follows it, up to HERO_MAX_HEIGHT.
  // The buttons above it are removed: capturing beyond the viewport shifts the page a
  // little, and their lower edge would end up in the image.
  await page.eval(`document.querySelector('button[form="edit-data-form"]')?.parentElement.remove()`);
  const area = await page.eval(`(() => {
    const top = document.querySelector('.alert')?.getBoundingClientRect().top;
    const cards = document.querySelectorAll('.kpi-result-card');
    const last = cards[Math.min(1, cards.length - 1)]?.getBoundingClientRect().bottom;
    return top === undefined || last === undefined ? null : { top: top + scrollY, bottom: last + scrollY };
  })()`);
  if (!area) throw new Error('balance check or result cards not found: has the results page changed?');
  const heroTop = Math.max(0, Math.floor(area.top) - 16);
  const heroHeight = Math.min(Math.ceil(area.bottom) + 16 - heroTop, HERO_MAX_HEIGHT);
  await page.shot(join(outDir, 'app-0-sintesi.png'), {
    clip: { x: 0, y: heroTop, width: SHOT_WIDTH, height: heroHeight },
  });

  if (results !== kpiCount) throw new Error(`${kpiCount} KPI selected but ${results} result cards`);
  if (!/Il bilancio quadra\./.test(balance)) throw new Error(`the demo balance sheet is not reported as balanced: "${balance}"`);

  // Indicator list on the landing page, copied from the selection screen.
  const escapeHtml = (text) =>
    text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  const pagePath = join(here, '..', 'index.html');
  const start = '<!-- kpi:list:start -->';
  const end = '<!-- kpi:list:end -->';
  let html = readFileSync(pagePath, 'utf8');
  const from = html.indexOf(start);
  const to = html.indexOf(end);
  if (from === -1 || to === -1 || to < from) throw new Error(`kpi:list markers not found in ${pagePath}`);
  const list = [
    '',
    `      <p class="intro">${kpiCount} indicatori in ${groups.length} gruppi, calcolati dalle voci dello stato patrimoniale. Nomi e gruppi sono copiati dall'applicazione in esecuzione, insieme alle schermate.</p>`,
    '      <p class="intro caution"><strong>Prima di citarne uno:</strong> per molti indici esistono più definizioni. Accanto a ogni risultato il programma mostra la formula che ha applicato: controlla che sia quella che ti serve.</p>',
    '      <ul class="groups">',
    ...groups.flatMap((group) => [
      '        <li class="group">',
      `          <h3>${escapeHtml(group.name)} <span class="count">${group.kpis.length}</span></h3>`,
      '          <ul>',
      ...group.kpis.map((name) => `            <li>${escapeHtml(name)}</li>`),
      '          </ul>',
      '        </li>',
    ]),
    '      </ul>',
    '      ',
  ].join('\n');
  html = html.slice(0, from + start.length) + list + html.slice(to);
  // Keep the size hints of the images in step with the files just written.
  const sizes = {
    'app-0-sintesi.png': [SHOT_WIDTH, heroHeight],
    'app-1-selezione.png': [SHOT_WIDTH, SHOT_HEIGHT],
    'app-2-inserimento.png': [SHOT_WIDTH, SHOT_HEIGHT],
    'app-3-risultati.png': [SHOT_WIDTH, SHOT_HEIGHT],
  };
  for (const [file, [width, height]] of Object.entries(sizes)) {
    const tag = new RegExp(`(<img src="assets/${file}" )width="\\d+" height="\\d+"`, 'g');
    if (!tag.test(html)) throw new Error(`no <img> for ${file} in ${pagePath}`);
    html = html.replace(tag, `$1width="${width}" height="${height}"`);
  }
  writeFileSync(pagePath, html);

  console.log(`KPI selected: ${kpiCount} in ${groups.length} groups; result cards: ${results}`);
  console.log(balance.replace(/\s+/g, ' '));
} finally {
  await page.close();
}
