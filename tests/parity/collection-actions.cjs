const assert = require('node:assert/strict');

module.exports = async (page, family, caseName) => {
  const scope = page.locator(`[data-case="${family}/${caseName}"]`);
  const slot = name => scope.locator(`[data-slot="${name}"]`);
  if (family === 'carousel' && ['horizontal','vertical','single-slide'].includes(caseName)) {
    const prev = scope.getByRole('button', {name:'Previous slide'});
    const next = scope.getByRole('button', {name:'Next slide'});
    assert.ok(await prev.isDisabled());
    if (caseName === 'single-slide') { assert.ok(await next.isDisabled()); return; }
    await next.click();
    await prev.press('ArrowRight');
    await scope.getByRole('button',{name:'Next slide',disabled:true}).waitFor();
    // A changed index alone isn't enough: the last slide must actually be in view.
    const viewport = slot('carousel-content');
    await page.waitForFunction(el => {
      const outer = el.getBoundingClientRect();
      const inner = el.querySelector('[data-slot=carousel-item]:last-child').getBoundingClientRect();
      const x = (outer.left + outer.right) / 2, y = (outer.top + outer.bottom) / 2;
      return x >= inner.left && x <= inner.right && y >= inner.top && y <= inner.bottom;
    }, await viewport.elementHandle());
    await prev.click();
    await next.press('ArrowLeft');
    await scope.getByRole('button',{name:'Previous slide',disabled:true}).waitFor();
    await page.waitForFunction(el => {
      const viewport = el.getBoundingClientRect(), slide = el.firstElementChild.firstElementChild.getBoundingClientRect();
      return Math.abs(viewport.right-slide.right)<1 && Math.abs(viewport.bottom-slide.bottom)<1;
    }, await viewport.elementHandle());
    await viewport.scrollIntoViewIfNeeded();
    const box = await viewport.boundingBox(), vertical = caseName === 'vertical';
    await page.mouse.move(box.x + box.width * (vertical ? .5 : .9), box.y + box.height * (vertical ? .9 : .5));
    await page.mouse.down();
    await page.mouse.move(box.x + box.width * (vertical ? .5 : .1), box.y + box.height * (vertical ? .1 : .5), {steps:12});
    await page.mouse.up();
    await scope.getByRole('button',{name:'Previous slide',disabled:false}).waitFor();
  }
  if (family === 'pagination' && caseName === 'controlled') {
    const current = scope.locator('[aria-current="page"]');
    const next = scope.getByRole('link',{name:'Go to next page'});
    const prev = scope.getByRole('link',{name:'Go to previous page'});
    assert.equal(await current.textContent(), '1');
    assert.ok(await prev.isDisabled());
    await next.click();
    assert.equal(await current.textContent(), '2');
    await scope.getByRole('link',{name:'Page 3',exact:true}).press('Enter');
    assert.equal(await current.textContent(), '3');
    assert.ok(await next.isDisabled());
    await prev.click();
    assert.equal(await current.textContent(), '2');
  }
  if (family === 'navigation-menu' && caseName.startsWith('align-')) {
    const trigger = scope.getByRole('button',{name:'Products'});
    await trigger.press('Enter');
    await scope.getByRole('button',{name:'Products',expanded:true}).waitFor();
    // The reference portals its content outside the case. Exercise dismissal
    // through the originating trigger; do not query another case's popup.
    await page.keyboard.press('Escape');
    await scope.getByRole('button',{name:'Products',expanded:false}).waitFor();
    assert.equal(await scope.getByRole('link',{name:'Docs'}).getAttribute('aria-current'),'page');
  }
  if (family === 'resizable') {
    const vertical = caseName.startsWith('vertical-');
    const handle = scope.getByRole('separator',{name:'Resize panes'});
    assert.equal(await handle.getAttribute('aria-orientation'),vertical ? 'horizontal' : 'vertical');
    assert.equal(Number(await handle.getAttribute('aria-valuenow')),40);
    await handle.press(vertical ? 'ArrowDown' : 'ArrowRight');
    assert.equal(Number(await handle.getAttribute('aria-valuenow')),45);
    if (caseName.endsWith('-grip')) {
      await handle.scrollIntoViewIfNeeded();
      const {x,y,width,height} = await handle.boundingBox();
      const cx = x + width / 2, cy = y + height / 2;
      const panel = slot('resizable-panel').first();
      const before = await panel.boundingBox();
      await page.mouse.move(cx,cy); await page.mouse.down();
      await page.mouse.move(cx + (vertical ? 0 : 24), cy + (vertical ? 24 : 0), {steps:4});
      await page.mouse.up();
      const dim = vertical ? 'height' : 'width';
      assert.ok((await panel.boundingBox())[dim] >= before[dim] + 18, 'drag enlarged first panel');
    }
  }
  if (family === 'slider' && caseName !== 'implicit') {
    const thumbs = scope.getByRole('slider');
    const range = caseName.includes('-range');
    assert.equal(await thumbs.count(),range ? 2 : 1);
    if (caseName.endsWith('-disabled')) {
      for (const thumb of await thumbs.all()) assert.ok(await thumb.isDisabled());
      return;
    }
    const first = thumbs.first();
    await first.press(caseName.startsWith('vertical') ? 'ArrowUp' : 'ArrowRight');
    assert.equal(await first.inputValue(),'25');
    await first.press('End');
    assert.equal(await first.inputValue(),range ? '40' : '50');
    if (range) assert.equal(await thumbs.last().inputValue(),'40','thumbs cannot cross');
  }
  if (family === 'input-otp') {
    const input = scope.getByRole('textbox',{name:'Verification code'});
    const slots = slot('input-otp-slot');
    if (caseName === 'disabled') { assert.ok(await input.isDisabled()); return; }
    if (caseName === 'filled') {
      assert.equal(await input.inputValue(),'2841');
      assert.deepEqual(await slots.allTextContents(),['2','8','4','1']);
      return;
    }
    await input.pressSequentially('27');
    assert.deepEqual(await slots.allTextContents(),['2','7','','','','']);
    await slots.nth(2).and(scope.locator('[data-active=true]')).waitFor();
    await input.press('Backspace');
    assert.equal(await input.inputValue(),'2');
    await input.fill('394827');
    assert.equal((await slots.allTextContents()).join(''),'394827');
  }
};
