const assert = require('node:assert/strict');
module.exports = async (page, family, name, capture) => {
  if (!name.startsWith('api-')) return;
  const root = page.locator(`[data-case="${family}/${name}"]`);
  const role = (role, label) => root.getByRole(role, {name:label, exact:true});
  const snap = async label => { if (capture) await capture(label); };
  const focused = loc => loc.evaluate(el => el === document.activeElement);
  const output = async expected => assert.equal(await root.locator('output').textContent(), String(expected));
  const payload = async expected => assert.deepEqual(JSON.parse(await root.locator('[data-callback-payload]').textContent()), expected);
  if ((family === 'collapsible' || family === 'trace') && name === 'api-controlled') {
    const trigger = role('button','Details');
    await output(0);
    await payload(null);
    await trigger.click();
    assert.equal(await trigger.getAttribute('aria-expanded'), 'false');
    await output(1);
    await payload(true);
    await snap('rejected');
    await role('button','Set open').click();
    assert.equal(await trigger.getAttribute('aria-expanded'), 'true');
    await output(1);
    await payload(true);
    await snap('programmatic-open');
    await trigger.click();
    assert.equal(await trigger.getAttribute('aria-expanded'), 'true');
    await output(2);
    await payload(false);
    await snap('rejected-collapse');
  } else if (family === 'collapsible' && (name.startsWith('api-composed-') || name === 'api-factory-unmount')) {
    await role('textbox','Draft').fill('Saved draft');
    await role('button','Details').click();
    assert.equal(await role('button','Details').getAttribute('aria-expanded'), 'false');
    assert.equal(await root.locator('input').count(), name.endsWith('keep') ? 1 : 0);
    await snap('closed');
    await role('button','Details').click();
    assert.equal(await role('textbox','Draft').inputValue(), name.endsWith('keep') ? 'Saved draft' : '');
    await snap('reopened');
  } else if (family === 'accordion' && ['api-controlled','api-required-single','api-disabled'].includes(name)) {
    const one = role('button','one'), two = role('button','two'), three = role('button','three');
    if (name === 'api-disabled') {
      for (const trigger of [one,two,three]) assert.ok(await trigger.isDisabled());
      await snap('disabled');
      return;
    }
    if (name === 'api-controlled') {
      await output(0);
      await payload(null);
      await two.click();
      assert.equal(await one.getAttribute('aria-expanded'), 'true');
      assert.equal(await two.getAttribute('aria-expanded'), 'false');
      await output(1);
      await payload(['two']);
      await snap('rejected');
      await role('button','Set two').click();
      assert.equal(await two.getAttribute('aria-expanded'), 'true');
      assert.equal(await one.getAttribute('aria-expanded'), 'false');
      await output(1);
      await payload(['two']);
      await snap('programmatic-two');
      await two.click();
      assert.equal(await two.getAttribute('aria-expanded'), 'true');
      assert.equal(await one.getAttribute('aria-expanded'), 'false');
      await output(2);
      await payload([]);
      await snap('rejected-collapse');
    } else {
      await one.click();
      assert.equal(await one.getAttribute('aria-expanded'), 'true');
      const box = await two.boundingBox();
      await two.click();
      assert.equal(await two.getAttribute('aria-expanded'), 'true');
      assert.equal(await one.getAttribute('aria-expanded'), 'false');
      // Collapse moves this trigger away from the stationary pointer. Refresh
      // WebKit's native hit testing without changing the final pointer position.
      await page.mouse.move(box.x+box.width/2+1,box.y+box.height/2);
      await page.mouse.move(box.x+box.width/2,box.y+box.height/2);
      await snap('required-two');
    }
    await one.focus();
    await one.press('ArrowDown'); assert.ok(await focused(two));
    await two.press('End'); assert.ok(await focused(three));
    await three.press('Home'); assert.ok(await focused(one));
    await one.press('ArrowUp'); assert.ok(await focused(three));
    await snap('keyboard-last');
  } else if (family === 'tabs' && name.startsWith('api-manual-')) {
    const one = role('tab','One'), two = role('tab','Two');
    assert.equal(await root.locator('[data-slot=tabs-content]:visible').count(), 1);
    await role('textbox','Draft').fill('Saved draft');
    await one.focus();
    await one.press('ArrowRight');
    assert.ok(await focused(two));
    assert.equal(await one.getAttribute('aria-selected'), 'true');
    assert.equal(await two.getAttribute('aria-selected'), 'false');
    await snap('manual-focus');
    await two.press('Enter');
    assert.equal(await two.getAttribute('aria-selected'), 'true');
    assert.equal(await root.locator('input').count(), name.endsWith('keep') ? 1 : 0);
    assert.equal(await root.locator('[data-slot=tabs-content]:visible').count(), 1);
    assert.ok(await root.getByText('Second panel', {exact:true}).isVisible());
    await snap('second-selected');
    await one.click();
    assert.equal(await role('textbox','Draft').inputValue(), name.endsWith('keep') ? 'Saved draft' : '');
    await snap('draft-returned');
  } else if (family === 'tabs' && name === 'api-controlled') {
    const one = role('tab','One'), two = role('tab','Two');
    await output(0);
    await payload(null);
    await two.click();
    assert.equal(await one.getAttribute('aria-selected'), 'true');
    assert.equal(await two.getAttribute('aria-selected'), 'false');
    await output(1);
    await payload('two');
    await snap('rejected');
    await role('button','Set two').click();
    assert.equal(await two.getAttribute('aria-selected'), 'true');
    assert.equal(await one.getAttribute('aria-selected'), 'false');
    await output(1);
    await payload('two');
    await snap('programmatic-two');
    await one.click();
    assert.equal(await two.getAttribute('aria-selected'), 'true');
    assert.equal(await one.getAttribute('aria-selected'), 'false');
    await output(2);
    await payload('one');
    await snap('rejected-return');
  } else if (family === 'radio-group' && ['api-dynamic-disabled','api-required','api-read-only','api-no-loop'].includes(name)) {
    const ground = role('radio','Ground'), air = role('radio','Air');
    if (name === 'api-dynamic-disabled') {
      assert.equal(await role('radiogroup','Delivery').getAttribute('aria-orientation'),'horizontal');
      await role('button','Disable').click();
      assert.ok(await ground.isDisabled()); assert.ok(await air.isDisabled());
      await air.evaluate(el=>el.click());
      assert.ok(await ground.isChecked()); assert.ok(!await air.isChecked());
      assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[]);
      await snap('disabled-after-mount');
      await role('button','Disable').click();
      await air.press('Space');
      assert.ok(await air.isChecked());
      assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[['delivery','air']]);
      await snap('reenabled');
    } else if (name === 'api-required') {
      assert.ok(!await root.locator('form').evaluate(el=>el.checkValidity()));
      await ground.press('Space');
      assert.ok(await ground.isChecked());
      assert.ok(await root.locator('form').evaluate(el=>el.checkValidity()));
      await snap('required-selected');
    } else if (name === 'api-read-only') {
      await air.press('Space');
      assert.ok(await ground.isChecked()); assert.ok(!await air.isChecked());
      await snap('read-only');
    } else {
      await ground.focus(); await ground.press('ArrowLeft'); assert.ok(await focused(ground));
      await ground.press('ArrowRight'); assert.ok(await focused(air)); assert.ok(await air.isChecked());
      await air.press('ArrowRight'); assert.ok(await focused(air));
      await snap('no-wrap-edge');
    }
  } else if (family === 'slider' && name === 'api-separation-form') {
    const inputs = root.getByRole('slider');
    await output(0);
    await payload(null);
    assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[['low','20'],['high','80']]);
    const thumb = root.locator('[data-slot=slider-thumb]').first();
    const box = await thumb.boundingBox();
    const track = await root.locator('[data-slot=slider-track]').boundingBox();
    const start = box.x+box.width/2, end = track.x+track.width*0.95;
    await page.mouse.move(start,box.y+box.height/2);
    await page.mouse.down();
    // Drag past the neighbor outside the root, exercising separation and
    // window-level tracking together. Render each accepted position before
    // sending the next pointer event.
    for (let step=1;step<=12;step++) {
      await page.mouse.move(start+(end-start)*step/12,box.y+box.height+60);
      await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
    }
    await output(0);
    await payload(null);
    assert.equal(await inputs.first().inputValue(),'70');
    assert.equal(await inputs.nth(1).inputValue(),'80');
    assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[['low','70'],['high','80']]);
    await snap('neighbor-separated-drag');
    await page.mouse.up();
    await output(1);
    await payload([70,80]);
    assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[['low','70'],['high','80']]);
    await snap('separated-committed');
  } else if (family === 'slider' && name === 'api-disabled-form') {
    assert.ok(await root.getByRole('slider').first().isDisabled());
    assert.ok(await root.getByRole('slider').nth(1).isDisabled());
    assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[]);
    await snap('disabled-named-thumbs');
  } else if (family === 'slider' && name === 'api-inverted') {
    const input = root.getByRole('slider');
    await input.press('ArrowRight');
    assert.equal(await input.inputValue(),'19');
    await snap('inverted-keyboard');
    const track = await root.locator('[data-slot=slider-track]').boundingBox();
    await page.mouse.click(track.x+track.width*0.25,track.y+track.height/2);
    assert.ok(Number(await input.inputValue()) >= 74 && Number(await input.inputValue()) <= 76);
    await snap('inverted-pointer');
  } else if (family === 'slider' && name === 'api-commit') {
    const inputs = root.getByRole('slider');
    await output(0);
    await payload(null);
    assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[['low','20'],['high','80']]);
    await inputs.first().press('ArrowRight');
    assert.equal(await inputs.first().inputValue(),'21');
    assert.equal(await inputs.nth(1).inputValue(),'80');
    await output(1);
    await payload([21,80]);
    assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[['low','21'],['high','80']]);
    await snap('keyboard-commit');
    const thumb = root.locator('[data-slot=slider-thumb]').first();
    const box = await thumb.boundingBox();
    const track = await root.locator('[data-slot=slider-track]').boundingBox();
    await page.mouse.move(box.x+box.width/2, box.y+box.height/2);
    await page.mouse.down();
    await page.mouse.move(track.x+track.width*0.4,box.y+box.height/2,{steps:8});
    await output(1);
    await payload([21,80]);
    const accepted = [Number(await inputs.first().inputValue()),Number(await inputs.nth(1).inputValue())];
    assert.ok(accepted[0] > 21 && accepted[0] < 80);
    assert.equal(accepted[1],80);
    assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[['low',String(accepted[0])],['high','80']]);
    await page.mouse.up();
    await output(2);
    await payload(accepted);
    assert.equal(Number(await inputs.first().inputValue()),accepted[0]);
    assert.equal(Number(await inputs.nth(1).inputValue()),accepted[1]);
    assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[['low',String(accepted[0])],['high','80']]);
    await snap('pointer-commit');
    const moved = await thumb.boundingBox();
    await page.mouse.move(moved.x+moved.width/2,moved.y+moved.height/2);
    await page.mouse.down();
    // Leave the root on both axes. Clamp to a known endpoint rather than
    // assuming delta-based and absolute pointer mapping round the midpoint
    // identically. A root-only listener loses both this drag and its commit.
    await page.mouse.move(track.x-20,track.y+track.height+60,{steps:8});
    // Pointer delivery and React's input update need not finish in the same
    // task. Keep holding the thumb until the endpoint renders, before checking
    // that neither the commit count nor its payload changed during the drag.
    await page.waitForFunction(id=>document.querySelector(`[data-case="${id}"] input[type=range]`).value==='0',`${family}/${name}`);
    assert.equal(await inputs.first().inputValue(),'0');
    assert.equal(await inputs.nth(1).inputValue(),'80');
    await output(2);
    await payload(accepted);
    assert.deepEqual(await root.locator('form').evaluate(el=>[...new FormData(el)]),[['low','0'],['high','80']]);
    await page.mouse.up();
    await output(3);
    await payload([0,80]);
    await page.mouse.move(0,0);
    await output(3);
    await snap('outside-root-commit');
  } else if (family === 'toggle' && name === 'api-press-type') {
    const toggle = role('button','Bold');
    assert.equal(await toggle.getAttribute('type'),'button');
    await toggle.press('Space'); await output('1:keyboard');
    assert.equal(await toggle.getAttribute('aria-pressed'),'true');
    await snap('keyboard-pressed');
    await toggle.click(); await output('2:mouse');
    assert.equal(await toggle.getAttribute('aria-pressed'),'false');
    await snap('pointer-released');
  } else if (family === 'toggle' && name === 'api-submit') {
    const toggle = role('button','Submit');
    assert.equal(await toggle.getAttribute('type'),'submit');
    await toggle.click(); await output(1);
    assert.ok(await focused(toggle));
    assert.ok(!await toggle.evaluate(el=>el.matches(':focus-visible')));
    await snap('submitted');
  } else if (family === 'toggle-group' && ['api-loop','api-no-roving'].includes(name)) {
    const left = root.locator('[data-slot=toggle-group-item]').filter({hasText:'Left'});
    const right = root.locator('[data-slot=toggle-group-item]').filter({hasText:'Right'});
    await left.focus(); await left.press('ArrowRight');
    if (name === 'api-loop') {
      assert.ok(await focused(right));
      await right.press('ArrowRight'); assert.ok(await focused(left));
    } else {
      assert.ok(await focused(left));
      await left.press('Tab'); assert.ok(await focused(right));
    }
    await snap('focus-policy');
  } else if (family === 'direction' && name === 'api-nearest-scope') {
    assert.equal(await root.getByText('rtl:ar',{exact:true}).getAttribute('dir'),'rtl');
    assert.equal(await root.getByText('ltr:en-US',{exact:true}).getAttribute('dir'),'ltr');
    await snap('nearest-scopes');
  } else if (family === 'label' && ['api-context','api-nested'].includes(name)) {
    for (const text of name === 'api-context' ? ['Scoped','Explicit'] : ['Nested']) {
      const label = root.locator('label').filter({hasText:text});
      await label.click();
      assert.ok(await focused(root.getByLabel(text,{exact:true})));
      await snap(`focus-${text.toLowerCase()}`);
    }
  }
};
