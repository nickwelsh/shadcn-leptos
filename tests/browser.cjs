const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");
const { compile } = require("@tailwindcss/node");
const { Scanner } = require("@tailwindcss/oxide");

// Arguments are an initialized fixture project, its wasm-bindgen
// --target web output directory, and the HTML produced by the render binary.
async function main(app, wasm, rendered) {
  const entry = path.join(app, "style/tailwind.css");
  const compiler = await compile(fs.readFileSync(entry, "utf8"), {
    base: path.dirname(entry), from: entry, onDependency() {},
    customCssResolver: async (id) => id === "tailwindcss" ? require.resolve("tailwindcss/index.css") : undefined,
  });
  const css = compiler.build(new Scanner({ sources: compiler.sources }).scan());
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await require('./serve.cjs')(page, wasm, new Map([
      ['/',{contentType:'text/html;charset=utf-8',body:'<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/app.css"><body>' + fs.readFileSync(rendered,'utf8') + '</body>'}],
      ['/app.css',{contentType:'text/css',body:css.replaceAll('https://cdn.jsdelivr.net/npm/@fontsource-variable/inter@5/', '/font/')}],
    ]));
    const button = page.getByRole("button", { name: "Pressed 0" });
    const select = page.getByRole("combobox", { name: "Fruit" });
    const { style } = JSON.parse(fs.readFileSync(path.join(app, "components.json"))).preset;
    const intent = style === "intent-ui";
    assert.equal(await button.evaluate(el => getComputedStyle(el).height), intent ? "36px" : "28px");
    assert.equal(await select.evaluate(el => getComputedStyle(el).height), intent ? "36px" : "28px");
    if (intent) {
      assert.equal(await page.locator("body").evaluate(el => getComputedStyle(el).backgroundColor), "oklch(1 0 0)");
      assert.equal(await button.evaluate(el => getComputedStyle(el).borderRadius), "8px");
    }
    assert.equal(await select.locator(":scope > svg[aria-hidden=true]").count(), 1);
    await page.evaluate(async () => {
      window.ssrTrigger = document.getElementById("fruit");
      const { default: init, hydrate } = await import("/milestone_example.js");
      await init(); hydrate();
    });
    assert.equal(await select.evaluate(el => el === window.ssrTrigger), true);
    await button.focus();
    await page.keyboard.press("Enter");
    await page.getByRole("button", { name: "Pressed 1" }).waitFor();
    await select.focus();
    await page.keyboard.press("ArrowDown");
    const list = page.getByRole("listbox", { name: "Fruit" });
    await list.waitFor();
    await list.getByRole("option", {name:"Apple"}).and(page.locator(":focus")).waitFor();
    assert.equal(await list.getAttribute("id"), await select.getAttribute("aria-controls"));
    const active = () => list.evaluate(el => document.getElementById(el.getAttribute("aria-activedescendant"))?.textContent);
    assert.equal(await active(), "Apple");
    await page.keyboard.press("c");
    assert.equal(await active(), "Cherry");
    await page.keyboard.press("Home");
    await page.keyboard.press("ArrowDown");
    assert.equal(await active(), "Cherry");
    await page.keyboard.press("Enter");
    await list.waitFor({state: "detached"});
    assert.equal(await select.textContent(), "Cherry");
    await page.waitForFunction(() => document.activeElement?.id === "fruit", null, {timeout: 2500});
    assert.equal(await page.locator("#selection").textContent(), "sku-42");
    assert.equal(await page.locator("form").first().evaluate(el => new FormData(el).get("fruit")), "sku-42");
    await select.click();
    await page.getByRole("option", { name: "Cherry", selected: true }).waitFor();
    await page.keyboard.press("Escape");
    await list.waitFor({state: "detached"});
    await page.getByRole("button", { name: "Reset" }).click();
    await page.waitForFunction(() => document.getElementById("fruit").textContent === "Choose a fruit");
    await select.click();
    await page.getByRole("option", {name: "Apple"}).click();
    assert.equal(await select.textContent(), "Apple");
    await select.click();
    // The modal underlay owns an outside press, so click its coordinates
    // rather than asking Playwright to click through it to the covered button.
    const outside = await page.getByRole("button", {name: "Pressed 1"}).boundingBox();
    assert.ok(outside);
    await page.mouse.click(outside.x+outside.width/2, outside.y+outside.height/2);
    await list.waitFor({state: "detached"});
    assert.equal(await page.getByRole("button", {name: "Pressed 1"}).count(), 1);
    await page.getByRole("button", {name: "Pressed 1"}).click();
    await page.getByRole("button", {name: "Pressed 2"}).waitFor();
    const background = () => page.locator("body").evaluate(el => getComputedStyle(el).backgroundColor);
    const light = await background();
    await page.evaluate(() => document.documentElement.classList.add("dark"));
    assert.notEqual(await background(), light);
    if (intent) assert.equal(await background(), "oklch(0.181 0.005 285.823)");
    await page.getByRole("button", {name:"Shipping"}).click();
    await page.getByText("Delivery takes two days.").waitFor();
    await page.getByRole("button", {name:"Returns"}).click();
    assert.equal(await page.getByText("Delivery takes two days.").isVisible(), false);
    await page.getByRole("checkbox", {name:"Notify me"}).focus();
    await page.keyboard.press("Space");
    assert.ok(await page.getByRole("checkbox", {name:"Notify me"}).isChecked());
    if (intent) {
      const label = page.locator("[data-slot=checkbox]", { hasText: "Notify me" });
      const indicator = label.locator("[data-slot=checkbox-indicator]");
      await page.waitForFunction(el => getComputedStyle(el).backgroundColor === "oklch(0.546 0.245 262.881)", await indicator.elementHandle(), { timeout: 2500 });
      assert.ok((await label.boundingBox()).width > (await indicator.boundingBox()).width);
    }
    await page.getByRole("tab", {name:"Account",exact:true}).focus();
    await page.keyboard.press("ArrowRight");
    await page.getByRole("tab", {name:"Billing", selected:true}).waitFor();
    await page.getByRole("button", {name:"Edit profile"}).click();
    const modal = page.getByRole("dialog",{name:"Profile"});
    await modal.waitFor();
    assert.ok(await modal.evaluate(el => el.matches(":modal")));
    await page.keyboard.press("Escape");
    await modal.waitFor({state:"hidden"});
    await page.getByRole("button",{name:"Actions",exact:true}).click();
    await page.getByRole("menuitem",{name:"Rename"}).click();
    assert.equal(await page.locator("#catalog-result").textContent(),"Renamed");
    const actions=page.getByRole("button",{name:"Actions",exact:true});
    await actions.click();
    await page.getByRole("menuitemcheckbox",{name:"Pinned"}).click();
    await page.getByRole("menuitemcheckbox",{name:"Pinned",checked:true}).waitFor();
    const menu=page.getByRole("menu").filter({has:page.getByRole("menuitem",{name:"Export",exact:true})}).first();
    await menu.focus();
    await menu.press("End");
    await menu.press("ArrowRight");
    await page.getByRole("menuitem",{name:"CSV file"}).click();
    assert.equal(await page.locator("#catalog-result").textContent(),"CSV");
    const bar=page.getByRole("menubar");
    await bar.getByRole("menuitem",{name:"File",exact:true}).press("ArrowRight");
    assert.ok(await bar.getByRole("menuitem",{name:"Edit",exact:true}).evaluate(el => el === document.activeElement));
    await page.keyboard.press("ArrowDown");
    await bar.getByRole("menuitem",{name:"Paste"}).waitFor();
    await page.keyboard.press("Escape");
    const contextTarget=page.getByLabel("Context actions",{exact:true}).filter({hasText:"Menu target"});
    await contextTarget.press("Shift+F10");
    const cut=page.getByRole("menuitem",{name:"Cut",exact:true});
    await cut.waitFor();
    await page.keyboard.press("ArrowDown");
    await cut.and(page.locator(":focus")).waitFor();
    await page.keyboard.press("Enter");
    await cut.waitFor({state:"hidden"});
    await contextTarget.click({button:"right"});
    await cut.waitFor();
    await page.keyboard.press("ArrowDown");
    await cut.and(page.locator(":focus")).waitFor();
    await page.keyboard.press("Escape");
    await cut.waitFor({state:"hidden"});
    assert.ok(await contextTarget.evaluate(el=>el===document.activeElement));
    await page.getByRole("button",{name:"Next slide"}).click();
    assert.ok(await page.getByRole("button",{name:"Next slide"}).isDisabled());
    await page.getByRole("button",{name:"Previous slide"}).click();
    const search = page.getByRole("searchbox",{name:"Find command"});
    await search.fill("open");
    await search.press("Enter");
    assert.equal(await page.locator("#catalog-result").textContent(),"open");
    const handle=page.getByRole("separator",{name:"Pane width"});
    await handle.press("ArrowRight");
    assert.equal(await handle.getAttribute("aria-valuenow"),"55");
    await page.getByRole("radio",{name:"Team",exact:true}).check();
    await page.locator("[data-slot=questionnaire]").getByRole("button",{name:"Next"}).click();
    await page.getByRole("textbox",{name:"Team name"}).fill("Atlas");
    await page.getByRole("button",{name:"Submit",exact:true}).click();
    assert.equal(await page.locator("#catalog-result").textContent(),"Atlas");
    await page.getByRole("button",{name:"Name",exact:true}).click();
    await page.getByRole("gridcell",{name:"Ada"}).waitFor();
    await page.getByRole("searchbox",{name:"Filter People"}).fill("Paris");
    await page.getByRole("gridcell",{name:"Zoe"}).waitFor();
    const city=page.getByRole("combobox",{name:"City",exact:true});
    await city.fill("los");
    await city.press("Enter");
    assert.equal(await city.inputValue(),"Los Angeles");
    const tags=page.getByRole("combobox",{name:"Tags",exact:true});
    await tags.fill("rust");
    await page.getByRole("option",{name:"Rust",exact:true}).click();
    await page.getByRole("button",{name:"Remove Rust"}).click();
    await page.getByRole("button",{name:"Remove Rust"}).waitFor({state:"detached"});
    await page.getByRole("button",{name:"Notify",exact:true}).click();
    await page.getByText("Saved successfully",{exact:true}).waitFor();
    await page.getByRole("button",{name:"2026-06-01",exact:true}).click();
    await page.getByRole("dialog",{name:"Choose date"}).waitFor();
    await page.getByRole("dialog",{name:"Choose date"}).getByRole("gridcell").nth(9).click();
    await page.getByRole("dialog",{name:"Choose date"}).waitFor({state:"hidden"});
    assert.notEqual(await page.locator("input[name=date]").getAttribute("value"), "2026-06-01");
    const calendar=page.getByRole("grid",{name:"June 2026"});
    await calendar.getByRole("columnheader",{name:"Week number"}).waitFor();
    await calendar.getByRole("gridcell",{name:"2026-06-01",exact:true}).locator("[tabindex]").press("ArrowRight");
    await page.keyboard.press("Enter");
    assert.equal(await calendar.getByRole("gridcell",{selected:true}).getAttribute("aria-label"),"2026-06-01");
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("Enter");
    assert.equal(await calendar.getByRole("gridcell",{selected:true}).getAttribute("aria-label"),"2026-06-03");
    assert.deepEqual(errors, []);
    console.log(`${style} catalog hydration, theme, SVG, keyboard, focus, form, collection, and overlay checks passed.`);
  } finally { await browser.close(); }
}
main(...process.argv.slice(2)).catch(e => { console.error(e);process.exitCode=1; });
