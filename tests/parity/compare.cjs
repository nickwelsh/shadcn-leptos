const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {PNG} = require('pngjs');
const {chromium,firefox,webkit} = require('playwright');
const {compile} = require('@tailwindcss/node');
const {Scanner} = require('@tailwindcss/oxide');
const actions = ['control','parts','collection','modal','overlay','data','complex'].map(name => require(`./${name}-actions.cjs`));
const apiActions = ['everyday','state','collection','date','layout','navigation','overlay','presentation'].map(name => require(`./${name}-api-actions.cjs`));
const modals = require('./modals.cjs');
const overlays = require('./overlay-actions.cjs');
const [app, upstream, style, output] = process.argv.slice(2);
const engine = process.env.PARITY_BROWSER || 'chromium';
const read = file => fs.readFileSync(file, 'utf8');
const catalog = JSON.parse(read(path.join(app,'reference/cases.json')));
const width = 320, columns = 3;

async function stylesheet(reference) {
  const entry = path.join(app,'style/tailwind.css');
  let source = read(entry);
  if (reference) {
    // Use shadcn's initialized stylesheet, including its radius mappings,
    // base layer and dark selector, rather than copying the installer output.
    const globals = require('postcss').parse(read(path.join(upstream,'packages/tests/fixtures/next-app-init/app/globals.css')));
    const {THEMES} = require(path.join(app,'reference/transform.cjs'));
    const palette = THEMES.find(t=>t.name==='neutral').cssVars;
    for (const [selector,mode] of [[':root','light'],['.dark','dark']]) {
      globals.walkRules(selector,rule=>{
        rule.removeAll();
        for (const [key,value] of Object.entries(palette[mode])) rule.append({prop:`--${key}`,value});
      });
    }
    source = '@import url("/font/index.css");\n'+globals.toString().replace('@import "tw-animate-css";',
      `@import "./shadcn-leptos/animations.css";\n@import ${JSON.stringify(path.join(upstream,'packages/shadcn/src/tailwind.css'))};`)
      + '\n@source "../reference/*.tsx"; @theme inline { --font-sans:"Inter Variable", sans-serif; --font-heading:var(--font-sans); }';
  }
  const compiler = await compile(source, {base:path.dirname(entry), from:entry, onDependency(){},
    customCssResolver: async id => id === 'tailwindcss' ? require.resolve('tailwindcss/index.css') : undefined});
  const css = compiler.build(new Scanner({sources:compiler.sources}).scan());
  // Identical cells and integer origins avoid unrelated subpixel text differences.
  // Freeze clock-driven motion, but let the scroll fade reflect the current
  // scroll offset. Pausing that timeline would capture its hydration offset.
  return css + `\n[data-case]{position:absolute;left:0;top:0;width:${width}px;padding:12px;display:flow-root} *,*::before,*::after{animation-delay:0s!important;animation-play-state:paused!important;transition-duration:0s!important;caret-color:transparent!important}
    @supports(animation-timeline:scroll()){[data-slot=message-scroller-viewport]{animation-play-state:running!important}}`;
}

function filesFor(reference, family, css) {
  return new Map([
    ['/', {contentType:'text/html;charset=utf-8',body:`<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/app.css">` +
      (engine === 'safari' ? '<script>window.parityErrors=[];onerror=m=>{parityErrors.push(String(m))};onunhandledrejection=e=>{parityErrors.push(String(e.reason))}</script>' : '') +
      `<body data-family="${family}">` +
      (reference ? '<main></main><script src="/ref.js"></script>' : read(path.join(app,'rendered',`${family}.html`))) + '</body>'}],
    ['/app.css',{contentType:'text/css;charset=utf-8',body:css.replaceAll('https://cdn.jsdelivr.net/npm/@fontsource-variable/inter@5/', '/font/')}],
    ['/ref.js',{contentType:'text/javascript',path:path.join(app,'reference/app.js')}],
  ]);
}

