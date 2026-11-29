#!/usr/bin/env node
// Loads every laboratory in a built book in a real headless Chromium and
// checks that it starts, steps, responds to its controls and logs no errors.
//
//   node tools/labcheck/labcheck.mjs [--site target/book] [--out target/labcheck] [--only <page-substring>]
//
// Needs Node 22+ and a Chromium binary: set CHROME, or install one with
// `npx playwright install chromium-headless-shell`. No npm packages are used.

import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { extname, join, relative, resolve, sep } from 'node:path';

const args = process.argv.slice(2);
const option = (name, fallback) => {
  const index = args.indexOf(`--${name}`);
  return index >= 0 ? args[index + 1] : fallback;
};
const site = resolve(option('site', 'target/book'));
const out = resolve(option('out', 'target/labcheck'));
const only = option('only', '');

function findChrome() {
  if (process.env.CHROME) return process.env.CHROME;
  const cache = join(homedir(), '.cache', 'ms-playwright');
  if (existsSync(cache)) {
    for (const entry of readdirSync(cache).sort().reverse()) {
      for (const candidate of [
        join(cache, entry, 'chrome-headless-shell-linux64', 'chrome-headless-shell'),
        join(cache, entry, 'chrome-linux', 'chrome'),
      ]) if (existsSync(candidate)) return candidate;
    }
  }
  for (const candidate of ['/usr/bin/chromium', '/usr/bin/chromium-browser', '/usr/bin/google-chrome']) {
    if (existsSync(candidate)) return candidate;
  }
  throw new Error('No Chromium found. Set CHROME to a Chromium or Chrome binary.');
}

const TYPES = {
  '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css',
  '.wasm': 'application/wasm', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png',
  '.woff2': 'font/woff2', '.woff': 'font/woff', '.ttf': 'font/ttf',
};

function serve(root) {
  const server = createServer((request, response) => {
    const path = resolve(join(root, decodeURIComponent(new URL(request.url, 'http://x').pathname)));
    const file = existsSync(path) && statSync(path).isDirectory() ? join(path, 'index.html') : path;
    if (!(file === root || file.startsWith(root + sep)) || !existsSync(file)) {
      response.writeHead(404).end('not found');
      return;
    }
    response.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream' });
    response.end(readFileSync(file));
  });
  return new Promise((done) => server.listen(0, '127.0.0.1', () => done(server)));
}

function pagesWithLabs(root) {
  const pages = [];
  const walk = (dir) => {
    for (const entry of readdirSync(dir)) {
      const path = join(dir, entry);
      if (statSync(path).isDirectory()) walk(path);
      else if (entry.endsWith('.html') && entry !== 'print.html' && readFileSync(path, 'utf8').includes('<kenoma-lab')) {
        pages.push(relative(root, path).split(sep).join('/'));
      }
    }
  };
  walk(root);
  return pages.sort().filter((page) => page.includes(only));
}

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

function connect(url) {
  return new Promise((done, fail) => {
    const socket = new WebSocket(url);
    let next = 0;
    const waiting = new Map();
    const events = [];
    socket.onerror = fail;
    socket.onopen = () => done({
      events,
      send(method, params = {}, sessionId) {
        const id = ++next;
        socket.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }));
        return new Promise((ok, bad) => waiting.set(id, { ok, bad }));
      },
      close: () => socket.close(),
    });
    socket.onmessage = (message) => {
      const data = JSON.parse(message.data);
      const pending = data.id && waiting.get(data.id);
      if (!pending) { events.push(data); return; }
      waiting.delete(data.id);
      if (data.error) pending.bad(new Error(data.error.message)); else pending.ok(data.result);
    };
  });
}

// Runs inside the page: exercises every lab and reports what happened.
const EXERCISE = `(async () => {
  const wait = (ms) => new Promise((done) => setTimeout(done, ms));
  const results = [];
  for (const lab of document.querySelectorAll('kenoma-lab')) {
    const name = lab.getAttribute('name');
    const problems = [];
    lab.scrollIntoView({ block: 'center' });
    for (let i = 0; i < 100 && !lab.dataset.ready; i++) await wait(100);
    if (lab.dataset.ready !== 'true') {
      results.push({ name, problems: ['did not start: ' + (lab.textContent || '').trim().slice(0, 200)] });
      continue;
    }
    const button = (text) => [...lab.querySelectorAll('button')].find((b) => b.textContent === text);
    const clock = () => lab.querySelector('.klab-time')?.textContent ?? '';
    const readouts = () => [...lab.querySelectorAll('.klab-readouts dd')].map((d) => d.textContent);
    if (!lab.querySelector('.klab-view canvas')) problems.push('no 3D canvas');
    const before = clock();
    for (let i = 0; i < 10; i++) button('Step')?.click();
    await wait(50);
    if (clock() === before) problems.push('Step did not advance time');
    if (readouts().some((text) => text.includes('—') || text.includes('NaN'))) problems.push('a readout is not a number');
    for (const input of lab.querySelectorAll('.klab-controls input[type=range]')) {
      for (const value of [input.max, input.min, input.defaultValue]) {
        input.value = value;
        input.dispatchEvent(new Event('input', { bubbles: true }));
        for (let i = 0; i < 3; i++) button('Step')?.click();
      }
    }
    for (const select of lab.querySelectorAll('.klab-controls select')) {
      for (const choice of [...select.options].map((o) => o.value)) {
        select.value = choice;
        select.dispatchEvent(new Event('change', { bubbles: true }));
        for (let i = 0; i < 3; i++) button('Step')?.click();
      }
      select.selectedIndex = 0;
      select.dispatchEvent(new Event('change', { bubbles: true }));
    }
    button('Reset')?.click();
    for (let i = 0; i < 20; i++) button('Step')?.click();
    await wait(150);
    const notice = lab.querySelector('.klab-notice')?.textContent ?? '';
    if (/could not|error|panic/i.test(notice)) problems.push('notice: ' + notice);
    const plots = lab.querySelectorAll('figure canvas').length;
    const box = lab.getBoundingClientRect();
    results.push({ name, problems, plots, clock: clock(), notice,
      clip: { x: box.left + scrollX, y: box.top + scrollY, width: box.width, height: box.height, scale: 1 } });
  }
  return results;
})()`;

