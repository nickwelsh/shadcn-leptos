const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {compile} = require('@tailwindcss/node');
const {Scanner} = require('@tailwindcss/oxide');
const {chromium} = require('playwright');
const {PNG} = require('pngjs');
const cases = require('./intent-cases.cjs');
const [command, app, upstream, output] = process.argv.slice(2).map((v, i) => i ? path.resolve(v) : v);
const read = file => fs.readFileSync(file, 'utf8');
const ref = path.join(app, 'reference');
const entry = path.join(app, 'style/tailwind.css');
const quote = JSON.stringify;

async function prepare() {
  assert.deepEqual(new Set(cases.map(([name]) => name)), new Set(Object.keys(
    require('../../registry/intent-ui.json')).map(key => key.split('.')[0])));
  fs.mkdirSync(ref, {recursive:true});
  fs.writeFileSync(path.join(app, 'src/lib.rs'), `pub mod components;
use components::ui::*;
use leptos::{html, prelude::*};
pub fn app() -> impl IntoView { vec![${cases.map(([name,,rust]) =>
    `html::section().attr("data-case", ${quote(name)}).child(${rust}).into_any()`).join(',\n')}] }
#[cfg(all(feature="hydrate", target_arch="wasm32"))]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() { leptos::mount::hydrate_body(app); }
`);
  const src = path.join(upstream,'src');
  const imports = cases.map(([name,exports,,,file]) => `import {${exports}} from ${quote(path.join(src,'components/ui',file || name))};`);
  const source = path.join(ref, 'app.tsx');
  fs.writeFileSync(source, `import {createRoot} from 'react-dom/client';
import { Dialog } from 'react-aria-components';
import { Label } from '@/components/ui/field';
${imports.join('\n')}
createRoot(document.querySelector('main')).render(<>${cases.map(([name,,,jsx])=>`<section data-case=${quote(name)}>${jsx}</section>`).join('\n')}</>);`);
  await require('esbuild').build({entryPoints:[source], outfile:path.join(ref,'app.js'), bundle:true,
    alias:{'@':src, 'react-aria-components':'intent-react-aria', cn:'intent-cn'},
    nodePaths:[path.resolve(__dirname,'../node_modules')],
    jsx:'automatic', define:{'process.env.NODE_ENV':'"production"'}});
}

async function stylesheet(reference) {
  const theme = JSON.parse(read(path.join(upstream,'registry.json'))).items.find(i=>i.name==='theme-default');
  const rules = object => Object.entries(object).map(([key,value])=>typeof value==='object' ? `${key}{${rules(value)}}` : `${key}:${value};`).join('');
  const vars = group => Object.fromEntries(Object.entries(theme.cssVars[group]).map(([key,value])=>[`--${key}`,value]));
  const upstreamCss = '@import "tailwindcss" source(none);\n' + Object.entries(theme.css).map(([key,value])=>
    /^@(import|plugin) /.test(key) ? `${key};` : `${key}{${rules(value)}}`).join('\n') +
    `\n@custom-variant dark (&:is(.dark *));\n${rules({'@theme inline':vars('theme'),':root':vars('light'),'.dark':vars('dark')})}` +
    `\n@source ${quote(path.join(upstream,'src/components/ui'))}; @source "../reference/app.tsx";`;
  const compiler = await compile(reference ? upstreamCss : read(entry), {base:path.dirname(entry),from:entry,onDependency(){},
    customCssResolver: async id => ({tailwindcss:require.resolve('tailwindcss/index.css'),
      'tw-animate-css':path.resolve(__dirname,'../node_modules/tw-animate-css/dist/tw-animate.css')})[id],
    customJsResolver: async id => id==='tailwindcss-react-aria-components' ? require.resolve(id) : undefined});
  return '@import url("/font/index.css");\n' + compiler.build(new Scanner({sources:compiler.sources}).scan()) + `
    body { font-family: "Inter Variable", sans-serif; }
    [data-case] { margin:12px auto; width:min(520px,100%); min-height:52px; padding:12px; }
    [data-case][hidden] { display:none!important; }
    *,*::before,*::after { animation-play-state:paused!important; transition-duration:0s!important; caret-color:transparent!important; }
  `;
}

async function load(browser, reference, css, mode, width, errors) {
  const page = await browser.newPage({viewport:{width,height:500}, reducedMotion:'reduce'});
  page.on('pageerror',e=>errors.push(`${reference?'React':'Rust'}: ${e.message}`));
  await require('../serve.cjs')(page,path.join(app,'web'),new Map([
    ['/',{contentType:'text/html;charset=utf-8',body:`<!doctype html><html class="${mode==='dark'?'dark':''}"><meta charset="utf-8"><link rel="stylesheet" href="/app.css"><body>`+
      (reference?'<main></main><script src="/reference.js"></script>':read(path.join(app,'rendered.html')))+'</body>'}],
    ['/app.css',{contentType:'text/css',body:css}],
    ['/reference.js',{contentType:'text/javascript',path:path.join(ref,'app.js')}],
  ]));
  if (!reference) await page.evaluate(async()=>{const {default:init,hydrate}=await import('/milestone_example.js'); await init(); hydrate();});
  await page.locator('[data-case]').last().waitFor({state:'attached'});
  await page.evaluate(()=>document.fonts.ready);
  assert.equal(await page.locator('[data-case]').count(),cases.length);
  return page;
}