async function load(page, reference, errors, family, css, cases) {
  page.setDefaultTimeout(5000);
  page.setDefaultNavigationTimeout(60000);
  page.on('pageerror', e => { errors.push(e.message); console.error(reference ? 'shadcn:' : 'Leptos:', e.message); });
  page.on('console', msg => { if (msg.type() === 'error') console.error(reference ? 'shadcn:' : 'Leptos:', msg.text()); });
  await require('../serve.cjs')(page,path.join(app,'web'),filesFor(reference,family,css));
  if (!reference) await page.evaluate(async family => {const {default:init,hydrate} = await import('/milestone_example.js'); await init(); hydrate(family);},family);
  await page.locator('[data-case]').last().waitFor({state:'attached',timeout:60000});
  assert.deepEqual(await page.locator('[data-case]').evaluateAll(els => els.map(el => el.dataset.case)), cases.map(c=>c.id));
  await page.evaluate(async()=>{ await document.fonts.load('16px "Inter Variable"'); await document.fonts.ready; if (![...document.fonts].some(f=>f.family.includes('Inter') && f.status === 'loaded')) throw new Error('Missing fixture font'); });
  return page;
}

function crop(page, x, y, height) {
  const image = new PNG({width,height});
  PNG.bitblt(page,image,x,y,width,height,0,0);
  return image;
}

function compare(expected, actual, id, failures) {
  if (expected.width === actual.width && expected.height === actual.height && expected.data.equals(actual.data)) return;
  const dest = path.join(output,id);
  fs.mkdirSync(dest,{recursive:true});
  for (const [name,image] of Object.entries({expected,actual})) fs.writeFileSync(path.join(dest,`${name}.png`),PNG.sync.write(image));
  console.error(`Pixel mismatch: ${engine}/${style}/${id}`);
  failures.push(id);
}

