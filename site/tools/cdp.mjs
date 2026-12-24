// Minimal Chrome DevTools Protocol driver. Zero dependencies: needs Node 22+
// (global WebSocket and fetch) and a Chromium binary.
//
//   const page = await launch();
//   await page.viewport(1280, 800, 'light');
//   await page.goto('http://127.0.0.1:5001/');
//   await page.shot('out.png');
//   await page.close();

import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export async function launch({ bin = process.env.CHROMIUM || 'chromium-browser' } = {}) {
  const profile = mkdtempSync(join(tmpdir(), 'cdp-profile-'));
  const child = spawn(
    bin,
    [
      '--headless=new',
      '--no-sandbox',
      '--disable-gpu',
      '--hide-scrollbars',
      '--remote-debugging-port=0',
      '--remote-allow-origins=*',
      `--user-data-dir=${profile}`,
      'about:blank',
    ],
    { stdio: ['ignore', 'ignore', 'pipe'] },
  );

  const browserUrl = await new Promise((resolve, reject) => {
    let log = '';
    const timer = setTimeout(() => reject(new Error(`chromium did not start:\n${log}`)), 30000);
    child.stderr.on('data', (chunk) => {
      log += chunk;
      const match = log.match(/DevTools listening on (ws:\/\/\S+)/);
      if (match) {
        clearTimeout(timer);
        resolve(match[1]);
      }
    });
    child.on('exit', (code) => reject(new Error(`chromium exited with ${code}:\n${log}`)));
  });

  const port = new URL(browserUrl).port;
  const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  const target = targets.find((entry) => entry.type === 'page');
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = () => reject(new Error('cannot connect to the page target'));
  });

  let nextId = 0;
  const pending = new Map();
  const listeners = new Set();
  socket.onmessage = (event) => {
    const message = JSON.parse(event.data);
    if (message.id && pending.has(message.id)) {
      const { resolve, reject } = pending.get(message.id);
      pending.delete(message.id);
      if (message.error) reject(new Error(message.error.message));
      else resolve(message.result);
    } else if (message.method) {
      for (const listener of [...listeners]) listener(message);
    }
  };

  const send = (method, params = {}) =>
    new Promise((resolve, reject) => {
      const id = ++nextId;
      pending.set(id, { resolve, reject });
      socket.send(JSON.stringify({ id, method, params }));
    });

  const waitFor = (method, ms = 30000) =>
    new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        listeners.delete(listener);
        reject(new Error(`timeout waiting for ${method}`));
      }, ms);
      const listener = (message) => {
        if (message.method !== method) return;
        clearTimeout(timer);
        listeners.delete(listener);
        resolve(message.params);
      };
      listeners.add(listener);
    });

  const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

  await send('Page.enable');
  await send('Runtime.enable');

  const page = {
    send,

    /** Set the window size (CSS px), the emulated prefers-color-scheme and the pixel density. */
    async viewport(width, height, scheme = 'light', scale = 1) {
      await send('Emulation.setDeviceMetricsOverride', {
        width,
        height,
        deviceScaleFactor: scale,
        mobile: false,
      });
      await send('Emulation.setEmulatedMedia', {
        features: [{ name: 'prefers-color-scheme', value: scheme }],
      });
    },

    async goto(url) {
      const loaded = waitFor('Page.loadEventFired');
      await send('Page.navigate', { url });
      await loaded;
      await pause(300);
    },

    /** Evaluate an expression in the page and return its JSON value. */
    async eval(expression) {
      const { result, exceptionDetails } = await send('Runtime.evaluate', {
        expression,
        awaitPromise: true,
        returnByValue: true,
      });
      if (exceptionDetails) {
        throw new Error(exceptionDetails.exception?.description || exceptionDetails.text);
      }
      return result.value;
    },

    /** Evaluate an expression that triggers a navigation and wait for the new page. */
    async evalAndWaitForLoad(expression) {
      const loaded = waitFor('Page.loadEventFired');
      await page.eval(expression);
      await loaded;
      await pause(300);
    },

    /**
     * Save a PNG. `full: true` captures the whole document, not only the
     * window; `clip: { x, y, width, height }` (CSS px) captures one area.
     */
    async shot(path, { full = false, clip = null } = {}) {
      const params = { format: 'png' };
      if (clip) {
        params.captureBeyondViewport = true;
        params.clip = { ...clip, scale: 1 };
      }
      if (full) {
        const { cssContentSize } = await send('Page.getLayoutMetrics');
        params.captureBeyondViewport = true;
        params.clip = {
          x: 0,
          y: 0,
          width: Math.ceil(cssContentSize.width),
          height: Math.ceil(cssContentSize.height),
          scale: 1,
        };
      }
      const { data } = await send('Page.captureScreenshot', params);
      writeFileSync(path, Buffer.from(data, 'base64'));
    },

    async close() {
      try {
        await send('Browser.close');
      } catch {
        // the socket may already be gone
      }
      child.kill();
      await pause(200);
      rmSync(profile, { recursive: true, force: true });
    },
  };

  return page;
}
