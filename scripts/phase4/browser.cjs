// Run with Playwright installed outside the repository. Never log the claim URL.
const { chromium } = require('playwright');
const { spawn } = require('node:child_process');
const fs = require('node:fs');
const assert = require('node:assert/strict');

async function main() {
  const [binary, article, output] = process.argv.slice(2);
  const original = fs.readFileSync(article);
  const child = spawn(binary, [article], { stdio: ['ignore', 'pipe', 'inherit'] });
  let browser;
  try {
    const url = await new Promise((resolve, reject) => {
      child.stdout.once('data', chunk => resolve(chunk.toString().trim()));
      child.once('exit', () => reject(Error('workspace exited')));
      child.once('error', reject);
    });
    const { origin, hostname } = new URL(url);
    assert.equal(hostname, '127.0.0.1');
    browser = await chromium.launch();
    const context = await browser.newContext({ permissions: ['clipboard-read', 'clipboard-write'], locale:'zh-CN' });
    const external = [];
    await context.route('**/*', route => {
      if (new URL(route.request().url()).origin === origin) return route.continue();
      external.push('blocked');
      return route.abort();
    });
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    await page.goto(url);
    await page.waitForSelector('#snapshotDisclosure:not(:empty)');
    const stamp = await page.textContent('#snapshotDisclosure');
    assert.match(stamp, /含未保存/);
    assert.match(await page.textContent('#sessionDisclosure'), /Markion/);
    assert.match(await page.inputValue('#markdown'), /^xyz#/);
    assert.match(await page.textContent('#warning'), /2 .*tile.png.*missing.png/);
    await page.waitForSelector('img[data-mn-local-image-id]');
    await page.screenshot({ path: output });
    const prompts = [];
    page.on('dialog', async dialog => {
      prompts.push(dialog.message());
      if (prompts.length === 1) await dialog.dismiss();
      else await dialog.accept();
    });
    await page.evaluate(() => navigator.clipboard.writeText('keep'));
    await page.click('#copyBtn');
    await page.waitForFunction(() => document.hasFocus());
    assert.equal(await page.evaluate(() => navigator.clipboard.readText()), 'keep');
    await page.fill('#markdown', '# Browser only\n\n![test](new-file.png)');
    await page.click('#copyBtn');
    await page.waitForFunction(() => document.querySelector('#status').textContent.includes('已省略 1'));
    assert.equal(prompts.length, 2);
    assert.match(prompts[0], /2/);
    assert.match(prompts[1], /1/);
    const html = await page.evaluate(async () => (await (await navigator.clipboard.read())[0].getType('text/html')).text());
    assert.match(html, /Browser only/);
    assert.doesNotMatch(html, /blob:|file:|<img|new-file.png|127\.0\.0\.1/);
    await page.fill('#markdown', 'No images');
    await page.waitForSelector('#warning', {state:'hidden'});
    assert.equal(await page.textContent('#snapshotDisclosure'), stamp);
    assert.deepEqual(fs.readFileSync(article), original);
    await page.reload();
    await page.waitForFunction(() => document.querySelector('#markdown').value.startsWith('xyz#'));
    assert.equal(await page.textContent('#snapshotDisclosure'), stamp);
    assert.equal(external.length, 0);
    await page.goto(origin + '/static/self-test.html');
    await page.waitForSelector('[data-result]');
    const result = await page.textContent('[data-result]');
    console.log(browser.version(), result, 'blocked', external.length, 'errors', errors.length);
    assert.match(result, /^PASS/);
    assert.deepEqual(errors, []);
    assert.deepEqual(fs.readFileSync(article), original);
  } finally {
    child.kill('SIGINT');
    if (browser) await browser.close();
  }
}
main().catch(err => { console.error(err.message.replace(/#.+/g, '[redacted]')); process.exitCode = 1; });