async function compareFamily(browser, family, styles) {
  const cases = catalog.filter(c=>c.family===family);
  const errors = [], failures = [];
  const newPage = () => browser.newPage({viewport:{width:width*columns,height:720},deviceScaleFactor:1,reducedMotion:'reduce'});
  const pages = await Promise.all([newPage(),newPage()]);
  try {
    await Promise.all(pages.map((page,i)=>load(page,i===0,errors,family,styles[i],cases)));
    for (const mode of ['light','dark']) {
      const heights = await Promise.all(pages.map(page => page.evaluate(mode => {
        document.documentElement.classList.toggle('dark', mode === 'dark');
        return [...document.querySelectorAll('[data-case]')].map(el=>Math.ceil(el.getBoundingClientRect().height));
      },mode)));
      let y = 0;
      const cells = [];
      for (let i=0;i<cases.length;i+=columns) {
        const h = Math.max(...heights.flatMap(hs => hs.slice(i,i+columns)));
        for (let j=0;j<columns && i+j<cases.length;j++) cells.push({x:j*width,y,h});
        y += h;
      }
      const images = await Promise.all(pages.map(async page => {
        await page.locator('[data-case]').evaluateAll((els,cells) => els.forEach((el,i) => Object.assign(el.style,{
          left:`${cells[i].x}px`,top:`${cells[i].y}px`,
        })),cells);
        await page.evaluate(h=>document.body.style.minHeight=`${h}px`, y);
        return PNG.sync.read(await page.screenshot({fullPage:true,timeout:60000}));
      }));
      for (const [i,{x,y,h}] of cells.entries()) {
        const [expected,actual] = images.map(im=>crop(im,x,y,h));
        if (expected.data.equals(actual.data) && heights[0][i] === heights[1][i]) continue;
        // A compositor tile boundary on a tall page can shift the last bit of
        // rounded-edge antialiasing. Repaint at the same viewport origin before
        // reporting a difference; the isolated comparison is still exact.
        const isolated = await Promise.all(styles.map(async (css,index) => {
          const page = await newPage();
          try {
            const only = `[data-case]{display:none} [data-case="${cases[i].id}"]{display:flow-root}`;
            await load(page,index===0,errors,family,css+only,cases);
            await page.evaluate(mode=>document.documentElement.classList.toggle('dark',mode==='dark'),mode);
            const cell = page.locator(`[data-case="${cases[i].id}"]`);
            return PNG.sync.read(await cell.screenshot());
          } finally { await page.close(); }
        }));
        compare(...isolated,`${mode}/${cases[i].id}`,failures);
      }
      // Sizes share the same state selectors. Exercise each variant with real
      // pointer, press and keyboard input; include room for the focus ring.
      for (const c of cases.filter(c=>family==='button' && c.name.endsWith('-default'))) {
        const captures = await Promise.all(pages.map(async page => {
          const cell = page.locator(`[data-case="${c.id}"]`), button = cell.getByRole('button');
          const shot = async () => PNG.sync.read(await cell.screenshot());
          await button.hover();
          const hover = await shot();
          await page.mouse.down();
          const pressed = await shot();
          await page.mouse.up();
          await page.mouse.move(0,0);
          await button.press('Tab');
          await page.keyboard.press('Shift+Tab');
          assert.ok(await button.evaluate(el=>el.matches(':focus-visible')));
          const focused = await shot();
          await button.blur();
          return [hover,pressed,focused];
        }));
        for (const [i,state] of ['hover','pressed','focus-visible'].entries()) {
          compare(captures[0][i],captures[1][i],`${mode}/${c.id}/${state}`,failures);
        }
      }
      if (family === 'toast' || family === 'sonner') {
        const id = `${family}/with-description`;
        const stacks = await Promise.all(styles.map(async (css,i) => {
          const page = await newPage();
          try {
            await load(page,i===0,errors,family,css,cases);
            await page.evaluate(mode=>document.documentElement.classList.toggle('dark',mode==='dark'),mode);
            await page.addStyleTag({content:`[data-case]{display:none} [data-case="${id}"]{display:block;top:240px;left:150px}`});
            const cell = page.locator(`[data-case="${id}"]`);
            const show = cell.getByRole('button',{name:'Show Toast'});
            const notices = cell.locator(family==='sonner'?'[data-sonner-toast]':'[data-slot=toast]');
            await show.click();
            await show.click();
            await notices.nth(2).waitFor();
            await page.mouse.move(0,0);
            const shot = async () => PNG.sync.read(await page.screenshot());
            const collapsed = await shot();
            await notices.first().hover();
            await page.waitForFunction(el=>['','true'].includes(el.getAttribute('data-expanded')),await notices.first().elementHandle());
            return [collapsed, await shot()];
          } finally { await page.close(); }
        }));
        for (const [i,state] of ['stack','expanded-stack'].entries()) {
          compare(stacks[0][i],stacks[1][i],`${mode}/${id}/${state}`,failures);
        }
      }
      // Start open-state captures on fresh pages. Closing another portal can
      // leave the trigger focused, the mouse over a different item, or a layer
      // from its exit animation behind the next translucent surface.
      const modalFamilies = ['dialog','alert-dialog','drawer','sheet'];
      const anchored = ['select','popover','hover-card','tooltip','dropdown-menu','context-menu','menubar'];
      for (const c of cases.filter(c=>!c.name.startsWith('api-') && ([...modalFamilies,...anchored].includes(c.family) ||
        (family==='sidebar' && ['default','right-collapsed'].includes(c.name))))) {
        const modal = modalFamilies.includes(c.family);
        const mobile = family === 'sidebar';
        const screenshots = await Promise.all(styles.map(async (css,i) => {
          const page = await newPage();
          try {
            if (mobile) await page.setViewportSize({width:390,height:844});
            await load(page,i===0,errors,family,css,cases);
            await page.evaluate(mode=>document.documentElement.classList.toggle('dark',mode==='dark'),mode);
            await page.addStyleTag({content:`[data-case]{display:none} [data-case="${c.id}"]{display:block;top:${mobile?0:modal?32:200}px;left:${mobile?0:modal?32:250}px} *,*::before,*::after{animation-duration:1ms!important;animation-play-state:running!important}`});
            if (mobile) {
              await page.getByRole('button',{name:'Toggle Sidebar',exact:true}).press('Enter');
              await page.getByRole('dialog',{name:'Sidebar',exact:true}).waitFor();
              await page.locator('[data-slot=sheet-content]:visible').waitFor();
            } else await (modal ? modals : overlays).open(page,c.family,c.name);
            if (modal || mobile) await page.mouse.move(0,0);
            if (c.family === 'context-menu' && c.name === 'submenu') {
              // Capture a deliberately open submenu, not the transient state
              // left when the entering parent crosses a stationary pointer.
              // Match the compositor path of portaled and inline submenu
              // shadows without promoting their fixed-position ancestors.
              // WebKit needs an actual transform, not a will-change hint.
              await page.addStyleTag({content:'[data-slot=context-menu-sub-content], [data-submenu-panel]>[data-slot=context-menu-content]{transform:translateZ(0)}'});
              await page.getByRole('menuitem',{name:'Export',exact:true}).hover();
              await page.getByRole('menuitem',{name:'PDF document',exact:true}).waitFor({state:'visible'});
            }
            await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
            return PNG.sync.read(await page.screenshot());
          } finally { await page.close(); }
        }));
        compare(...screenshots,`${mode}/${c.id}/${mobile?'mobile-open':'open'}`,failures);
      }
      // API regressions get fresh, isolated pages so popup layers, focus and
      // mutations from a previous case cannot make the next case pass.
      for (const c of cases.filter(c=>c.name.startsWith('api-'))) {
        const states = [];
        // Real focus/timers need a foreground page, so exercise the two APIs in order.
        for (const [index,css] of styles.entries()) {
          const page = await newPage();
          const captures = new Map();
          try {
            await load(page,index===0,errors,family,css,cases);
            await page.bringToFront();
            // Sonner's public default follows system media rather than the
            // document class. Drive both theme inputs to the requested mode.
            if (family === 'sonner') await page.emulateMedia({colorScheme:mode});
            await page.evaluate(mode=>document.documentElement.classList.toggle('dark',mode==='dark'),mode);
            await page.addStyleTag({content:`[data-case]{display:none} [data-case="${c.id}"]{display:flow-root;top:32px;left:250px} *,*::before,*::after{animation-duration:1ms!important;animation-play-state:running!important}`});
            const viewportCapture = c.id === 'sidebar/api-tooltip-action-skeleton';
            if (viewportCapture) {
              // Chromium's beyond-viewport capture can briefly resize to 1x1,
              // switching both sidebars to mobile and dismissing the focused tooltip.
              // Freeze the specimen's viewport-height minimum, then fit its entire
              // document before interacting so capture never changes the viewport.
              const height = await page.locator(`[data-case="${c.id}"] [data-slot=sidebar-wrapper]`).evaluate(el=>{
                el.style.minHeight = getComputedStyle(el).minHeight;
                return Math.max(document.body.scrollHeight,document.documentElement.scrollHeight);
              });
              await page.setViewportSize({...page.viewportSize(),height});
            }
            const capture = async label => {
              assert.ok(!captures.has(label),`Duplicate API capture ${c.id}/${label}`);
              await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
              if (viewportCapture) assert.ok(await page.evaluate(()=>
                Math.max(document.body.scrollWidth,document.documentElement.scrollWidth) <= innerWidth &&
                Math.max(document.body.scrollHeight,document.documentElement.scrollHeight) <= innerHeight
              ),`${c.id}/${label}: viewport would clip the document`);
              captures.set(label,PNG.sync.read(await page.screenshot({fullPage:!viewportCapture,timeout:60000})));
            };
            for (const check of apiActions) await check(page,c.family,c.name,capture);
            await capture('final');
            states.push(captures);
          } catch (e) { throw new Error(`${index ? 'Leptos' : 'shadcn'}/${c.id}: ${e.message}`,{cause:e}); }
          finally { await page.close(); }
        }
        assert.deepEqual([...states[0].keys()],[...states[1].keys()],`${c.id}: mismatched state coverage`);
        for (const [label,expected] of states[0]) compare(expected,states[1].get(label),`${mode}/${c.id}/${label}`,failures);
      }
      await Promise.all(pages.map(page=>page.evaluate(()=>{document.activeElement?.blur(); scrollTo(0,0);})));
    }
    for (const [index,page] of pages.entries()) {
      await page.bringToFront();
      // Exit animations must finish for a portal to unmount between actions.
      await page.addStyleTag({content:'*,*::before,*::after{animation-duration:1ms!important;animation-play-state:running!important}'});
      for (const c of cases.filter(c=>!c.name.startsWith('api-'))) {
        try {
          if (c.family === 'select' && !c.name.startsWith('api-')) {
            const field = page.locator(`[data-case="${c.id}"]`);
            await field.getByRole('button').or(field.getByRole('combobox')).first().press('ArrowDown');
            const popup = page.getByRole('listbox',{name:'Fruit'});
            await popup.getByRole('option',{name:'Pear',exact:true}).click();
            await popup.waitFor({state:'hidden'});
            assert.equal(await field.locator('[data-slot=select-value]').innerText(),'Pear');
          } else if (c.id === 'code-block/copy') {
            const cell = page.locator('[data-case="code-block/copy"]');
            if (engine === 'chromium') await page.context().grantPermissions(['clipboard-read','clipboard-write']);
            await cell.getByRole('button',{name:'Copy',exact:true}).click();
            await cell.getByRole('button',{name:'Copied',exact:true}).waitFor();
            if (engine === 'chromium') assert.equal(await page.evaluate(()=>navigator.clipboard.readText()),'cargo test');
            else {
              // Read back the real clipboard via a user paste, without asking
              // Firefox or WebKit for Chromium-only clipboard permissions.
              await page.evaluate(()=>document.body.appendChild(document.createElement('textarea')).focus());
              await page.keyboard.press('ControlOrMeta+v');
              assert.equal(await page.locator('textarea:focus').inputValue(),'cargo test');
            }
            await cell.getByRole('button',{name:'Copy',exact:true}).waitFor();
          } else if (c.id === 'scroll-area/overflow') {
            const area = page.locator('[data-case="scroll-area/overflow"] [data-slot=scroll-area]');
            await area.hover();
            await page.mouse.wheel(0,72);
            await page.waitForFunction(el=>el.scrollTop>0,await area.elementHandle());
          }
          for (const check of actions) await check(page,c.family,c.name);
        } catch (e) { throw new Error(`${index ? 'Leptos' : 'shadcn'}/${c.id}: ${e.message}`,{cause:e}); }
      }
    }
    assert.deepEqual(errors, []);
    assert.equal(failures.length,0,`${style}: ${failures.length} mismatches. See ${output}\n${failures.join('\n')}`);
    console.log(`PASS ${engine}/${style}/${family}: ${cases.length} paired cases in light and dark, plus interaction checks`);
  } finally { await Promise.all(pages.map(p=>p.close())); }
}

