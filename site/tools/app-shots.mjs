// Drives the running app through select KPIs -> input -> results and saves
// the screenshots used by the landing page. Called by screenshots.sh.
//
//   node app-shots.mjs <base-url> <output-dir>

import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch } from './cdp.mjs';

const [baseUrl = 'http://127.0.0.1:5001', outDir = '.'] = process.argv.slice(2);
const here = dirname(fileURLToPath(import.meta.url));
const demo = JSON.parse(readFileSync(join(here, 'demo-balance.json'), 'utf8'));
const values = { ...demo.assets, ...demo.liabilities_equity };

const sum = (group) => Object.values(group).reduce((total, amount) => total + amount, 0);
if (sum(demo.assets) !== sum(demo.liabilities_equity)) {
  throw new Error('demo-balance.json does not balance');
}

const page = await launch();
try {
  // 1. KPI selection, everything ticked.
  await page.viewport(1024, 640, 'light');
  await page.goto(`${baseUrl}/`);
  const kpiCount = await page.eval(`(() => {
    const boxes = [...document.querySelectorAll('input[name="kpi_keys"]')];
    boxes.forEach((box) => { box.checked = true; });
    return boxes.length;
  })()`);
  if (!kpiCount) throw new Error('no KPI checkbox found: has the selection page changed?');
  await page.shot(join(outDir, 'app-1-selezione.png'));

  // 2. Input form, filled with the synthetic balance sheet.
  await page.evalAndWaitForLoad(`document.getElementById('kpi-form').submit()`);
  const missing = await page.eval(`(() => {
    const values = ${JSON.stringify(values)};
    const missing = [];
    for (const [position, amount] of Object.entries(values)) {
      const field = document.querySelector('input[name="pos_' + position + '"]');
      if (field) field.value = String(amount);
      else missing.push(position);
    }
    return missing;
  })()`);
  if (missing.length) throw new Error(`positions not in the form: ${missing.join(', ')}`);
  await page.shot(join(outDir, 'app-2-inserimento.png'));

  // 3. Results.
  await page.evalAndWaitForLoad(`document.getElementById('input-data-form').submit()`);
  const heading = await page.eval(`document.querySelector('h1')?.textContent || ''`);
  if (!/Risultati/.test(heading)) throw new Error(`unexpected page after submit: "${heading}"`);
  const balance = await page.eval(`document.querySelector('.alert')?.textContent.trim() || ''`);
  const results = await page.eval(`document.querySelectorAll('.kpi-result-card').length`);
  await page.shot(join(outDir, 'app-3-risultati.png'));

  console.log(`KPI selected: ${kpiCount}; result cards: ${results}`);
  console.log(balance.replace(/\s+/g, ' '));
} finally {
  await page.close();
}
