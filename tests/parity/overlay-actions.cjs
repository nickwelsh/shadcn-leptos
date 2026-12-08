const assert = require('node:assert/strict');

const families = ['popover','hover-card','tooltip','dropdown-menu','context-menu','menubar'];
const named = (scope, role, name) => scope.getByRole(role, {name,exact:true});

// Reference popovers are portalled to document.body. Start at the case's
// trigger, then find the visible surface by its role and identifying content.
async function open(page, family, name) {
  const cell = page.locator(`[data-case="${family}/${name}"]`);
  let surface;
  if (family === 'select') {
    await cell.locator('[data-slot=select-trigger]').press('ArrowDown');
    surface = page.getByRole('listbox',{name:'Fruit'});
    await surface.getByRole('option',{name:'Apple'}).and(page.locator(':focus')).waitFor();
  } else if (family === 'popover') {
    const title = `Delivery ${name}`;
    await named(cell,'button',title).press('Enter');
    surface = named(page,'dialog',title);
  } else if (family === 'tooltip' || family === 'hover-card') {
    const tooltip = family === 'tooltip';
    // React Aria ignores synthetic hover while the last interaction was a
    // keypress. Approach the control with the mouse, as a user would.
    await page.mouse.move(0,0);
    await page.mouse.move(2,2);
    await named(cell,'button',tooltip ? 'Quick save' : 'Preview author').hover();
    surface = tooltip ? named(page,'tooltip','Save the document') : named(page,'dialog','Author preview');
  } else if (family === 'menubar') {
    await named(cell,'menuitem','File').press('ArrowDown');
    surface = page.getByRole('menu').filter({has:named(page,'menuitem','New document')});
  } else {
    const context = family === 'context-menu';
    const button = named(cell,'button',`${context ? 'Canvas' : 'Actions'} ${name}`);
    if (context) await button.click({button:'right'});
    else await button.press('ArrowDown');
    const [role,item] = {actions:['menuitem','Rename'],submenu:['menuitem','Export'],multiple:['menuitemcheckbox','Pin'],single:['menuitemradio','List']}[name];
    surface = page.getByRole('menu').filter({has:named(page,role,item)});
  }
  await surface.waitFor({state:'visible'});
  return surface;
}

module.exports = async (page, family, name) => {
  if (!families.includes(family)) return;
  // The baseline sheet freezes animations. Portal exit transitions must be
  // allowed to finish before starting the next case.
  const motion = await page.addStyleTag({content:'*,*::before,*::after{animation-duration:1ms!important;animation-play-state:running!important}'});
  try {
    const cell = page.locator(`[data-case="${family}/${name}"]`);
    let surface = await open(page,family,name);
    if (family === 'popover') {
      assert.equal(await surface.getByRole('heading',{level:3}).textContent(),'Delivery estimate');
      assert.ok(await surface.getByText('Two business days').isVisible());
      await page.keyboard.press('Escape');
      await surface.waitFor({state:'hidden'});
      await named(cell,'button',`Delivery ${name}`).and(page.locator(':focus')).waitFor();
    } else if (family === 'hover-card') {
      await surface.getByRole('link',{name:'Author biography'}).hover();
      assert.ok(await surface.isVisible());
      // A hover-opened preview need not have keyboard focus. Move out of
      // the preview rather than sending Escape to an unrelated control.
      await page.mouse.move(0,0);
      await surface.waitFor({state:'hidden'});
    } else if (family === 'tooltip') {
      const trigger = named(cell,'button','Quick save');
      assert.ok((await trigger.getAttribute('aria-describedby')).split(' ').includes(await surface.getAttribute('id')));
      await page.keyboard.press('Escape');
      await surface.waitFor({state:'hidden'});
    } else if (family === 'menubar') {
      await page.keyboard.press('Escape');
      await surface.waitFor({state:'hidden'});
      await named(cell,'menuitem','File').press('ArrowRight');
      assert.ok(await named(cell,'menuitem','Edit').evaluate(el=>el.matches(':focus')));
      await page.keyboard.press('ArrowDown');
      const undo = named(page,'menuitem','Undo');
      await undo.click();
      await undo.waitFor({state:'hidden'});
    } else if (name === 'actions') {
      assert.ok(await named(surface,'menuitem','Archive').isDisabled());
      assert.equal(await named(surface,'menuitem','Delete').getAttribute('data-variant'),'destructive');
      await page.keyboard.press('Escape');
      await surface.waitFor({state:'hidden'});
      surface = await open(page,family,name);
      await named(surface,'menuitem','Rename').click();
      await surface.waitFor({state:'hidden'});
    } else if (name === 'multiple') {
      const pin = named(surface,'menuitemcheckbox','Pin');
      assert.equal(await pin.getAttribute('aria-checked'),'true');
      await pin.click();
      assert.equal(await pin.getAttribute('aria-checked'),'false');
      await pin.press('Space');
      assert.equal(await pin.getAttribute('aria-checked'),'true');
      await page.keyboard.press('Escape');
      await surface.waitFor({state:'hidden'});
    } else if (name === 'single') {
      await named(surface,'menuitemradio','Grid').click();
      await surface.waitFor({state:'hidden'});
      surface = await open(page,family,name);
      assert.equal(await named(surface,'menuitemradio','Grid').getAttribute('aria-checked'),'true');
      assert.equal(await named(surface,'menuitemradio','List').getAttribute('aria-checked'),'false');
      await page.keyboard.press('Escape');
      await surface.waitFor({state:'hidden'});
    } else if (name === 'submenu') {
      const trigger = named(surface,'menuitem','Export');
      const pdf = named(page,'menuitem','PDF document');
      if (family === 'dropdown-menu') {
        await trigger.press('ArrowRight');
        await pdf.waitFor();
        await page.keyboard.press('ArrowLeft');
        await pdf.waitFor({state:'hidden'});
      }
      await trigger.hover();
      await pdf.click();
      await surface.waitFor({state:'hidden'});
    }
  } finally { await motion.evaluate(el=>el.remove()); }
};

module.exports.open = open;