const chrome = spawn(findChrome(), [
  '--remote-debugging-port=0', `--user-data-dir=${join(out, '.profile')}`, '--no-first-run', '--hide-scrollbars',
  '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist',
  '--window-size=1300,1000',
  // GitHub's Ubuntu 24.04 runners forbid the unprivileged user namespaces
  // Chromium's sandbox needs; the runner is a throwaway VM serving our own site.
  ...(process.env.CI === 'true' ? ['--no-sandbox'] : []),
  'about:blank',
], { stdio: ['ignore', 'ignore', 'pipe'] });

let failures = 0;
const report = [];
const server = await serve(site);
try {
  mkdirSync(out, { recursive: true });
  const endpoint = await new Promise((done, fail) => {
    let text = '';
    chrome.stderr.on('data', (chunk) => {
      text += chunk;
      const match = text.match(/DevTools listening on (ws:\/\/\S+)/);
      if (match) done(match[1]);
    });
    chrome.on('exit', (code) => fail(new Error(`Chromium exited (code ${code}) before it was ready:\n${text.slice(-2000)}`)));
    setTimeout(() => fail(new Error('Chromium did not start within 20 s')), 20000);
  });
  const browser = await connect(endpoint);
  const base = `http://127.0.0.1:${server.address().port}/`;
  const pages = pagesWithLabs(site);
  if (!pages.length) throw new Error(`No pages with laboratories found under ${site}`);
  for (const page of pages) {
    const { targetId } = await browser.send('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.send('Target.attachToTarget', { targetId, flatten: true });
    const send = (method, params) => browser.send(method, params, sessionId);
    await send('Page.enable'); await send('Runtime.enable'); await send('Log.enable');
    await send('Emulation.setDeviceMetricsOverride', { width: 1300, height: 1000, deviceScaleFactor: 1, mobile: false });
    const mark = browser.events.length;
    await send('Page.navigate', { url: base + page });
    await sleep(800);
    const evaluated = await send('Runtime.evaluate', { expression: EXERCISE, awaitPromise: true, returnByValue: true });
    const labs = evaluated.result.value ?? [];
    if (evaluated.exceptionDetails) labs.push({ name: '(page)', problems: [evaluated.exceptionDetails.text] });
    const errors = browser.events.slice(mark)
      .filter((event) => event.sessionId === sessionId)
      .map((event) => {
        if (event.method === 'Runtime.exceptionThrown') return event.params.exceptionDetails.exception?.description ?? event.params.exceptionDetails.text;
        if (event.method === 'Runtime.consoleAPICalled' && event.params.type === 'error') return event.params.args.map((a) => a.value ?? a.description).join(' ');
        if (event.method === 'Log.entryAdded' && event.params.entry.level === 'error') return `${event.params.entry.text} ${event.params.entry.url ?? ''}`;
        return null;
      })
      .filter(Boolean)
      .map((text) => String(text).slice(0, 300));
    for (const lab of labs) {
      if (lab.clip) {
        const shot = await send('Page.captureScreenshot', { format: 'png', clip: lab.clip, captureBeyondViewport: true });
        writeFileSync(join(out, `${lab.name}.png`), Buffer.from(shot.data, 'base64'));
      }
      const problems = [...lab.problems, ...(lab === labs[0] ? errors : [])];
      failures += problems.length ? 1 : 0;
      report.push({ page, lab: lab.name, plots: lab.plots, clock: lab.clock, notice: lab.notice, problems });
      console.log(`${problems.length ? 'FAIL' : 'ok  '} ${page} · ${lab.name}${problems.length ? '\n     ' + problems.join('\n     ') : ''}`);
    }
    await browser.send('Target.closeTarget', { targetId });
  }
  browser.close();
} finally {
  writeFileSync(join(out, 'report.json'), JSON.stringify(report, null, 1));
  chrome.kill();
  server.close();
}
console.log(`${report.length} laboratories checked, ${failures} failed. Screenshots and report: ${out}`);
process.exit(failures ? 1 : 0);