async function compare() {
  const styles = await Promise.all([stylesheet(true),stylesheet(false)]);
  // Match the shadcn parity runner's paint settings: partial tile repaints
  // can change Chromium's rounded-edge pixels even between identical pages.
  const browser = await chromium.launch({executablePath:process.env.CHROME_BIN,
    args:['--disable-gpu','--disable-partial-raster','--disable-threaded-animation',
      '--run-all-compositor-stages-before-draw','--disable-lcd-text']});
  const rows = [], errors = [];
  const modes = ['light','dark'].flatMap(mode=>[960,390].map(width=>[mode,width]));
  const jobs = Number(process.env.INTENT_JOBS ?? 2);
  assert.ok(Number.isInteger(jobs) && jobs>0,'INTENT_JOBS must be a positive integer');
  async function run(mode,width) {
    const pages = await Promise.all(styles.map((css,i)=>load(browser,i===0,css,mode,width,errors)));
    try {
      for (const [family] of cases) {
        await Promise.all(pages.map(page=>page.locator('[data-case]').evaluateAll((els,family)=>{
          for (const el of els) el.hidden=el.dataset.case!==family;
          scrollTo(0,0);
        },family)));
        const capture = async state => {
          const images = await Promise.all(pages.map(page=>page.screenshot({clip:{x:0,y:0,width,height:340}})));
          const [a,b] = images.map(buf=>PNG.sync.read(buf));
          let pixels=0;
          for (let i=0;i<a.data.length;i+=4) if (a.data.readUInt32LE(i)!==b.data.readUInt32LE(i)) pixels++;
          rows.push({family,mode,width,state,pixels});
          if (pixels || process.env.INTENT_SAVE_MATCHES) {
            const dir = path.join(output,`${width}`,mode,family,state);
            fs.mkdirSync(dir,{recursive:true});
            ['react','rust'].forEach((name,i)=>fs.writeFileSync(path.join(dir,`${name}.png`),images[i]));
          }
        };
        await capture('default');
        if (family==='button') {
          await Promise.all(pages.map(page=>page.getByRole('button',{name:'Save',exact:true}).hover()));
          await capture('hover');
          await Promise.all(pages.map(page=>page.mouse.move(0,0)));
        }
        if (family==='input'||family==='textarea') {
          await Promise.all(pages.map(page=>page.getByRole('textbox').filter({visible:true}).fill('Example text')));
          await capture('filled-focus');
        }
        if (family==='checkbox') {
          await Promise.all(pages.map(async page=>{
            const box=page.getByRole('checkbox');
            await box.press('Space');
            assert.ok(await box.isChecked());
          }));
          await capture('checked-focus');
        }
        if (family==='select'||family==='popover') {
          await Promise.all(pages.map(async page=>{
            const fixture = page.locator(`[data-case="${family}"]`);
            const trigger = fixture.getByRole('button');
            await (family==='select' ? trigger.or(fixture.getByRole('combobox')) : trigger).click();
            await page.getByRole(family==='select'?'listbox':'dialog').waitFor();
          }));
          await capture('open');
          await Promise.all(pages.map(async page=>{
            await page.keyboard.press('Escape');
            await page.getByRole(family==='select'?'listbox':'dialog').waitFor({state:'hidden'});
          }));
          if (family==='select') {
            await Promise.all(pages.map(async page=>{
              const trigger = page.getByRole('button',{name:/Fruit/}).or(page.getByRole('combobox',{name:'Fruit'}));
              await trigger.press('ArrowDown');
              const apple = page.getByRole('option',{name:'Apple'});
              await apple.waitFor();
              await page.waitForFunction(el=>document.activeElement===el, await apple.elementHandle());
              await page.keyboard.press('Enter');
              await page.getByRole('listbox').waitFor({state:'hidden'});
              assert.match(await trigger.innerText(), /Apple/);
            }));
          }
        }
      }
    } finally { await Promise.all(pages.map(page=>page.close())); }
  }
  try {
    await Promise.all(Array.from({length:Math.min(jobs,modes.length)},async()=>{
      while (modes.length) await run(...modes.shift());
    }));
    assert.deepEqual(errors,[]);
  } finally {
    await browser.close();
    fs.mkdirSync(output,{recursive:true});
    fs.writeFileSync(path.join(output,'results.json'),JSON.stringify({chrome:browser.version(),errors,rows},null,2)+'\n');
  }
  const different = rows.filter(row=>row.pixels).length;
  console.log(`${rows.length-different}/${rows.length} exact pixel matches; ${different} differ (${browser.version()}). Results: ${output}`);
  if (different) process.exitCode=1;
}

(command === 'prepare' ? prepare() : compare()).catch(e=>{ console.error(e); process.exitCode=1; });
