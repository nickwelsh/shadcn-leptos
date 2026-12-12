const assert = require('node:assert/strict');

module.exports = async (page, family, name, capture) => {
  if (!name.startsWith('api-') || !['popover','hover-card','tooltip','dialog','alert-dialog','sheet','drawer'].includes(family)) return;
  const scope = page.locator(`[data-case="${family}/${name}"]`);
  const button = label => scope.getByRole('button', {name:label, exact:true});
  const modal = (label, role='dialog') => page.getByRole(role, {name:label, exact:true});
  const closed = async popup => popup.waitFor({state:'hidden'});
  const hoverDialogSurface = async surface => {
    const active = await page.evaluateHandle(()=>document.activeElement);
    const focusVisible = await active.evaluate(el=>el.matches(':focus-visible'));
    try {
      await surface.hover();
      assert.ok(await active.evaluate((el,visible)=>el===document.activeElement&&el.matches(':focus-visible')===visible,focusVisible),'hovering the active surface preserves focus and focus-visible');
    } finally { await active.dispose(); }
  };
  const rightOfAnchor = async (popup,id) => {
    await page.waitForFunction(({popup,id})=>{
      const anchor=document.getElementById(id).getBoundingClientRect(),bounds=popup.getBoundingClientRect();
      return Math.abs(bounds.left-anchor.right-12)<1 && Math.abs(bounds.top-anchor.top)<1;
    },{popup:await popup.elementHandle(),id});
  };
  if(name==='api-portal' && ['dialog','alert-dialog'].includes(family)) {
    const trigger=button('Open targeted');await trigger.click();
    const popup=modal('Targeted heading',family==='dialog'?'dialog':'alertdialog');await popup.waitFor();
    assert.equal(await page.locator(`#api-${family}-target`).getByRole(family==='dialog'?'dialog':'alertdialog').count(),1,'requested target owns modal');
    if(capture) await hoverDialogSurface(popup);
    if(capture) await capture('targeted-modal');
    await popup.getByRole('button',{name:'Done',exact:true}).click();await closed(popup);
    assert.ok(await trigger.evaluate(el=>el===document.activeElement));return;
  }
  if(name==='api-separate-parts') {
    await button('Open parts').click();
    const popup=modal('Separate confirmation','alertdialog');await popup.waitFor();
    for(const part of ['header','title','description','footer']) assert.equal(await page.locator(`[data-slot="alert-dialog-${part}"]:visible`).count(),1,`composed ${part}`);
    assert.equal(await popup.getByText('Review before continuing',{exact:true}).count(),1);
    if(capture) await hoverDialogSurface(popup);
    if(capture) await capture('separate-alert-parts');
    await popup.getByRole('button',{name:'Cancel',exact:true}).click();await closed(popup);return;
  }
  if(name==='api-controlled-anchor') {
    const popup=page.getByRole('tooltip').filter({hasText:'Controlled tip'});
    // Equal absolute and fixed popup edges need the same compositor path.
    await page.addStyleTag({content:'[data-slot=tooltip-content]{will-change:transform}'});
    assert.equal(await popup.isVisible(),false);
    await button('Show tip').click();await popup.waitFor();
    await rightOfAnchor(popup,'api-tip-anchor');
    if(capture) await capture('externally-open-anchored');
    await button('Hide tip').click();await closed(popup);
    await button('Show tip').click();await popup.waitFor();
    await page.keyboard.press('Escape');await closed(popup);return;
  }
  if(name==='api-custom-overlay') {
    const trigger=button('Open custom drawer');await trigger.click();
    const popup=modal('Custom drawer');await popup.waitFor();
    const backdrop=page.locator('#api-custom-backdrop');await backdrop.waitFor();
    assert.equal(await page.locator('[data-slot=drawer-overlay]:visible').count(),1,'custom overlay replaces the default');
    assert.equal(await backdrop.evaluate(el=>getComputedStyle(el).backgroundColor),'rgba(0, 0, 0, 0.35)');
    if(capture) await capture('custom-drawer-overlay');
    await popup.getByRole('button',{name:'Done',exact:true}).click();await closed(popup);
    await closed(backdrop);assert.ok(await trigger.evaluate(el=>el===document.activeElement));return;
  }
  if (family === 'popover') {
    // Portaled and inline popups need the same compositor path for their
    // identical fractional shadow edges. Geometry and focus stay unchanged.
    await page.addStyleTag({content:'[data-slot=popover-content]{will-change:transform;animation-duration:100ms!important;transition-duration:100ms!important}'});
    if (name === 'api-custom-anchor') {
      const trigger=button('Custom trigger');
      await trigger.click();
      const popup=modal('Anchored popup');await popup.waitFor();
      await popup.evaluate(el=>Promise.all(el.getAnimations({subtree:true}).map(a=>a.finished.catch(()=>{}))));
      const anchor=await page.locator('#api-popup-anchor').boundingBox(),bounds=await popup.boundingBox();
      assert.ok(Math.abs(bounds.x-anchor.x)<=1 && Math.abs(bounds.y-anchor.y-anchor.height-8)<=1,'position uses replaceable anchor');
      assert.equal(await trigger.locator('button').count(),0,'custom trigger is not wrapped in another button');
      if(capture) await capture('custom-anchor');
      await page.keyboard.press('Escape');await closed(popup);
      assert.ok(await trigger.evaluate(el=>el===document.activeElement));
      return;
    }
    await page.evaluate(()=>{
      for (const type of ['pointermove','pointerdown']) document.addEventListener(type,event=>{
        window.__parityPointer={x:event.clientX,y:event.clientY};
      },true);
    });
    const refreshPointerHover = async () => {
      // Opening or relocating a popup can leave stationary WebKit hover stale.
      // Re-hit-test at the real pointer position without moving focus or the popup.
      const point=await page.evaluate(()=>window.__parityPointer);
      await page.mouse.move(point.x+1,point.y);
      await page.mouse.move(point.x,point.y);
      assert.deepEqual(await page.evaluate(()=>window.__parityPointer),point,'hover refresh returns to the actual current pointer position');
    };
    const portal = name === 'api-portal';
    const edge = name.endsWith('start') ? 'start' : 'end';
    const trigger = button(portal ? 'Portal popup' : `Position ${edge}`);
    if (!portal) await scope.evaluate((el, edge) => {el.style.position='fixed';el.style.top='4px';el.style.left=edge==='start'?'0':`${innerWidth-320}px`;},edge);
    await trigger.click();
    const popup = modal(portal ? 'Portal popup' : `Position ${edge}`);
    await popup.waitFor();
    // Opening scales/translates the panel. Measure its settled placement,
    // rather than comparing an entering box with the trigger after capture.
    await popup.evaluate(el=>Promise.all(el.getAnimations({subtree:true}).map(a=>a.finished.catch(()=>{}))));
    const bounds = await popup.boundingBox(), viewport = page.viewportSize();
    assert.ok(bounds.x >= 11 && bounds.x + bounds.width <= viewport.width - 11, 'popup stays within viewport edges');
    await refreshPointerHover();
    if (capture) await capture('positioned-open');
    if (portal) assert.ok(await page.locator('#api-popup-target').getByRole('dialog').count(), 'requested portal target owns popup');
    else {
      const anchor = await trigger.boundingBox();
      assert.ok(Math.abs(bounds.y - anchor.y - anchor.height - 12) <= 1, 'side offset is applied');
      await scope.evaluate(el => {el.style.top=`${innerHeight-70}px`;window.dispatchEvent(new Event('resize'));});
      await page.waitForFunction(() => {const el=document.querySelector('[data-slot=popover-content]:not([hidden])');return el && el.dataset.placement==='top';});
      await refreshPointerHover();
      if (capture) await capture('flipped-open');
    }
    await popup.getByRole('button').count() && await popup.getByRole('button').first().focus();
    await page.keyboard.press('Escape');
    await closed(popup);
    assert.ok(await trigger.evaluate(el=>el===document.activeElement), 'Escape restores trigger focus');
    await refreshPointerHover();
  }
  if (family === 'hover-card') {
    // Absolute and fixed popups otherwise rasterize the same fractional ring
    // differently. Keep both shadows on the same compositor path.
    await page.addStyleTag({content:'[data-slot=hover-card-content]{will-change:transform}'});
    const popup = modal('Delayed preview');
    await page.mouse.move(0,0);
    await page.mouse.move(2,2);
    // Measure in the document: driver IPC can resume after the configured
    // delay under load, making an intermediate visibility check meaningless.
    await button('Preview trigger').evaluate(trigger => {
      const times=window.__hoverApiTiming={};
      trigger.addEventListener('pointerenter',()=>{times.entered=performance.now();});
      trigger.addEventListener('pointerleave',()=>{times.left=performance.now();});
      let wasVisible=false;
      times.observer=new MutationObserver(()=>{
        const popup=[...document.querySelectorAll('[role=dialog]')].find(el=>el.getAttribute('aria-label')==='Delayed preview');
        const visible=!!popup?.getClientRects().length;
        if (visible!==wasVisible) {
          wasVisible=visible;
          times[visible?'opened':'closed']=performance.now();
        }
      });
      times.observer.observe(document.body,{subtree:true,childList:true,attributes:true});
    });
    await button('Preview trigger').hover();
    await popup.waitFor();
    assert.ok(await page.evaluate(()=>{const t=window.__hoverApiTiming;return t.opened-t.entered>=700;}),'configured 750ms open delay is honored');
    await rightOfAnchor(popup,'api-preview-anchor');
    if (capture) await capture('delayed-open');
    await page.mouse.move(900,650);
    await closed(popup);
    assert.ok(await page.evaluate(()=>{const t=window.__hoverApiTiming;t.observer.disconnect();return t.closed-t.left>=250;}),'configured 300ms close delay is honored');
    await button('Show preview').click();
    await popup.waitFor();
    await button('Hide preview').click();
    await closed(popup);
  }
  if (family === 'tooltip') {
    await page.mouse.move(0,0);
    await page.mouse.move(2,2);
    await scope.evaluate(el => {
      const times=window.__overlayApiTiming={starts:{},opened:{}};
      for(const button of el.querySelectorAll('button')) button.addEventListener('pointerenter',()=>{times.starts[button.textContent]=performance.now();});
      times.observer=new MutationObserver(()=>{
        for(const tip of document.querySelectorAll('[role=tooltip]:not([hidden])')) {
          if(tip.getClientRects().length && times.opened[tip.textContent]===undefined) times.opened[tip.textContent]=performance.now();
        }
      });
      times.observer.observe(document.body,{subtree:true,childList:true,attributes:true,attributeFilter:['hidden']});
    });
    await button('First hint').hover();
    const first = page.getByRole('tooltip').filter({hasText:'Rich first tip'});
    await first.waitFor();
    assert.ok(await page.evaluate(()=>{const t=window.__overlayApiTiming;return t.opened['Rich first tip']-t.starts['First hint']>=900;}),'initial tooltip delay is honored');
    assert.equal(await first.locator('strong').textContent(),'Rich first tip');
    if (capture) await capture('rich-tooltip');
    // Exercise the shared warm delay before moving the triggers. A resize can
    // move the first trigger out from under the pointer and start its cooldown;
    // taking a capture afterward must not accidentally turn this into a cold open.
    await button('Second hint').hover();
    const second = page.getByRole('tooltip').filter({hasText:'Second tip'});
    await second.waitFor();
    assert.ok(await page.evaluate(()=>{const t=window.__overlayApiTiming;t.observer.disconnect();return t.opened['Second tip']-t.starts['Second hint']<900;}),'shared timing skips the second delay');
    await closed(first);
    // A programmatic focus retains pointer modality. Move off the trigger and
    // reopen with a real Tab so relocation cannot start a pointerleave close.
    await page.mouse.move(900,650);
    await closed(second);
    await button('First hint').focus();
    await page.keyboard.press('Tab');
    await second.waitFor();
    const secondTop = (await second.boundingBox()).y;
    await scope.evaluate(el => {
      el.style.top = `${parseFloat(getComputedStyle(el).top) + 52}px`;
      window.dispatchEvent(new Event('resize'));
    });
    await page.waitForFunction(({el,top})=>Math.abs(el.getBoundingClientRect().top-top-52)<1,
      {el:await second.elementHandle(),top:secondTop});
    if (capture) await capture('repositioned-tooltip');
    await page.keyboard.press('Escape');
    await closed(page.getByRole('tooltip'));
  }
  if (family === 'dialog') {
    const layered = name === 'api-popup-layer';
    const trigger = button(layered ? 'Open layered' : 'Open composed');
    await trigger.click();
    const dialog = modal(layered ? 'Layered dialog' : 'Associated heading');
    await dialog.waitFor();
    if (layered) await dialog.getByRole('button',{name:'Inner popup',exact:true}).waitFor();
    const titleId = await dialog.getAttribute('aria-labelledby');
    assert.ok(titleId, 'dialog uses its visible title for the accessible name');
    if (capture) await hoverDialogSurface(dialog);
    if (capture) await capture('associated-title');
    if (layered) {
      const inner = dialog.getByRole('button',{name:'Inner popup',exact:true});
      await inner.click();
      const popup = modal('Inner popup');
      await popup.waitFor();
      if (capture) await hoverDialogSurface(popup);
      if (capture) await capture('popup-inside-modal');
      await popup.getByRole('button',{name:'Popup action'}).focus();
      await page.keyboard.press('Escape');
      await closed(popup);
      assert.equal(await page.locator('[data-slot=popover-content]:popover-open').count(),0,'dismissed popup leaves the browser top layer');
      assert.ok(await dialog.isVisible(),'only top layer closes');
      assert.ok(await inner.evaluate(el=>el===document.activeElement));
      await page.keyboard.press('Escape');
    } else await dialog.getByRole('button',{name:'Done',exact:true}).click();
    await closed(dialog);
    assert.ok(await trigger.evaluate(el=>el===document.activeElement));
  }
  if (family === 'alert-dialog') {
    await button('Open confirmation').click();
    const dialog = modal('Confirm action','alertdialog');
    await dialog.getByRole('button',{name:'Try action'}).click();
    assert.ok(await dialog.isVisible(),'action stays open');
    assert.equal(await dialog.locator('output').textContent(),'1','action callback ran once');
    if (capture) await capture('action-stays-open');
    await dialog.getByRole('button',{name:'Cancel',exact:true}).click();
    await closed(dialog);
  }
  if (family === 'sheet') {
    await button('Open sheet').click();
    const dialog = modal('Exit sheet');
    await dialog.waitFor();
    if (capture) await capture('sheet-open');
    // Restore a real transition even in the pixel harness's frozen CSS mode.
    await page.locator('[data-slot=sheet-content]:visible').evaluate(el => el.style.setProperty('transition-duration','160ms','important'));
    const closingAt = Date.now();
    await dialog.getByRole('button',{name:'Done',exact:true}).click();
    await closed(dialog);
    assert.ok(Date.now()-closingAt >= 120,'sheet remains present through its exit transition');
    assert.ok(await button('Open sheet').evaluate(el=>el===document.activeElement));
  }
  if (family === 'drawer') {
    const nested = name === 'api-nested';
    await button(nested ? 'Open parent' : 'Open drawer').click();
    const parent = modal(nested ? 'Parent drawer' : 'Snap drawer');
    await parent.waitFor();
    const parentElement = await parent.elementHandle();
    if (nested) {
      // Keep the exposed title on the same compositor path as its transformed
      // parent; otherwise Chromium retains different pre-snap text rasters.
      await parent.locator('[data-slot=drawer-title]').first().evaluate(el=>{el.style.willChange='transform';});
      const trigger = parent.getByRole('button',{name:'Open child',exact:true});
      await trigger.click();
      const child = modal('Child drawer');
      await child.waitFor();
      await page.waitForFunction(() => [...document.querySelectorAll('[data-slot=drawer-popup]')].filter(el=>el.getClientRects().length).every(el=>!el.hasAttribute('data-starting-style')));
      assert.equal(await child.locator('[data-slot=drawer-content]').evaluate(el=>getComputedStyle(el).opacity),'1','nested content is not hidden by parent group styles');
      assert.equal(await page.locator('[data-slot=drawer-overlay]:visible').count(),1,'nested modal reuses the root backdrop');
      if (capture) await capture('nested-open');
      const popup = page.locator('[data-slot=drawer-popup]:visible').last();
      const drag = async distance => {
        const handle = await child.locator('[data-slot=drawer-swipe-handle]').boundingBox();
        const x=handle.x+handle.width/2,y=handle.y+handle.height/2;
        await page.mouse.move(x,y);await page.mouse.down();
        await page.mouse.move(x,y + Math.sign(distance));
        await page.mouse.move(x,y+distance,{steps:12});await page.mouse.up();
      };
      const initial = await popup.boundingBox();
      await drag(-initial.height*0.35);
      await page.waitForFunction(el=>Math.abs(el.getBoundingClientRect().top-(document.documentElement.clientHeight-el.offsetHeight-parseFloat(getComputedStyle(el).marginBottom)))<1,await popup.elementHandle());
      assert.ok(await parentElement.evaluate(el=>el.getClientRects().length>0 && !el.hasAttribute('data-ending-style')),'snapping child keeps parent open');
      if (capture) await capture('nested-snapped');
      await drag(initial.height*0.8);
      await closed(child);
      assert.ok(await parent.isVisible(),'nested dismissal keeps parent open');
      assert.ok(await trigger.evaluate(el=>el===document.activeElement),'nested return focus');
      await page.keyboard.press('Escape');
      await closed(parent);
    } else {
      await button('Background action').click();
      assert.equal(await scope.locator('output').textContent(),'1','nonmodal background is interactive');
      await closed(parent);
      await button('Open drawer').click();
      await parent.waitFor();
      const popup = page.locator('[data-slot=drawer-popup]:visible').last();
      if (capture) await capture('half-snap-nonmodal');
      await parent.getByRole('button',{name:'Expand',exact:true}).click();
      await page.waitForFunction(el=>Math.abs(el.getBoundingClientRect().top-(document.documentElement.clientHeight-el.offsetHeight-parseFloat(getComputedStyle(el).marginBottom)))<1,await popup.elementHandle());
      if (capture) await capture('full-snap');
      await parent.getByRole('button',{name:'Done',exact:true}).click();
      await closed(parent);
      const trigger = button('Open drawer');
      assert.ok(await trigger.evaluate(el=>el===document.activeElement),'pointer dismissal returns focus');
      assert.equal(await trigger.evaluate(el=>el.matches(':focus-visible')),false,'pointer dismissal does not introduce a keyboard ring');
    }
  }
};
