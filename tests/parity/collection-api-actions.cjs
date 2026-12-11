const assert = require('node:assert/strict');

module.exports = async (page, family, name, capture) => {
  if (!['select','combobox','command'].includes(family) || !name.startsWith('api-')) return;
  const scope = page.locator(`[data-case="${family}/${name}"]`);
  const output = scope.locator('output');
  const expectText = async (locator, text) => page.waitForFunction(({el,text})=>el.textContent===text,{el:await locator.elementHandle(),text});
  const close = async () => { await page.keyboard.press('Escape'); };
  if (family === 'command') {
    if (name === 'api-palette') {
      await scope.getByRole('button',{name:'Open palette'}).click();
      const dialog = page.getByRole('dialog',{name:'Workspace commands'});
      await dialog.waitFor();
      assert.equal(await dialog.getByText('Choose an action for this workspace.',{exact:true}).textContent(),'Choose an action for this workspace.');
      // Aria's CommandDialog renders the description but does not associate it.
      // The native Rust palette deliberately provides the stronger association.
      if (await dialog.evaluate(el=>el.tagName==='DIALOG')) {
        assert.equal(await dialog.evaluate(el=>document.getElementById(el.getAttribute('aria-describedby'))?.textContent),'Choose an action for this workspace.');
      }
      if (capture) await capture('palette');
      await dialog.getByRole('menuitem',{name:'Open file'}).click();
      await dialog.waitFor({state:'hidden'});
      return;
    }
    const input = scope.locator('[data-slot=command-input]');
    if (name === 'api-search' || name === 'api-turkish') {
      for (const query of name === 'api-search' ? ['Open','Opén','Ope\u0301n'] : ['ışık','IŞIK']) {
        await input.fill(query);
        await scope.locator('[data-slot=command-item]').first().waitFor();
        assert.equal(await scope.locator('[data-slot=command-item]').count(),1);
        await scope.locator('[data-slot=command-item][data-focused]').waitFor();
        if (capture) await capture(`filtered-${query}`);
        await input.press('Enter');
        await expectText(output,'open');
      }
      await input.fill('no-such-command');
      await scope.getByText('No results found.',{exact:true}).waitFor();
      // Aria gives its empty-state container a menuitem role, not a real entry.
      assert.equal(await scope.locator('[data-slot=command-item]').count(),0);
      if (capture) await capture('empty');
      await input.press('Enter');
      await expectText(output,'open');
    } else if (name === 'api-filter') {
      await input.fill('doc');
      assert.equal(await scope.getByRole('menuitem').count(),1);
      await scope.locator('[data-slot=command-item][data-focused]').waitFor();
      if (capture) await capture('typing-focus');
      await input.press('Backspace');
      assert.equal(await input.inputValue(),'do');
      await scope.locator('[data-slot=command-item][data-focused]').waitFor({state:'hidden'});
      assert.equal(await input.getAttribute('aria-activedescendant'),null,'deletion clears virtual focus without clearing matching results');
      await input.press('ArrowDown');
      await scope.locator('[data-slot=command-item][data-focused]').waitFor();
      await input.press('Enter');
      await expectText(output,'document');
      await input.fill('Open');
      await scope.getByText('No results found.',{exact:true}).waitFor();
      assert.equal(await scope.locator('[data-slot=command-item]').count(),0,'custom filter replaces default label matching');
    } else if (name === 'api-entries') {
      assert.equal(await scope.getByRole('menuitem',{name:'Unavailable'}).getAttribute('aria-disabled'),'true');
      assert.ok(await scope.locator('strong').getByText('Open file').isVisible());
      assert.equal(await scope.locator('[data-slot=command-shortcut]').textContent(),'⌘O');
      assert.equal(await scope.getByRole('separator').count(),1);
      if (capture) await capture('grouped-rich');
      await input.press('ArrowDown');
      await input.press('Enter');
      await expectText(output,'open');
      await input.press('ArrowDown');
      await input.press('Enter');
      await expectText(output,'quit');
      await input.fill('Open');
      assert.equal(await scope.getByRole('menuitem').count(),1);
      assert.ok(await scope.getByText('Files',{exact:true}).isVisible());
      assert.equal(await scope.getByText('Application',{exact:true}).count(),0,'empty groups disappear');
      await scope.locator('[data-slot=command-item][data-focused]').waitFor();
      if (capture) await capture('filtered-group');
    }
    return;
  }
  if (family === 'combobox') {
    const input = scope.getByRole('combobox');
    if (name === 'api-placement') {
      // Keep equal fixed and absolute popup shadows on the same compositor path.
      await page.addStyleTag({content:'[data-slot=combobox-content]{will-change:transform}'});
      // Leave enough room above the requested anchor; the shared default
      // origin deliberately forces top popups to flip below the viewport edge.
      await scope.evaluate(el=>el.style.top='220px');
      await input.press('ArrowDown');
      const panel = page.locator('[data-slot=combobox-content]:visible');
      await panel.waitFor();
      const anchor = await scope.locator('#combo-anchor').boundingBox();
      const box = await panel.boundingBox();
      assert.ok(Math.abs(box.y+box.height+8-anchor.y)<2,'popup anchors above the external element');
      assert.ok(Math.abs(box.x+box.width-anchor.x-anchor.width-5)<2,'end alignment forwards the cross offset');
      if (capture) await capture('external-anchor');
      await close();
    } else if (name === 'api-clear') {
      assert.equal(await input.inputValue(),'Apple');
      const clear = scope.getByRole('button',{name:'Clear',exact:true});
      await clear.waitFor();
      assert.equal(await scope.locator('[data-slot=combobox-trigger]').isVisible(),false,'the trigger hides, not the clear button');
      if (capture) await capture('clear-available');
      await clear.click();
      await expectText(output,':1');
      assert.equal(await input.inputValue(),'');
      assert.equal(await clear.count(),0);
      assert.equal(await scope.locator('[data-slot=combobox-trigger]').isVisible(),true);
      assert.equal(await input.evaluate(el=>el===document.activeElement),false,'pointer clearing must not move focus to the text field');
    } else if (name === 'api-chip-view') {
      await expectText(output,'a');
      assert.equal(await scope.locator('[data-slot=combobox-chip]').evaluate(el=>el.tagName),'SPAN');
      assert.equal(await scope.locator('[data-slot=combobox-chip] strong').textContent(),'Apple');
      if (capture) await capture('custom-chip-root');
      await scope.getByRole('button',{name:'Drop fruit'}).click();
      await expectText(output,'');
      assert.equal(await scope.locator('[data-slot=combobox-chip]').count(),0);
      assert.equal(await input.evaluate(el=>el===document.activeElement),false,'a custom chip removal callback must not override focus');
    } else if (name === 'api-entries') {
      await input.fill('Ap');
      await page.getByRole('option',{name:'Apple',exact:true}).waitFor();
      assert.equal(await page.getByRole('option').count(),2);
      assert.equal(await page.getByRole('option',{name:'Apricot'}).getAttribute('aria-disabled'),'true');
      assert.equal(await page.getByRole('separator').count(),1,'filtering preserves the inventory separator even when the next group is empty');
      if (capture) await capture('filtered-group');
      await input.press('ArrowDown');
      await input.press('Enter');
      await expectText(output,'a');
      assert.ok(await scope.locator('[data-slot=combobox-chip] strong').isVisible());
      await input.fill('a');
      await page.getByRole('option',{name:'Banana',exact:true}).waitFor();
      assert.equal(await page.getByRole('option').count(),3);
      await input.press('ArrowDown');
      await page.getByRole('option',{name:'Apple',exact:true}).and(page.locator('[data-focused]')).waitFor();
      await input.press('ArrowDown');
      await page.getByRole('option',{name:'Banana',exact:true}).and(page.locator('[data-focused]')).waitFor();
      assert.notEqual(await page.getByRole('option',{name:'Apricot',exact:true}).getAttribute('data-focused'),'true','keyboard navigation skips the disabled filtered result');
      await input.press('Enter');
      await expectText(output,'a,b');
      await page.getByRole('option',{name:'Banana',exact:true}).and(page.locator('[data-focused]')).waitFor();
      if (capture) await capture('multiple-chips');
      // The reference popover hides outside content from assistive technology,
      // including the chips. Dismiss it before addressing their remove buttons.
      await close();
      await scope.getByRole('button',{name:'Remove Apple',exact:true}).click();
      await expectText(output,'b');
      assert.equal(await scope.locator('[data-slot=combobox-chip]').count(),1);
      assert.equal(await scope.locator('[data-slot=combobox-chip]').evaluate(el=>el===document.activeElement||el.contains(document.activeElement)),true,'built-in removal focuses the adjacent remaining chip');
      await close();
    } else if (name === 'api-controlled') {
      await input.press('ArrowDown');
      assert.equal(await input.getAttribute('aria-expanded'),'false','parent may reject opening');
      await expectText(output,'open:true');
      assert.equal(await page.getByRole('option').count(),0,'rejected opening must not display the popup');
      // React Aria's root still tracks its internal open request even when the
      // separately controlled Popover rejects it. Escape releases its outside
      // aria-hidden scope before addressing the parent's external control.
      await close();
      await scope.getByRole('button',{name:'Set externally'}).click();
      await page.getByRole('option',{name:'Banana'}).waitFor();
      assert.equal(await input.inputValue(),'Ban');
      await page.getByRole('option',{name:'Apple',exact:true}).waitFor({state:'hidden'});
      await input.fill('Apple');
      // Controlled state remains owned by the parent; the rejection must not
      // alter the filtered collection even if the browser edited the DOM value.
      assert.equal(await page.getByRole('option',{name:'Apple',exact:true}).count(),0);
      assert.equal(await page.getByRole('option',{name:'Banana',exact:true}).count(),1);
      assert.match(await output.textContent(),/query:Apple|open:true/);
      assert.equal(await page.getByRole('option',{name:'Banana',exact:true}).getAttribute('aria-selected'),'false');
      // Explicitly focus the remaining result before testing Tab commitment;
      // a rejected query edit need not retain an active descendant upstream.
      await input.press('ArrowDown');
      await page.waitForFunction(el=>document.getElementById(el.getAttribute('aria-activedescendant'))?.textContent?.trim()==='Banana',await input.elementHandle());
      await page.keyboard.press('Tab');
      await page.waitForFunction(el=>el.getAttribute('aria-selected')==='true',await page.getByRole('option',{name:'Banana',exact:true}).elementHandle());
      assert.equal(await page.getByRole('option',{name:'Banana',exact:true}).getAttribute('aria-selected'),'true','Tab commits the focused option even when the parent rejects dismissal');
      await expectText(output,'query:Banana');
    } else if (name === 'api-filter-empty') {
      await input.fill('red');
      await page.getByRole('option',{name:'Apple'}).waitFor();
      assert.equal(await page.getByRole('option',{name:'Banana'}).count(),0);
      await input.fill('unknown');
      await page.getByText('Nothing here',{exact:true}).waitFor();
      assert.ok(await page.locator('[data-slot=combobox-empty] strong').isVisible());
      if (capture) await capture('custom-empty');
      await close();
    }
    return;
  }
  // Fixed and portaled absolute popups can take different shadow raster paths.
  // Give both real surfaces the same compositor layer without altering their
  // geometry, shadows, focus, or the exact pixel comparison.
  await page.addStyleTag({content:'[data-slot=select-content]{will-change:transform}'});
  const trigger = scope.locator('[data-slot=select-trigger]');
  if (name === 'api-parts') await page.evaluate(()=>{
    for (const type of ['pointermove','pointerdown','pointerup']) window.addEventListener(type,event=>{
      if(event.isTrusted) window.__paritySelectPointer={x:event.clientX,y:event.clientY,buttons:event.buttons};
    },true);
  });
  // Pointer opening focuses the reference collection, not its first option.
  // Keyboard opening establishes a focused rendered item before typeahead.
  if (name === 'api-custom-typeahead') await trigger.press('ArrowDown');
  else await trigger.click();
  if (name === 'api-controlled') {
    assert.ok(await trigger.evaluate(el=>Boolean(el.closest('[inert]'))),'the open modal collection makes its trigger inert');
    const external = scope.getByRole('button',{name:'Set externally',includeHidden:true});
    const bounds = await external.boundingBox();
    // Use coordinates: a locator click correctly refuses to activate an inert
    // background. The first real click must dismiss without setting Banana.
    await page.mouse.click(bounds.x+bounds.width/2,bounds.y+bounds.height/2);
    await page.getByRole('listbox').waitFor({state:'hidden'});
    assert.equal(await scope.locator('[data-slot=select-value]').textContent(),'Apple','outside dismissal does not activate the background action');
    assert.equal(await trigger.evaluate(el=>Boolean(el.closest('[inert]'))),false,'dismissal restores trigger interaction');
    await trigger.click();
    await page.getByRole('option',{name:'Banana',exact:true}).click();
    await expectText(output,'b');
    assert.equal(await scope.locator('[data-slot=select-value]').textContent(),'Apple','parent rejects the selection request');
    await external.click();
    assert.equal(await scope.locator('[data-slot=select-value]').textContent(),'Banana');
  } else if (name === 'api-multiple-search') {
    const search = page.getByRole('searchbox',{name:'Search options'});
    assert.ok(await search.evaluate(el=>Boolean(el.closest('[data-slot=input-group]'))),'search uses the actual InputGroup composition');
    assert.equal(await page.locator('[data-slot=select-input-wrapper] svg').count(),1);
    assert.equal(await search.evaluate(el=>Boolean(el.closest('[role=listbox]'))),false,'search is outside the option collection');
    await search.fill('Ap');
    await search.press('ArrowDown');
    assert.equal(await page.getByRole('option').count(),2);
    assert.equal(await page.getByRole('option',{name:'Banana',exact:true}).count(),0,'the visible collection must exclude nonmatching options');
    // React Aria submits through its hidden native select; Rust uses repeated
    // hidden inputs. Its native collection must remain complete while filtered.
    const nativeSelect = scope.locator('select[name="fruit"]');
    if (await nativeSelect.count()) {
      assert.deepEqual(await nativeSelect.evaluate(el=>Array.from(el.options,option=>option.value).filter(Boolean).sort()),['a','b','x']);
    }
    assert.equal(await page.getByRole('option',{name:'Apricot',exact:true}).getAttribute('aria-disabled'),'true');
    await page.getByRole('option',{name:'Apple',exact:true}).and(page.locator('[data-focused=true]')).waitFor();
    if (capture) await capture('filtered-group');
    await search.fill('Ban');
    await page.getByRole('option',{name:'Banana',exact:true}).click();
    await expectText(output,'b');
    assert.deepEqual(await scope.locator('form').evaluate(form=>new FormData(form).getAll('fruit')),['b']);
    if (capture) await capture('multiple-filtered');
    // Add by keyboard before toggling by pointer. The pinned Autocomplete can
    // retain a removed active descendant after pointer deselection and a
    // programmatic search replacement; waiting does not repair that upstream bug.
    await search.fill('Ap');
    assert.deepEqual(await scope.locator('form').evaluate(form=>new FormData(form).getAll('fruit')),['b'],'filtering must retain selected form values outside the visible collection');
    await search.press('ArrowDown');
    await page.getByRole('option',{name:'Apple',exact:true}).and(page.locator('[data-focused=true]')).waitFor();
    await search.press('Enter');
    await expectText(output,'a,b');
    assert.deepEqual(await scope.locator('form').evaluate(form=>new FormData(form).getAll('fruit').sort()),['a','b'],'keyboard activation adds to the existing selection');
    await page.getByRole('option',{name:'Apple',exact:true}).click();
    await expectText(output,'b');
    assert.deepEqual(await scope.locator('form').evaluate(form=>new FormData(form).getAll('fruit')),['b'],'pointer activation toggles only the selected item');
    await page.getByRole('option',{name:'Apple',exact:true}).click();
    await expectText(output,'a,b');
    assert.deepEqual(await scope.locator('form').evaluate(form=>new FormData(form).getAll('fruit').sort()),['a','b']);
    await search.fill('unknown');
    await page.getByText('Nothing here',{exact:true}).waitFor();
    assert.deepEqual(await scope.locator('form').evaluate(form=>new FormData(form).getAll('fruit').sort()),['a','b'],'an empty search must not clear submitted selections');
    if (capture) await capture('custom-empty');
    await search.press('Escape');
    await page.waitForFunction(el=>el.value==='',await search.elementHandle());
    assert.equal(await trigger.getAttribute('aria-expanded'),'true','first Escape clears search without dismissing the popup');
    assert.equal(await page.getByRole('option').count(),3);
    assert.deepEqual(await scope.locator('form').evaluate(form=>new FormData(form).getAll('fruit').sort()),['a','b']);
    if (capture) await capture('cleared-search');
    await search.press('ArrowDown');
    await page.getByRole('option',{name:'Apple',exact:true}).and(page.locator('[data-focused=true]')).waitFor();
    assert.deepEqual(await scope.locator('form').evaluate(form=>new FormData(form).getAll('fruit').sort()),['a','b'],'moving focus after clearing search must not change submitted selections');
    if (capture) await capture('after-clear-arrowdown');
    await close();
    await search.waitFor({state:'hidden'});
    await page.waitForFunction(el=>el===document.activeElement,await trigger.elementHandle());
    assert.ok(await trigger.evaluate(el=>el.matches(':focus-visible')),'keyboard dismissal restores a visible trigger focus cue');
    assert.equal(await scope.locator('[data-slot=select-value]').textContent(),'2 chosen');
  } else if (name === 'api-parts') {
    // Modal opening can leave WebKit's stationary hover on the now-inert trigger.
    // Reconcile native hit testing at the same real pointer point before capture.
    const point=await page.evaluate(()=>window.__paritySelectPointer);
    assert.equal(point.buttons,0,'pointer opening has released the button');
    const active=await page.evaluateHandle(()=>document.activeElement);
    const focusVisible=await active.evaluate(el=>el.matches(':focus-visible'));
    try {
      await page.mouse.move(point.x+1,point.y);
      await page.mouse.move(point.x,point.y);
      assert.deepEqual(await page.evaluate(()=>window.__paritySelectPointer),point,'hover refresh returns to the exact trusted pointer point');
      assert.ok(await active.evaluate((el,visible)=>el===document.activeElement&&el.matches(':focus-visible')===visible,focusVisible),'hover refresh preserves focus and focus-visible');
    } finally { await active.dispose(); }
    if (capture) await capture('replaceable-list');
    await page.getByRole('option',{name:'Custom fruit'}).click();
    await expectText(output,'custom');
    await page.getByRole('listbox').waitFor({state:'hidden'});
    assert.equal(await trigger.getAttribute('aria-expanded'),'false','a custom single option dismisses its popup');
    assert.equal(await output.getAttribute('data-changes'),'1','selection notifies once');
    assert.equal(await output.getAttribute('data-openings'),'2','opening and selection each notify once');
    await trigger.click();
    await page.getByRole('option',{name:'Custom fruit'}).click();
    await expectText(output,'custom');
    await page.getByRole('listbox').waitFor({state:'hidden'});
    assert.equal(await trigger.getAttribute('aria-expanded'),'false','reselecting the same custom value also dismisses');
    assert.equal(await output.getAttribute('data-changes'),'1','equal-value reselection does not notify a value change');
    assert.equal(await output.getAttribute('data-openings'),'4','equal-value reselection closes exactly once');
    await close();
    await page.waitForFunction(el=>el===document.activeElement,await trigger.elementHandle());
    assert.ok(await trigger.evaluate(el=>el.matches(':focus-visible')),'keyboard input after pointer selection shows the trigger focus cue');
    assert.equal(await output.getAttribute('data-openings'),'4','Escape on a closed trigger does not notify another close');
  } else if (name === 'api-custom-typeahead') {
    assert.equal(await page.getByRole('option').count(),1);
    const focusedApple = page.getByRole('option',{name:'Apple',exact:true}).and(page.locator('[data-focused=true]'));
    await focusedApple.waitFor();
    // Leptos retains its SSR space placeholder for an unchanged empty string.
    // Compare the actual initial output, not a representation React alone uses.
    const initialOutput = await output.textContent();
    assert.ok(initialOutput === '' || initialOutput === ' ');
    await page.keyboard.press('z');
    assert.equal(await output.textContent(),initialOutput,'unmatched typeahead must not change the selection output');
    await focusedApple.waitFor();
    await page.keyboard.press('Enter');
    await expectText(output,'a');
    assert.equal(await scope.locator('[data-slot=select-value]').textContent(),'Apple','typeahead cannot select an inventory item excluded by the custom list');
  } else if (name === 'api-scroll-fit') {
    await page.getByRole('option',{name:'Apple',exact:true}).waitFor({state:'visible'});
    assert.equal(await page.getByRole('option').count(),2);
    assert.equal(await page.locator('[data-slot=select-scroll-up-button]').isVisible(),false);
    assert.equal(await page.locator('[data-slot=select-scroll-down-button]').isVisible(),false,'no arrows for a collection that fits');
    await page.getByRole('option',{name:'Apple',exact:true}).hover();
    if (capture) await capture('nonoverflowing-list');
    await close();
  } else if (name === 'api-scroll-placement') {
    // This reference case uses the actual transformed Base Select scroll arrows,
    // not an application-level simulation of their repeat/boundary behavior.
    const down = page.locator('[data-slot=select-scroll-down-button]');
    const up = page.locator('[data-slot=select-scroll-up-button]');
    await down.waitFor();
    const viewport = (await page.getByRole('listbox').evaluateHandle(list => {
      for (let node=list;node;node=node.parentElement) {
        if (node.scrollHeight>node.clientHeight+1 && getComputedStyle(node).overflowY==='auto') return node;
      }
      throw new Error('missing scrollable select viewport');
    })).asElement();
    assert.ok(viewport);
    assert.equal(await viewport.evaluate(el=>el.scrollTop),0);
    assert.equal(await up.isVisible(),false,'up control is absent at the top boundary');
    await page.getByRole('option',{name:'Fruit 0',exact:true}).hover();
    if (capture) await capture('scroll-top-boundary');
    await down.hover();
    await page.waitForFunction(el=>el.scrollTop>=160,viewport);
    await page.mouse.move(0,0);
    const stopped = await viewport.evaluate(el=>el.scrollTop);
    await page.evaluate(async()=>{for(let i=0;i<8;i++)await new Promise(requestAnimationFrame)});
    assert.equal(await viewport.evaluate(el=>el.scrollTop),stopped,'leaving the arrow stops hover repetition');
    assert.ok(await up.isVisible(),'scrolling reveals the up control');
    // Base documents these arrows as hover-only. A mouse press can move native
    // focus outside the popup when the arrow disappears at its boundary.
    await down.hover();
    await page.waitForFunction(el=>el.scrollTop>=el.scrollHeight-el.clientHeight-1,viewport);
    await down.waitFor({state:'hidden'});
    await page.mouse.move(0,0);
    assert.ok(await up.isVisible());
    assert.equal(await page.getByRole('option').and(page.locator(':focus')).count(),0,'leaving the scroll boundary clears pointer option focus');
    if (capture) await capture('scroll-bottom-boundary');
    await up.hover();
    await page.waitForFunction(el=>el.scrollTop===0,viewport);
    await up.waitFor({state:'hidden'});
    await page.mouse.move(0,0);
    assert.ok(await down.isVisible());
    await page.getByRole('option',{name:'Fruit 0',exact:true}).hover();
    if (capture) await capture('scroll-returned-top');
    await page.keyboard.press('ArrowDown');
    const keyboardOption=page.getByRole('option',{name:'Fruit 1',exact:true});
    await keyboardOption.and(page.locator(':focus')).waitFor();
    await page.mouse.move(0,0);
    assert.ok(await keyboardOption.evaluate(el=>el===document.activeElement),'pointer leave preserves keyboard option focus');
    await viewport.dispose();
    await close();
  }
};
