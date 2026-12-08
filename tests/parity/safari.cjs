// Playwright's WebKit build is not Safari. Use Apple's single WebDriver
// session, rendering the two implementations in sequence in the same window.
const assert = require('node:assert/strict');
const path = require('node:path');
const {Builder,By,Key,until} = require('selenium-webdriver');
const {PNG} = require('pngjs');
const {start} = require('../serve.cjs');
const {settled} = require('./modals.cjs');

async function capture(driver, {app,filesFor}, cases, css, reference) {
  const family = cases[0].family;
  const modal = ['dialog','alert-dialog','sheet','drawer'].includes(family);
  const panelSlot = family==='drawer' ? 'drawer-popup' : `${family}-content`;
  const server = await start(path.join(app,'web'),filesFor(reference,family,css +
    '\n[data-case]:not([data-current]){visibility:hidden;pointer-events:none}' +
    // The notification fixture scales its 400px frame to fit the Playwright grid.
    // Safari captures one cell at a time; render the frame at native resolution
    // so fractional resampling of the shadow cannot differ from itself.
    (['toast','sonner'].includes(family) ? '[data-case]{width:max-content}[data-case] > .origin-top-left{scale:1}' : '') +
    (modal ? `[data-slot="${panelSlot}"],[data-slot="${family}-overlay"]{animation-duration:1ms!important;animation-play-state:running!important}` : '')));
  const images = new Map();
  let state = family;
  try {
    await driver.get(`http://127.0.0.1:${server.address().port}/`);
    const ready = await driver.executeAsyncScript(function(reference, family, done) {
      (async()=>{
        if (!reference) {
          const {default:init,hydrate} = await import('/milestone_example.js');
          await init(); hydrate(family);
        }
        await document.fonts.load('16px "Inter Variable"');
        await document.fonts.ready;
        if (![...document.fonts].some(f=>f.family.includes('Inter') && f.status==='loaded')) throw Error('Missing Inter');
      })().then(()=>done(null),err=>done(String(err)));
    },reference,family);
    assert.equal(ready,null);
    await driver.wait(until.elementLocated(By.css(`[data-case="${cases.at(-1).id}"]`)),10000);
    assert.deepEqual(await driver.executeScript('return Array.from(document.querySelectorAll("[data-case]"),el=>el.dataset.case)'),cases.map(c=>c.id));
    for (const mode of ['light','dark']) {
      await driver.executeScript('document.documentElement.classList.toggle("dark",arguments[0])',mode==='dark');
      for (const {id,name} of cases) {
        state = `${mode}/${id}`;
        const cell = await driver.executeAsyncScript(function(id,done) {
          document.querySelector('[data-case][data-current]')?.removeAttribute('data-current');
          const el = document.querySelector(`[data-case="${id}"]`);
          el.setAttribute('data-current','');
          requestAnimationFrame(()=>requestAnimationFrame(()=>done(el)));
        },id);
        const shot = async (key, target) => images.set(key,PNG.sync.read(Buffer.from(await target.takeScreenshot(),'base64')));
        await shot(`${mode}/${id}`,cell);
        // Exercise keyboard input on both public implementations, not clicks
        // synthesized in page JS. Compare the open dialog, not just its trigger.
        if (modal) {
          const trigger = await cell.findElement(By.css('button'));
          await trigger.sendKeys(Key.ENTER);
          await driver.wait(()=>driver.executeScript(settled,family),5000,`Opening ${id}`);
          // DOM state can settle before Safari presents the open panel.
          await driver.executeAsyncScript(function(done) {
            requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(()=>done(null))));
          });
          await shot(`${mode}/${id}/open`,driver);
          await driver.actions().sendKeys(Key.ESCAPE).perform();
          await driver.wait(()=>driver.executeScript(function(slot) {
            return ![...document.querySelectorAll(`[data-slot="${slot}"]`)].some(el=>el.getClientRects().length);
          },panelSlot),5000,`Dismissing ${id}`);
          await driver.wait(()=>driver.executeScript('return document.activeElement === arguments[0]',trigger),5000,`Restoring focus to ${id}`);
          await driver.executeScript('document.activeElement.blur()');
        } else if (family==='tabs') {
          const tabs = await cell.findElements(By.css('[role=tab]'));
          const initial = name.endsWith('line') ? 2 : 0;
          await tabs[initial].sendKeys(initial===2 ? Key.HOME : Key.END);
          const other = initial===2 ? 0 : 2;
          const value = () => driver.executeScript('return new FormData(arguments[0].querySelector("form")).getAll("section")',cell);
          assert.deepEqual(await value(),[other===2?'billing':'account']);
          await shot(`${mode}/${id}/keyboard`,cell);
          await tabs[other].sendKeys(initial===2 ? Key.END : Key.HOME);
          assert.deepEqual(await value(),[initial===2?'billing':'account']);
          await driver.executeScript('document.activeElement.blur()');
        }
      }
    }
    assert.deepEqual(await driver.executeScript('return window.parityErrors'),[]);
    return images;
  } catch (cause) {
    throw new Error(`${reference ? 'shadcn' : 'Leptos'}/${state}: ${cause.message}`,{cause});
  } finally { server.close(); }
}

module.exports = async function safari(options) {
  const {catalog,style,styles,compare} = options;
  const driver = await new Builder().forBrowser('safari').build();
  try {
    const caps = await driver.getCapabilities();
    assert.equal(caps.get('browserName').toLowerCase(),'safari');
    console.log(`Comparing ${style} in native Safari ${caps.get('browserVersion')}`);
    await driver.manage().setTimeouts({script:60000,pageLoad:60000});
    await driver.manage().window().setRect({width:1024,height:900});
    const failures=[];
    for (const family of new Set(catalog.map(c=>c.family))) {
      try {
        const cases = catalog.filter(c=>c.family===family);
        const expected = await capture(driver,options,cases,styles[0],true);
        const actual = await capture(driver,options,cases,styles[1],false);
        assert.deepEqual([...actual.keys()],[...expected.keys()]);
        const before = failures.length;
        for (const [id,image] of expected) compare(image,actual.get(id),id,failures);
        if (failures.length===before) console.log(`PASS safari/${style}/${family}: ${actual.size} comparisons`);
      } catch (e) { failures.push(family);console.error(`FAIL safari/${style}/${family}:`,e); }
    }
    assert.deepEqual(failures,[]);
  } finally { await driver.quit(); }
};
