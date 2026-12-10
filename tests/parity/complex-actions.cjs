const assert = require('node:assert/strict');

module.exports = async (page, family, name) => {
  const id = `${family}/${name}`;
  const cell = page.locator(`[data-case="${id}"]`);
  const button = name => cell.getByRole('button', {name, exact:true});
  if (family === 'chart') {
    const plot = cell.locator('[data-slot="chart"] svg').first();
    assert.ok((await plot.boundingBox()).height > 100);
    const marks = plot.locator('path,rect,circle');
    assert.ok(await marks.evaluateAll(els=>els.some(el=>{
      const b = el.getBoundingClientRect();
      return !el.closest('defs') && b.width > 0 && b.height > 0;
    })), 'a visible plot, not just an empty chart container');
  } else if (family === 'sidebar') {
    const desktop = page.viewportSize(), mobile = {width:390, height:844};
    if (name === 'static') {
      try {
        await page.setViewportSize(mobile);
        await button('Overview').waitFor();
        assert.equal(await page.getByRole('dialog').count(), 0);
      } finally { await page.setViewportSize(desktop); }
      return;
    }
    const gap = cell.locator('[data-slot="sidebar-gap"]');
    const desktopContent = cell.locator('[data-slot=sidebar-container] [data-slot=sidebar-content]');
    await desktopContent.waitFor({state:'attached'});
    const expanded = ['default','floating','inset'].includes(name);
    const width = async ()=>(await gap.boundingBox()).width;
    const before = await width();
    await button('Toggle Sidebar').press('Enter');
    const after = await width();
    assert.ok(expanded ? after < before : after > before);
    await button('Toggle Sidebar').press('Space');
    assert.equal(await width(), before);
    await page.keyboard.press('Control+b');
    assert.equal(await width(), after);
    await page.keyboard.press('Control+b');
    assert.equal(await width(), before);

    // At phone width the Sheet belongs to the viewport, not the transformed
    // preview cell. Exercise both edges and a sidebar without a Rust provider.
    const isolation = await page.addStyleTag({content:`[data-case]{display:none} [data-case="${id}"]{display:block;left:0!important;top:0!important}`});
    const dialog = page.getByRole('dialog', {name:'Sidebar', exact:true});
    const trigger = button('Toggle Sidebar');
    const focus = slot => page.waitForFunction(slot => document.activeElement?.dataset.slot === slot, slot);
    const right = await cell.locator('[data-slot=sidebar-container]').getAttribute('data-side') === 'right';
    try {
      await trigger.press('Enter'); // the resized desktop must retain this non-default state
      await page.setViewportSize(mobile);
      await gap.waitFor({state:'hidden'});
      // CSS can hide the gap before the responsive handler switches this
      // trigger to mobile. Both implementations remove the desktop content.
      await desktopContent.waitFor({state:'detached'});
      assert.equal(await dialog.count(), 0);
      await trigger.press('Enter');
      await dialog.waitFor();
      const panel = page.locator('[data-mobile=true] [data-slot=sheet-content]:visible');
      assert.deepEqual(await panel.boundingBox(), {x:right ? 97.5 : 0, y:0, width:292.5, height:844});
      await focus('sheet');
      await page.keyboard.press('Tab');
      await focus('sidebar-menu-button');
      await page.keyboard.press('Tab');
      await focus('sheet-close');
      await page.keyboard.press('Tab');
      await focus('sidebar-menu-button');
      await page.keyboard.press('Shift+Tab');
      await focus('sheet-close');
      await page.keyboard.press('Escape');
      await dialog.waitFor({state:'hidden'});
      await focus('sidebar-trigger');
      await trigger.click();
      await dialog.waitFor();
      await page.mouse.click(right ? 5 : 385, mobile.height / 2);
      await dialog.waitFor({state:'hidden'});
      await focus('sidebar-trigger');

      await trigger.click();
      await dialog.waitFor();
      await page.setViewportSize(desktop);
      await dialog.waitFor({state:'hidden'});
      await cell.locator('[data-slot=sidebar-container]').waitFor();
      assert.equal(await width(), after);
      await page.setViewportSize(mobile);
      await dialog.getByRole('button', {name:'Close'}).click(); // mobile was still open
      await dialog.waitFor({state:'hidden'});
    } finally {
      await page.setViewportSize(desktop);
      await isolation.evaluate(el=>el.remove());
    }
  } else if (family === 'questionnaire') {
    const progress = cell.getByRole('progressbar', {name:'Questionnaire progress'});
    assert.equal(await progress.getAttribute('aria-valuenow'), '1');
    assert.equal(await button('Previous').count(), 0);
    await button('Next').click();
    await cell.getByRole('alert').waitFor();
    if (name === 'text') await cell.getByRole('textbox', {name:'Team name'}).fill('Atlas');
    else {
      const options = cell.getByRole(name === 'single' ? 'radio' : 'checkbox');
      await options.first().check();
      await options.last().check();
      assert.equal(await options.first().isChecked(), name === 'multiple');
    }
    await button('Next').click();
    assert.equal(await progress.getAttribute('aria-valuenow'), '2');
    await button('Previous').click();
    if (name === 'multiple') {
      assert.ok(await cell.getByRole('checkbox', {name:'Plus'}).isChecked());
      await button('Skip').click();
    } else await button('Next').click();
    await cell.getByRole('textbox', {name:'Notes'}).fill('Done');
    await button('Submit').click();
    assert.equal(await cell.locator('output').textContent(), {text:'Atlas,Done',single:'Pro,Done',multiple:'Done'}[name]);
  } else if (family === 'message-scroller') {
    const region = cell.getByRole('region', {name:'Messages'});
    assert.equal(await region.getByRole('log').getAttribute('aria-relevant'),'additions');
    if (name === 'short') {
      const inactive = cell.locator('[data-slot="message-scroller-button"]');
      // Inert controls cannot receive focus even if the underlying React Aria
      // button normalizes tabIndex to 0.
      assert.ok(await inactive.evaluate(el=>{el.focus(); return el.inert && document.activeElement !== el;}));
      return;
    }
    const start = name === 'to-start';
    const scroller = cell.locator('[data-slot="message-scroller-button"]');
    if (name === 'overflow') {
      assert.equal(await scroller.getAttribute('data-active'), 'false');
      await region.evaluate(el=>el.scrollTop=0);
    }
    await button(start ? 'Scroll to start' : 'Scroll to end').click();
    await page.waitForFunction(([id,start])=>{
      const el=document.querySelector(`[data-case="${id}"] [data-slot=message-scroller-viewport]`);
      return start ? el.scrollTop === 0 : el.scrollHeight - el.clientHeight - el.scrollTop <= 1;
    }, [id,start]);
    // The intersection observer can update after the scroll offset changes.
    await scroller.and(page.locator('[data-active=false]')).waitFor({state:'attached'});
  } else if (family === 'toast' || family === 'sonner') {
    // A library may render a second, visually hidden announcement. Inspect
    // the visible notification (and its dismiss button), not the live region.
    const notices = cell.locator(family==='sonner' ? '[data-sonner-toast]' : '[data-slot="toast"]');
    await notices.first().waitFor();
    assert.ok((await notices.first().innerText()).includes('Event created'));
    if (name === 'with-description') assert.ok((await notices.first().innerText()).includes('Sunday, December 3 at 9:00 AM'));
    if (family === 'toast' || name === 'with-description') {
      await notices.first().hover();
      await notices.first().getByRole('button',{name:'Close toast'}).click();
      await notices.first().waitFor({state:'detached'});
    }
    const count = await notices.count();
    await button('Show Toast').click();
    await notices.nth(count).waitFor();
    if (family === 'toast') {
      // Multiple independent providers share the page, so F6 may target either
      // live viewport. Focus this provider's notice to verify Escape dismissal.
      await page.keyboard.press('F6');
      assert.equal(await page.evaluate(()=>document.activeElement?.dataset.slot), 'toast-viewport');
      const dialog = cell.getByRole('dialog',{name:'Event created'});
      await dialog.press('Escape');
      await dialog.waitFor({state:'detached'});
    }
  }
};