async function main() {
  assert.ok(fs.existsSync(path.join(app,'rendered')), 'Missing per-family SSR renders');
  const styles = await Promise.all([true,false].map(stylesheet));
  if (engine === 'safari') return require('./safari.cjs')({app,style,catalog,styles,filesFor,compare});
  assert.ok(['chromium','firefox','webkit'].includes(engine), `Unknown PARITY_BROWSER: ${engine}`);
  // Otherwise successive captures of shadcn itself can disagree on rounded
  // edges depending on which tiles Chromium partially repainted.
  // LCD antialiasing can differ across backing layers when enabled by host
  // fontconfig. Use grayscale text on both pages regardless of the runner's
  // subpixel configuration, retaining exact RGBA checks.
  const browser = await ({chromium,firefox,webkit})[engine].launch(engine === 'chromium' ? {args:['--disable-gpu','--disable-partial-raster',
    '--disable-threaded-animation','--run-all-compositor-stages-before-draw','--disable-lcd-text']} : {});
  console.log(`Comparing ${style} in ${engine} ${browser.version()}`);
  const failed = [];
  try {
    for (const family of new Set(catalog.map(c=>c.family))) {
      try { await compareFamily(browser,family,styles); }
      catch (e) {
        failed.push(family);
        console.error(`FAIL ${engine}/${style}/${family}: ${e.message}`);
        if (e.cause) console.error(e.cause.stack);
      }
    }
  } finally { await browser.close(); }
  assert.deepEqual(failed,[],`Failing families in ${engine}/${style}: ${failed.join(', ')}`);
}
main().catch(e=>{console.error(e);process.exitCode=1;});
