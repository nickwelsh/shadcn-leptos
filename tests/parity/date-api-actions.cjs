const assert = require('node:assert/strict');
module.exports = async (page, family, name, capture) => {
  if (!name.startsWith('api-')) return;
  const scope = page.locator(`[data-case="${family}/${name}"]`);
  const refreshDatePointerHover = async () => {
    const point=await page.evaluate(()=>window.__parityPointer);
    // The localized editor uses only keys. Never invent a pointer for it.
    if (!point) return;
    const active=await page.evaluateHandle(()=>document.activeElement);
    const focusVisible=await active.evaluate(el=>el.matches(':focus-visible'));
    try {
      await page.mouse.move(point.x+1,point.y);
      await page.mouse.move(point.x,point.y);
      assert.deepEqual(await page.evaluate(()=>window.__parityPointer),point,'hover refresh returns to the actual current pointer position');
      assert.ok(await active.evaluate((el,visible)=>el===document.activeElement && el.matches(':focus-visible')===visible,focusVisible),'hover refresh preserves focus and its keyboard cue');
    } finally { await active.dispose(); }
  };
  if (family === 'date-picker') {
    await page.evaluate(()=>{
      for (const type of ['pointermove','pointerdown']) document.addEventListener(type,event=>{
        if (event.isTrusted) window.__parityPointer={x:event.clientX,y:event.clientY};
      },true);
    });
    if (capture) {
      // Popup inertness and relocation can leave stationary WebKit hover stale.
      // Keep the real pointer position and focus identical before comparing.
      const screenshot=capture;
      capture=async label=>{await refreshDatePointerHover();await screenshot(label);};
    }
  }
  // React Aria labels include selection/today context. Both implementations
  // expose the day number in the cell, and outside-month duplicates are inert.
  const cell = (month, date) => scope.getByRole('grid').nth(month-6).getByRole('gridcell').filter({hasText:new RegExp(`^${date}$`)}).filter({hasNot:page.locator('[data-outside-month=true]')}).first();
  const chooseCaption = async (root, label, option) => {
    const trigger = root.locator('[data-slot=select-trigger]').nth(label === 'Month' ? 0 : 1);
    await trigger.press('ArrowDown');
    const list = page.getByRole('listbox');
    await list.waitFor({state:'visible'});
    const labels = (await list.getByRole('option').allTextContents()).map(text=>text.trim());
    const index = labels.findIndex(text=>option instanceof RegExp ? option.test(text) : text === option);
    assert.ok(index >= 0, `${label} option ${option} is in the displayed list: ${labels.join(', ')}`);
    await page.keyboard.press('Home');
    for (let i=0;i<index;i++) await page.keyboard.press('ArrowDown');
    if (capture) {
      // Chromium rasterizes otherwise identical absolute and fixed popup
      // shadows differently over text. Use the same compositor path on both
      // pages, retaining their geometry, shadows, and exact pixel comparison.
      await list.evaluate(el => el.closest('[data-slot="select-content"]').style.willChange = 'transform');
      await capture(`${label.toLowerCase()}-dropdown-keyboard-focused`);
    }
    await page.keyboard.press('Enter');
    await list.waitFor({state:'hidden'});
    assert.equal((await trigger.textContent()).trim(),labels[index]);
  };
  if (family === 'calendar' && name === 'api-controlled') {
    await cell(6,16).click();
    assert.equal(await scope.locator('[data-selection]').textContent(),'16');
    assert.equal(await cell(6,15).getAttribute('aria-selected'),'true');
    assert.notEqual(await cell(6,16).getAttribute('aria-selected'),'true');
    await scope.getByRole('button',{name:'Set date'}).click();
    assert.equal(await cell(6,20).getAttribute('aria-selected'),'true');
    await scope.getByRole('button',{name:/^Next/}).first().click();
    assert.equal(await scope.locator('[data-focus-proposal]').textContent(),'2026-7-15');
    assert.equal(await scope.locator('[data-focus]').textContent(),'2026-6-15');
    assert.match(await scope.getByRole('grid').getAttribute('aria-label'),/June 2026/);
    assert.equal(await scope.getByRole('grid').locator('[tabindex="0"]').textContent(),'15');
    if (capture) await capture('focus-proposal-rejected');
    await scope.getByRole('button',{name:'Accept proposed focus'}).click();
    assert.equal(await scope.locator('[data-focus]').textContent(),'2026-7-15');
    assert.match(await scope.getByRole('grid').getAttribute('aria-label'),/July 2026/);
    assert.equal(await scope.getByRole('grid').locator('[tabindex="0"]').textContent(),'15');
    if (capture) await capture('focus-proposal-accepted');
    await scope.getByRole('button',{name:'Set focus',exact:true}).click();
    assert.equal(await scope.locator('[data-focus]').textContent(),'2026-8-10');
    assert.equal(await scope.locator('[data-focus-proposal]').textContent(),'2026-7-15');
    assert.match(await scope.getByRole('grid').getAttribute('aria-label'),/August 2026/);
    assert.equal(await scope.getByRole('grid').locator('[tabindex="0"]').textContent(),'10');
    assert.equal(await scope.locator('[data-selection]').textContent(),'16');
    if (capture) await capture('focus-set-programmatically');
  } else if (family === 'calendar' && name === 'api-disjoint') {
    await cell(6,18).click();
    assert.equal(await cell(6,15).getAttribute('aria-selected'),'true');
    assert.equal(await cell(6,18).getAttribute('aria-selected'),'true');
    await cell(6,15).click();
    assert.notEqual(await cell(6,15).getAttribute('aria-selected'),'true');
  } else if (family === 'calendar' && name === 'api-controlled-range') {
    const grid=scope.getByRole('grid');
    const selected=()=>grid.getByRole('gridcell',{selected:true}).allTextContents();
    assert.deepEqual(await selected(),['15','16','17']);
    assert.equal(await scope.locator('[data-slot=select-trigger]').count(),2);
    assert.equal(await grid.locator('strong:visible').count(),30);
    // June 2026 begins on Monday: May 31 is an outside-day content node.
    // Rust hides the cell; the reference hides its renderCell content.
    const outside=grid.locator('strong, span').filter({hasText:/^31$/});
    assert.equal(await outside.count(),1);
    assert.equal(await outside.isVisible(),false);
    if (capture) await capture('range-custom-days-outside-hidden');
    await cell(6,20).click();
    await cell(6,22).click();
    assert.equal(await scope.locator('[data-range-proposal]').textContent(),'6-20:6-22');
    assert.deepEqual(await selected(),['15','16','17']);
    if (capture) await capture('range-proposal-rejected');
    await scope.getByRole('button',{name:'Accept proposed range'}).click();
    assert.deepEqual(await selected(),['20','21','22']);
    if (capture) await capture('range-proposal-accepted');
    await scope.getByRole('button',{name:'Set range',exact:true}).click();
    assert.deepEqual(await selected(),['25','26','27']);
    assert.equal(await scope.locator('[data-range-proposal]').textContent(),'6-20:6-22');
    if (capture) await capture('range-set-programmatically');
    await chooseCaption(scope,'Month',/^Feb(?:ruary)?$/);
    assert.equal(await scope.locator('[data-focus]').textContent(),'2026-2');
    assert.match(await grid.getAttribute('aria-label'),/February 2026/);
    assert.equal(await grid.locator('strong:visible').count(),28);
    if (capture) await capture('range-month-dropdown-changed');
    await chooseCaption(scope,'Year','2024');
    assert.equal(await scope.locator('[data-focus]').textContent(),'2024-1');
    assert.match(await grid.getAttribute('aria-label'),/January 2024/);
    assert.equal(await grid.locator('strong:visible').count(),31);
    if (capture) await capture('range-year-dropdown-changed');
  } else if (family === 'calendar' && name.startsWith('api-range-')) {
    assert.equal(await scope.getByRole('grid').count(),2);
    await cell(6,28).click();
    await page.keyboard.press('ArrowRight');
    await page.keyboard.press('ArrowRight');
    await page.keyboard.press('ArrowRight');
    const activeText = await page.evaluate(()=>document.activeElement.textContent.trim());
    if (name === 'api-range-contiguous') {
      assert.equal(activeText,'30');
      assert.equal(await cell(7,2).getAttribute('aria-disabled'),'true');
      assert.ok(await scope.getByRole('button',{name:/^Next/}).first().isDisabled());
    } else assert.equal(activeText,'1');
    if (capture) await capture('range-focus-across-month');
    if (name === 'api-range-contiguous') await page.keyboard.press('Enter');
    else await cell(7,3).click();
    assert.equal(await scope.locator('output').textContent(), name === 'api-range-contiguous' ? '6-28:6-30' : '6-28:7-3');
    if (capture) await capture('range-selected');
  } else if (family === 'calendar' && name === 'api-month-year-dropdowns') {
    await chooseCaption(scope,'Month',/^Feb(?:ruary)?$/);
    assert.equal(await scope.locator('output').textContent(),'2026-2');
    if (capture) await capture('month-dropdown-changed');
    await chooseCaption(scope,'Year','2024');
    // The bounded upstream year window starts at minValue (January 1), and
    // its options carry that month/day rather than preserving February.
    assert.equal(await scope.locator('output').textContent(),'2024-1');
    assert.match(await scope.getByRole('grid').getAttribute('aria-label'),/January 2024/);
    if (capture) await capture('year-dropdown-changed');
  } else if (family === 'input-otp' && name === 'api-paste-groups') {
    const input = scope.getByRole('textbox');
    const engine = page.context().browser().browserType().name();
    if (engine==='chromium') await page.context().grantPermissions(['clipboard-read','clipboard-write']);
    // Seed the clipboard from a trusted click, then paste through the browser.
    await page.evaluate(()=>{
      const button=document.createElement('button');
      button.id='parity-copy-formatted-code';button.type='button';button.textContent='Copy formatted code';
      button.addEventListener('click',async()=>{await navigator.clipboard.writeText('12-34 56');button.dataset.copied='true'});
      document.body.appendChild(button);
    });
    await page.locator('#parity-copy-formatted-code').click();
    await page.locator('#parity-copy-formatted-code[data-copied=true]').waitFor();
    await page.locator('#parity-copy-formatted-code').evaluate(el=>el.remove());
    await input.focus();
    await input.evaluate(el=>el.addEventListener('paste',event=>{
      window.__parityOtpPaste={trusted:event.isTrusted,text:event.clipboardData.getData('text/plain')};
    },{once:true}));
    await page.keyboard.press('ControlOrMeta+v');
    assert.deepEqual(await page.evaluate(()=>window.__parityOtpPaste),{trusted:true,text:'12-34 56'});
    await page.waitForFunction(el=>el.value==='123456',await input.elementHandle());
    await page.waitForFunction(el=>el.textContent==='123456',await scope.locator('output').elementHandle());
    assert.equal(await input.inputValue(),'123456');
    assert.equal(await scope.locator('[data-slot=input-otp-group]').count(),3);
    assert.equal(await scope.locator('output').textContent(),'123456');
    if (capture) await capture('three-groups-completed');
    await input.fill('ab');
    assert.equal(await input.inputValue(),'123456');
    await input.fill('12ab');
    assert.equal(await input.inputValue(),'123456');
    assert.equal(await scope.locator('output').textContent(),'123456');
    if (capture) await capture('invalid-edits-rejected');
  } else if (family === 'input-otp' && name === 'api-composed-parts') {
    await scope.getByRole('textbox',{name:'Composed code'}).fill('9876');
    assert.deepEqual(await scope.locator('[data-slot=input-otp-slot]').allTextContents(),['9','8','7','6']);
    assert.equal(await scope.locator('[data-slot=input-otp-group]').count(),3);
    assert.equal(await scope.getByRole('separator').textContent(),'|');
    assert.equal(await scope.locator('output').textContent(),'9876');
    if (capture) await capture('independently-composed-otp');
  } else if (family === 'input-otp' && name === 'api-controlled-reject') {
    const input=scope.getByRole('textbox');
    // OTP focus initializes its selection at the end of the accepted value.
    // Explicitly select all after focus to propose a replacement, not an append.
    await input.focus();
    await input.press('ControlOrMeta+A');
    // Insert one replacement atomically: a clear-then-type helper first proposes
    // an empty value, which this deliberately rejecting parent does not accept.
    await page.keyboard.insertText('98');
    assert.equal(await input.inputValue(),'12');
    assert.equal(await scope.locator('output').textContent(),'98');
    if (capture) {
      // The runner accelerates animations to 1ms. Freeze the infinite fake
      // caret at the same visible phase on both pages, not a random blink frame.
      await scope.evaluate(el=>{
        for (const animation of el.getAnimations({subtree:true})) {
          if (animation.animationName === 'caret-blink') {
            animation.pause();
            animation.currentTime=0;
          }
        }
      });
      await capture('controlled-proposal-rejected');
    }
    await scope.getByRole('button',{name:'Accept proposed code'}).click();
    assert.equal(await input.inputValue(),'98');
    assert.deepEqual(await scope.locator('[data-slot=input-otp-slot]').allTextContents(),['9','8','','']);
    assert.equal(await scope.locator('output').textContent(),'98');
    if (capture) await capture('controlled-proposal-accepted');
    await scope.getByRole('button',{name:'Set code'}).click();
    assert.equal(await input.inputValue(),'3456');
  } else if (family === 'questionnaire' && name.startsWith('api-shortcuts-')) {
    const unsubmitted = await scope.locator('[data-submitted]').textContent();
    assert.ok(unsubmitted === '' || unsubmitted === ' ');
    assert.ok(await scope.getByRole('radio',{name:'Unavailable'}).isDisabled());
    await scope.getByRole('group',{name:'Plan'}).focus();
    await page.keyboard.press(name.endsWith('letters')?'a':'1');
    assert.ok(await scope.getByRole('radio',{name:'Basic'}).isChecked());
    assert.equal(await scope.locator('[data-answer]').textContent(),'0:basic');
    if (capture) await capture('shortcut-selected-rich-choice');
    await page.keyboard.press('Control+Enter');
    assert.equal(await scope.locator('[data-item-proposal]').textContent(),'1');
    assert.equal(await scope.getByRole('progressbar').getAttribute('aria-valuenow'),'1');
    assert.ok(await scope.getByRole('group',{name:'Plan'}).isVisible());
    assert.equal(await scope.getByRole('textbox',{name:'Name'}).count(),0);
    assert.equal(await scope.locator('[data-submitted]').textContent(),unsubmitted,'rejected navigation does not submit answers');
    assert.equal(await scope.locator('[data-answer]').textContent(),'0:basic');
    if (capture) await capture('current-item-proposal-rejected');
    // Activate the external parent control without introducing a pointer into
    // the keyboard-only questionnaire scenario.
    await scope.getByRole('button',{name:'Set current item'}).press('Enter');
    assert.equal(await scope.getByRole('progressbar').getAttribute('aria-valuenow'),'2');
    assert.equal(await scope.getByRole('group',{name:'Plan'}).count(),0);
    if (capture) await capture('current-item-set-programmatically');
    const input=scope.getByRole('textbox',{name:'Name'});
    await input.fill('Ada');
    assert.equal(await scope.locator('[data-answer]').textContent(),'1:Ada');
    if (capture) await capture('second-item-entered');
    await input.press('Meta+Enter');
    assert.equal(await scope.locator('[data-submitted]').textContent(),'basic,Ada');
    if (capture) await capture('submitted-answers');
  } else if (family === 'questionnaire' && name === 'api-custom-actions') {
    await scope.getByRole('button',{name:'Confirm'}).click();
    assert.equal(await scope.getByRole('alert').textContent(),'Tell us your name.');
    if (capture) await capture('custom-error');
    await scope.getByRole('textbox',{name:'Name'}).fill('Grace');
    await scope.getByRole('button',{name:'Confirm'}).click();
    assert.equal(await scope.locator('output').textContent(),'Grace');
  } else if (family === 'date-picker' && name === 'api-controlled-month') {
    await scope.getByRole('button',{name:'Date',exact:true}).click();
    let popup=page.getByRole('dialog',{name:'Date',exact:true});
    await popup.getByRole('button',{name:/^Next/}).first().click();
    assert.equal(await scope.locator('output').textContent(),'7');
    assert.match(await popup.getByRole('grid').getAttribute('aria-label'),/June 2026/);
    if (capture) await capture('month-proposal-rejected');
    await page.keyboard.press('Escape');
    await scope.getByRole('button',{name:'Set month'}).click();
    await scope.getByRole('button',{name:'Date',exact:true}).click();
    popup=page.getByRole('dialog',{name:'Date',exact:true});
    assert.match(await popup.getByRole('grid').getAttribute('aria-label'),/February 2027/);
    if (capture) await capture('month-set-programmatically');
    await page.keyboard.press('Escape');
    await popup.waitFor({state:'hidden'});
  } else if (family === 'date-picker' && name === 'api-range-months') {
    const form=scope.locator('form');
    assert.deepEqual(await form.evaluate(el=>Array.from(new FormData(el).entries())),[
      ['trip.start',''],['trip.end',''],
    ]);
    await scope.getByRole('button',{name:'Travel',exact:true}).click();
    const popup=page.getByRole('dialog',{name:'Travel',exact:true});
    assert.equal(await popup.getByRole('grid').count(),2);
    const popupBounds=await popup.boundingBox();
    // Firefox's page-side DOMRect read crashes this reference popup. Use the
    // same protocol geometry as the enclosing popup, retaining exact bounds.
    const monthBounds=await Promise.all((await popup.getByRole('grid').all()).map(grid=>grid.boundingBox()));
    assert.ok(monthBounds.every(bounds=>bounds.x>=popupBounds.x && bounds.x+bounds.width<=popupBounds.x+popupBounds.width),'Both visible months fit inside the popup background');
    await popup.getByRole('grid').nth(0).getByRole('gridcell').filter({hasText:/^28$/}).first().click();
    if (capture) await capture('picker-two-month-range-anchor');
    await popup.getByRole('grid').nth(1).getByRole('gridcell').filter({hasText:/^3$/}).first().click();
    assert.equal(await scope.locator('input[name="trip.start"]').inputValue(),'2026-06-28');
    assert.equal(await scope.locator('input[name="trip.end"]').inputValue(),'2026-07-03');
    assert.ok(await scope.getByRole('button',{name:'2026-06-28 – 2026-07-03',exact:true}).isVisible());
    assert.equal(await page.getByRole('dialog',{name:'Travel',exact:true}).count(),0);
    assert.deepEqual(await form.evaluate(el=>Array.from(new FormData(el).entries())),[
      ['trip.start','2026-06-28'],['trip.end','2026-07-03'],
    ]);
    if (capture) await capture('picker-submitted-range-values');
  } else if (family === 'date-picker' && name === 'api-date-of-birth') {
    // Chromium rasterizes the same outer rounded corner differently while a
    // nested Select is focused. This paired compositor path preserves every
    // card, popup and option rectangle, without creating a fixed containing block.
    await page.addStyleTag({content:'[data-slot=popover-content][aria-label="Birthday"]{backface-visibility:hidden}'});
    const input=scope.getByRole('textbox',{name:'Birthday'});
    await input.fill('2000-02-29'); await input.press('Tab');
    assert.equal(await scope.locator('input[name=birthday]').inputValue(),'2000-02-29');
    await scope.getByRole('button',{name:'2000-02-29',exact:true}).click();
    // Nested Select popovers temporarily aria-hide their parent dialog. Keep a
    // stable DOM scope while interacting with the nested overlay.
    const popup=page.locator('[data-slot=popover-content][aria-label="Birthday"]');
    await popup.waitFor({state:'visible'});
    assert.equal(await popup.getAttribute('role'),'dialog');
    assert.equal(await popup.locator('[data-slot=select-trigger]').count(),2);
    if (capture) await capture('birth-date-picker-open');
    const year=popup.locator('[data-slot=select-trigger]').nth(1);
    await year.press('ArrowDown');
    await page.getByRole('listbox').waitFor({state:'visible'});
    await page.keyboard.press('Escape');
    await page.getByRole('listbox').waitFor({state:'hidden'});
    assert.ok(await popup.isVisible(),'Escape dismisses only the nested Select');
    assert.ok(await year.evaluate(el=>el===document.activeElement),'nested dismissal restores its own trigger');
    if (capture) await capture('birth-nested-select-dismissed');
    // React Aria's year picker exposes a moving 20-year window, not all DOB years.
    await chooseCaption(popup,'Year','1994');
    assert.match(await popup.getByRole('grid').getAttribute('aria-label'),/February 1994/);
    if (capture) await capture('birth-year-dropdown-changed');
    await popup.getByRole('gridcell').filter({hasText:/^15$/}).first().click();
    assert.equal(await scope.locator('input[name=birthday]').inputValue(),'1994-02-15');
    await input.fill('2099-01-01'); await input.press('Tab');
    assert.equal(await input.getAttribute('aria-invalid'),'true');
    assert.equal(await scope.locator('input[name=birthday]').inputValue(),'1994-02-15');
    if (capture) await capture('birth-date-out-of-bounds');
  } else if (family === 'date-picker' && name === 'api-localized') {
    const input=scope.getByRole('textbox',{name:'Date'});
    await input.fill('29/02/2024'); await input.press('Tab');
    assert.equal(await scope.locator('input[name=date]').inputValue(),'2024-02-29');
    assert.equal(await scope.locator('output').textContent(),'2024-2-29');
    await input.fill(''); await input.press('Tab');
    assert.equal(await scope.locator('input[name=date]').inputValue(),'');
  }
  if (family === 'date-picker') await refreshDatePointerHover();
};
