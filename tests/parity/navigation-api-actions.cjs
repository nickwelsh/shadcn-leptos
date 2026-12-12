const assert = require('node:assert/strict');
module.exports = async (page, family, name, capture) => {
  if (!name.startsWith('api-') || !['context-menu','dropdown-menu','menubar','navigation-menu','sidebar','toast','sonner'].includes(family)) return;
  const root = page.locator(`[data-case="${family}/${name}"]`);
  const button = label => root.getByRole('button',{name:label,exact:true});
  if (family === 'dropdown-menu' || (family === 'context-menu' && ['api-target-placement','api-visible-prefix'].includes(name))) {
    await page.evaluate(()=>{
      for (const type of ['pointermove','pointerdown']) document.addEventListener(type,event=>{
        window.__parityPointer={x:event.clientX,y:event.clientY};
      },true);
    });
  }
  const refreshPointerHover = async () => {
    // Modal transitions can leave WebKit's stationary hover stale. Reconcile native
    // hit testing at the recorded real pointer position without changing focus.
    const point=await page.evaluate(()=>window.__parityPointer);
    await page.mouse.move(point.x+1,point.y);
    await page.mouse.move(point.x,point.y);
    assert.deepEqual(await page.evaluate(()=>window.__parityPointer),point,'hover refresh returns to the actual current pointer position');
  };
  if (family === 'dropdown-menu' && capture) {
    const screenshot=capture;
    capture=async label=>{await refreshPointerHover();await screenshot(label);};
  }
  // Keep fixed Rust and portaled reference surfaces on the same compositor
  // layer so their identical shadows take the same rasterization path.
  if (family === 'dropdown-menu') await page.addStyleTag({content:'[data-slot=dropdown-menu-content]{will-change:transform}'});
  const captureNotice = async (label, notice) => {
    if (!capture) return;
    // Let enter/exit transitions finish, but compare an infinite spinner at
    // the same phase instead of a random instant in two independent pages.
    await notice.evaluate(el=>{
      for (const animation of el.getAnimations({subtree:true})) {
        if (animation.effect.getTiming().iterations === Infinity) {
          animation.pause();
          animation.currentTime=0;
        }
      }
    });
    await capture(label);
  };
  if(name==='api-publisher-lifetime-retry' || name==='api-empty-key-promise') {
    const retry=name==='api-publisher-lifetime-retry';
    const notices=root.locator(family==='sonner'?'[data-sonner-toast]':'[data-slot="toast"]');
    const status=async (notice,value)=>{
      await page.waitForFunction(({el,value})=>el.getAttribute('data-status')===value || el.getAttribute('data-type')===value,
        {el:await notice.elementHandle(),value});
    };
    const counter=async (which,value)=>{
      await page.waitForFunction(({id,which,value})=>document.querySelector(`[data-case="${id}"] [data-counter="${which}"]`)?.textContent===value,
        {id:`${family}/${name}`,which,value});
      assert.equal(await root.locator(`[data-counter="${which}"]`).textContent(),value);
    };
    if(retry) {
      await counter('calls','0');await counter('disposed','0');
      await button('Publish retry').click();
      const available=notices.filter({hasText:'Retry available'});
      await available.waitFor({state:'visible'});
      assert.equal(await notices.count(),1,'one notice before publisher disposal');
      await button('Unmount publisher').click();
      await button('Publish retry').waitFor({state:'detached'});
      await counter('disposed','1');await counter('calls','0');
      assert.ok(await available.isVisible(),'notice outlives its publishing child owner');
      if(capture) await capture('publisher-disposed-retry-visible');
      await available.getByRole('button',{name:'Retry',exact:true}).click();
      await counter('calls','1');
    } else {
      await button('Start anonymous promise').click();
    }
    const pendingTitle=retry?'Retrying':'Anonymous saving',finalTitle=retry?'Retry saved':'Anonymous saved';
    const pending=notices.filter({hasText:pendingTitle});
    await pending.waitFor({state:'visible'});await status(pending,'loading');
    assert.equal(await notices.count(),1,'exactly one TOTAL pending notice');
    assert.equal(await notices.getByRole('button',{name:'Retry',exact:true}).count(),0,'replacement has no stale action');
    await captureNotice(retry?'retry-pending-after-owner-disposal':'empty-key-promise-pending',pending);
    await button(retry?'Resolve retry':'Resolve anonymous promise').click();
    const result=notices.filter({hasText:finalTitle});
    await result.waitFor({state:'visible'});await status(result,'success');
    assert.equal(await notices.count(),1,'exactly one TOTAL settled notice survives old action cleanup');
    assert.equal(await notices.filter({hasText:pendingTitle}).count(),0,'loading notice transitioned rather than duplicated');
    if(retry) {await counter('calls','1');await counter('disposed','1');}
    if(capture) await capture(retry?'retry-settled-after-owner-disposal':'empty-key-promise-settled');
    return;
  }
  if(name==='api-target-placement' || name==='api-target-alignment') {
    const menubar=family==='menubar',context=family==='context-menu';
    // Keep normal enter timing: shortened animations and zero-duration
    // transitions can hide initial focus failures during visibility changes.
    if(context) await page.addStyleTag({content:'[data-slot=context-menu-content]{animation-duration:100ms!important;transition-duration:100ms!important}'});
    const trigger=menubar?root.getByRole('menuitem',{name:'Aligned actions',exact:true}):button('Search actions');
    const anchor=await trigger.boundingBox();
    const point={x:anchor.x+anchor.width/2,y:anchor.y+anchor.height/2};
    if(context) await trigger.click({button:'right',position:{x:anchor.width/2,y:anchor.height/2}});else await trigger.click();
    const target=page.locator(`#api-${family}-target`);
    const item=target.getByRole('menuitem',{name:'Save',exact:true});await item.waitFor({state:'visible'});
    const popup=page.locator(`[data-slot="${family}-content"]:visible`);
    await page.waitForFunction(({el,anchor,point,menubar,context})=>{
      const rect=el.getBoundingClientRect();
      return menubar ? Math.abs(rect.right-anchor.x-anchor.width)<1 && Math.abs(rect.top-anchor.y-anchor.height-12)<1 :
        Math.abs(rect.left-(context?point.x:anchor.x+anchor.width)-12)<2 && Math.abs(rect.top-(context?point.y:anchor.y))<2;
    },{el:await popup.elementHandle(),anchor,point,menubar,context});
    assert.equal(await target.getByRole('menuitem',{name:'Save',exact:true}).count(),1,'requested target owns menu');
    if(context) {
      await page.waitForFunction(el=>el===document.activeElement,await target.getByRole('menu').elementHandle());
      await popup.evaluate(el=>Promise.all(el.getAnimations({subtree:true}).map(a=>a.finished.catch(()=>{}))));
    }
    if(capture) await capture('targeted-positioned-menu');
    if(context) {
      const viewport=page.viewportSize();
      const resize=async size=>{
        await page.evaluate(()=>{
          window.__parityMenuResizeSeen=false;
          addEventListener('resize',()=>{window.__parityMenuResizeSeen=true},{once:true});
        });
        await page.setViewportSize(size);
        await page.waitForFunction(()=>window.__parityMenuResizeSeen);
        await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
      };
      await page.keyboard.press('ArrowDown');
      await page.waitForFunction(el=>el===document.activeElement,await item.elementHandle());
      if(capture) await capture('targeted-save-focused');
      try {
        await resize({width:viewport.width+16,height:viewport.height+8});
        assert.ok(await item.evaluate(el=>el===document.activeElement),'viewport resize preserves Save focus');
        if(capture) await capture('targeted-resize-keeps-save-focus');
      } finally { await resize(viewport); }
      assert.ok(await item.evaluate(el=>el===document.activeElement),'restoring viewport preserves Save focus');
      if(capture) await capture('targeted-viewport-restored-save-focus');
    }
    await page.keyboard.press('Escape');await item.waitFor({state:'hidden'});
    if (family === 'dropdown-menu') {
      await page.waitForFunction(el=>el===document.activeElement,await trigger.elementHandle());
      assert.ok(await trigger.evaluate(el=>el.matches(':focus-visible')),'dismissal restores the menu trigger focus cue');
    }
    if (context || family === 'dropdown-menu') await refreshPointerHover();
    return;
  }
  if(name==='api-placement-cancel') {
    await button('Show upload').click();
    const notice=root.locator('[data-sonner-toast]').filter({hasText:'Upload ready'});await notice.waitFor();
    const box=await notice.boundingBox();
    assert.ok(box.x>=16 && box.x<=32 && box.y>=16 && box.y<=32,'nondefault top-left notice placement');
    if(capture) await capture('top-left-cancel');
    await notice.getByRole('button',{name:'Cancel upload',exact:true}).click();
    assert.equal(await root.locator('output').textContent(),'1','cancel callback runs exactly once');
    await notice.waitFor({state:'hidden'});return;
  }
  if(name==='api-composable-parts') {
    await button('Show composed notice').click();
    const notice=root.locator('[data-slot=toast]').filter({hasText:'Composed notice'});await notice.waitFor();
    assert.equal(await notice.locator('[data-slot=toast-title]').textContent(),'Composed notice');
    assert.equal(await notice.locator('[data-slot=toast-description]').textContent(),'Caller supplied description');
    if(capture) await capture('composed-toast-parts');
    await notice.getByRole('button',{name:'Acknowledge',exact:true}).click();
    assert.equal(await root.locator('output').textContent(),'1');await notice.waitFor({state:'hidden'});
    await button('Show composed notice').click();await notice.waitFor();
    await notice.locator('[data-slot="toast-close"]').click();await notice.waitFor({state:'hidden'});
    assert.equal(await root.locator('output').textContent(),'1','close does not invoke action');return;
  }
  if (name === 'api-visible-prefix') {
    const trigger = button('Search actions');
    if (family === 'context-menu') await trigger.click({button:'right'}); else await trigger.click();
    await page.keyboard.type('opti');
    await page.waitForFunction(()=>document.activeElement?.textContent?.trim()==='Options');
    if(capture) await capture('prefix-options-focused');
    await page.keyboard.press('Enter');
    await page.waitForFunction(id=>document.querySelector(`[data-case="${id}"] output`)?.textContent==='Options',`${family}/${name}`);
    assert.equal(await root.locator('output').textContent(),'Options');
    if (family === 'context-menu') {
      const menu = page.getByRole('menu',{name:'Search actions',exact:true});
      await page.getByRole('menuitem',{name:'Options',exact:true}).waitFor({state:'hidden'});
      await page.waitForFunction(el=>el===document.activeElement,await trigger.elementHandle());
      await refreshPointerHover();
      if(capture) await capture('pointer-selection-return-focus');
      // Establish genuine keyboard focus rather than inheriting the cue from
      // the preceding pointer-opened menu's programmatic focus restoration.
      await page.keyboard.press('Tab');
      await page.keyboard.press('Shift+Tab');
      assert.ok(await trigger.evaluate(el=>el===document.activeElement && el.matches(':focus-visible')),'Tab navigation shows the keyboard focus cue');
      const reference = await page.locator('script[src="/ref.js"]').count() === 1;
      const engine = page.context().browser().browserType().name();
      const nativeReferenceUnavailable = reference && ['firefox','webkit'].includes(engine) &&
        await page.evaluate(()=>navigator.platform.startsWith('Linux'));
      if (nativeReferenceUnavailable) {
        // These Linux engines deliver trusted keys without a native contextmenu
        // event. Keep the Rust key assertion and paired pointer path separate.
        console.warn(`UNVERIFIED ${engine} reference native ContextMenu/Shift+F10: trusted keys do not emit contextmenu on Linux; Rust keyboard and paired pointer coverage remain required`);
      } else {
        await trigger.evaluate(el=>el.addEventListener('keydown',event=>{
          if(event.key==='F10') el.dataset.parityContextKey=String(event.isTrusted && event.shiftKey);
        }));
        await trigger.press('Shift+F10');
        assert.equal(await trigger.getAttribute('data-parity-context-key'),'true','Shift+F10 reaches the trigger as a trusted keyboard event');
        await trigger.evaluate(el=>delete el.dataset.parityContextKey);
        await menu.waitFor({state:'visible'});
        await page.waitForFunction(el=>el===document.activeElement,await menu.elementHandle());
        if(capture && engine==='chromium') await capture('keyboard-open-without-stale-selection');
        await page.keyboard.press('Escape');
        await menu.waitFor({state:'hidden'});
        await page.waitForFunction(el=>el===document.activeElement,await trigger.elementHandle());
        assert.ok(await trigger.evaluate(el=>el.matches(':focus-visible')),'keyboard dismissal preserves the trigger focus cue');
        assert.equal(await root.locator('output').textContent(),'Options','keyboard dismissal does not select another item');
      }
      // Both implementations finish through the same real pointer-open path.
      // This also checks Escape dismissal and return focus on the reference
      // without pretending that the OS-key path above has been verified.
      await trigger.click({button:'right'});
      await menu.waitFor({state:'visible'});
      // Entry motion can cross the stationary pointer. Establish the intended
      // hovered item instead of capturing incidental focus from that motion.
      const first = menu.getByRole('menuitem',{name:'Open',exact:true});
      await first.hover();
      await page.waitForFunction(el=>el===document.activeElement,await first.elementHandle());
      if(capture) await capture('pointer-reopened-menu');
      await page.keyboard.press('Escape');
      await menu.waitFor({state:'hidden'});
      await page.waitForFunction(el=>el===document.activeElement,await trigger.elementHandle());
      assert.equal(await root.locator('output').textContent(),'Options','pointer-opened Escape dismissal does not select another item');
      await refreshPointerHover();
      if(capture) await capture('pointer-dismissal-return-focus');
    }
    if (family === 'dropdown-menu') await refreshPointerHover();
  } else if (name === 'api-trigger-root') {
    const trigger = root.locator('#caller-trigger');
    assert.equal(await trigger.evaluate(el=>el.tagName),'BUTTON');
    assert.equal(await trigger.getAttribute('data-caller'),'retained');
    assert.ok((await trigger.getAttribute('class')).includes('caller-root'));
    assert.equal(await trigger.locator('button').count(),0,'no nested trigger button');
    assert.equal(await trigger.locator('strong').textContent(),'Custom actions');
    await trigger.click();
    await page.getByRole('menuitem',{name:'Save',exact:true}).waitFor({state:'visible'});
    assert.ok(await trigger.evaluate(el=>Boolean(el.closest('[inert]'))),'an open modal menu makes its trigger inert');
    assert.equal(await root.locator('output').textContent(),'1','caller activation listener is retained');
    if(capture) await capture('caller-root-open');
    await page.keyboard.press('Escape');
    // React Aria restores the caller's focus in an animation frame after the
    // overlay unmounts. Observe restoration before opening the next overlay.
    await page.waitForFunction(el=>el===document.activeElement,await trigger.elementHandle());
    assert.ok(await trigger.evaluate(el=>el.matches(':focus-visible')),'Escape restores the caller trigger focus cue');
    await trigger.press('ArrowDown');
    await page.getByRole('menuitem',{name:'Save',exact:true}).waitFor({state:'visible'});
    if(capture) await capture('caller-root-keyboard-open');
    await page.keyboard.press('Escape');
    await page.waitForFunction(el=>el===document.activeElement,await trigger.elementHandle());
    assert.ok(await trigger.evaluate(el=>el===document.activeElement));
    assert.equal(await trigger.evaluate(el=>Boolean(el.closest('[inert]'))),false,'closing restores trigger interaction');
    await trigger.click();
    await page.getByRole('menuitem',{name:'Save',exact:true}).waitFor({state:'visible'});
    const bounds=await trigger.boundingBox();
    await page.mouse.click(bounds.x+bounds.width/2,bounds.y+bounds.height/2);
    await page.getByRole('menuitem',{name:'Save',exact:true}).waitFor({state:'hidden'});
    assert.equal(await root.locator('output').textContent(),'2','outside dismissal must not activate the caller trigger again');
    await page.waitForFunction(el=>el===document.activeElement,await trigger.elementHandle());
    assert.ok(await trigger.evaluate(el=>el.matches(':focus-visible')),'outside dismissal preserves the trigger focus cue');
    await refreshPointerHover();
  } else if (name === 'api-controlled') {
    await button('Open externally').click();
    await page.getByRole('menuitem',{name:'Save',exact:true}).waitFor({state:'visible'});
    assert.equal(await root.locator('output').textContent(),'1');
    if(capture) await capture('externally-open-right');
    await page.keyboard.press('Escape');
    assert.equal(await button('Rich actions').getAttribute('aria-expanded'),'false');
    assert.equal(await root.locator('output').textContent(),'2');
    await page.waitForFunction(el=>el===document.activeElement,await button('Open externally').elementHandle());
    assert.ok(await button('Open externally').evaluate(el=>el===document.activeElement),'controlled popup restores the element that opened it');
    await refreshPointerHover();
  } else if (name === 'api-sibling-switch') {
    const file = root.getByRole('menuitem',{name:'File',exact:true});
    const edit = root.getByRole('menuitem',{name:'Edit',exact:true});
    await file.click();
    await edit.hover();
    await page.getByRole('menuitemradio',{name:'Grid',exact:true}).waitFor({state:'visible'});
    assert.equal(await file.getAttribute('aria-expanded'),'false');
    if(capture) await capture('pointer-switched-edit');
    await page.keyboard.press('ArrowLeft');
    await page.getByRole('menuitem',{name:'Open',exact:true}).waitFor({state:'visible'});
    if(capture) await capture('keyboard-switched-file');
  } else if (name === 'api-shared-viewport') {
    const followsActiveTrigger = async label => page.waitForFunction(label => {
      const trigger=Array.from(document.querySelectorAll('[data-case="navigation-menu/api-shared-viewport"] [data-slot="navigation-menu-trigger"]')).find(el=>el.textContent.trim()===label);
      const content=Array.from(document.querySelectorAll('[data-slot="navigation-menu-content"]')).find(el=>el.getBoundingClientRect().height>0);
      if(!trigger || !content) return false;
      const anchor=trigger.getBoundingClientRect(), popup=content.getBoundingClientRect();
      return Math.abs(popup.left-anchor.left)<1 && Math.abs(popup.top-anchor.bottom-8)<1;
    },label);
    await button('Products').press('ArrowDown');
    await page.getByRole('link',{name:'Product guide',exact:true}).waitFor({state:'visible'});
    await followsActiveTrigger('Products');
    await page.keyboard.press('Escape');
    await page.getByRole('link',{name:'Product guide',exact:true}).waitFor({state:'hidden'});
    await button('Products').press('ArrowRight');
    assert.ok(await button('Learn').evaluate(el=>el===document.activeElement));
    await button('Learn').press('ArrowDown');
    await page.getByRole('link',{name:'Learning guide',exact:true}).waitFor({state:'visible'});
    assert.ok(!await page.getByRole('link',{name:'Product guide',exact:true}).isVisible());
    await followsActiveTrigger('Learn');
    // The absolute reference positioner and fixed Rust viewport have identical
    // geometry, but Chromium rasterizes their rounded edges on different
    // layers. Give both positioners the same layer before exact comparison.
    await page.locator('[data-slot="navigation-menu-content"]:visible').evaluate(el=>{
      const positioner=el.closest('[data-slot="navigation-menu-viewport"], [role="presentation"]');
      if(!positioner) throw new Error('Missing navigation positioner');
      positioner.style.willChange='transform';
    });
    if(capture) await capture('shared-viewport-learn');
  } else if (name === 'api-cookie-mobile') {
    assert.equal(await root.locator('output').textContent(),'true:false');
    await button('Desktop toggle').click();
    assert.equal(await root.locator('output').textContent(),'false:false');
    assert.ok((await page.context().cookies()).some(c=>c.name==='sidebar_state' && c.value==='false'));
    const viewport=page.viewportSize();
    await page.setViewportSize({width:390,height:844});
    await button('Mobile toggle').click();
    assert.equal(await root.locator('output').textContent(),'false:true');
    const sheet=page.getByRole('dialog');
    await sheet.waitFor({state:'visible'});
    assert.ok(await sheet.getByText('Mobile navigation',{exact:true}).isVisible(),'real mobile sidebar content is visible');
    if(capture) await capture('independent-mobile-open');
    await page.keyboard.press('Escape');
    await sheet.waitFor({state:'hidden'});
    assert.equal(await root.locator('output').textContent(),'false:false');
    await page.setViewportSize(viewport);
  } else if (name === 'api-tooltip-action-skeleton') {
    const projects=button('Projects');
    // A real keyboard modality is required: Tooltip intentionally ignores mouse focus.
    await projects.focus();
    await page.keyboard.press('Tab');
    await page.keyboard.press('Shift+Tab');
    const tip=page.getByRole('tooltip').filter({hasText:'Project shortcuts'});
    await tip.waitFor({state:'visible'});
    assert.equal(await tip.locator('strong').textContent(),'Project shortcuts');
    assert.ok(await projects.getAttribute('aria-describedby'));
    if(capture) await capture('collapsed-keyboard-rich-tooltip');
    await page.keyboard.press('Escape');
    const more=button('More recent');
    await button('Recent').focus();
    await page.mouse.move(0,0);
    assert.equal(await more.evaluate(el=>getComputedStyle(el).opacity),'1','focus-within exposes hover action');
    await page.keyboard.press('Tab');
    assert.ok(await more.evaluate(el=>el===document.activeElement));
    if(capture) await capture('keyboard-hover-action');
    await more.press('Enter');
    assert.equal(await root.locator('output').textContent(),'1');
    await projects.focus();
    await page.keyboard.press('Escape');
    // End the keyboard phase before checking pointer-only affordances. Moving
    // a mouse does not blur a native button or necessarily clear :focus-visible.
    await projects.blur();
    await page.mouse.move(0,0);
    await more.waitFor({state:'visible'});
    assert.equal(await more.evaluate(el=>getComputedStyle(el).opacity),'0','action is hidden at rest');
    await button('Recent').hover();
    assert.equal(await more.evaluate(el=>getComputedStyle(el).opacity),'1','pointer exposes hover action');
    const skeletons=root.locator('[data-slot="sidebar-menu-skeleton"]');
    assert.equal(await skeletons.count(),2);
    assert.equal(await skeletons.nth(0).locator('[data-sidebar="menu-skeleton-icon"]').count(),1);
    assert.equal(await skeletons.nth(1).locator('[data-sidebar="menu-skeleton-icon"]').count(),0);
    for(const [index,width] of [[0,'72px'],[1,'96px']]) {
      assert.equal(await skeletons.nth(index).locator('[data-sidebar="menu-skeleton-text"]').evaluate(el=>getComputedStyle(el).width),width);
    }
    if(capture) await capture('pointer-action-custom-skeletons');
  } else if (name === 'api-actions-pause-promise') {
    await button('Show notice').click();
    // Other mounted examples seed long-lived notices of their own. Count every
    // notice in this example's actual viewport, including stale loading items.
    const notices = root.locator(family==='sonner' ? '[data-sonner-toast]' : '[data-slot="toast"]');
    const notice = notices.filter({hasText:'Draft saved'});
    await notice.waitFor({state:'visible'});
    // Base UI deliberately pauses for keyboard-visible focus, not mouse-style
    // programmatic focus left over from clicking Show notice.
    await page.keyboard.press('Tab');
    await notice.getByRole('button',{name:'Undo',exact:true}).focus();
    assert.ok(await notice.getByRole('button',{name:'Undo',exact:true}).evaluate(el=>el.matches(':focus-visible')));
    // Give automation five seconds to acquire focus under load, then hold it
    // beyond the full configured lifetime, not merely the old 700ms timeout.
    await page.waitForTimeout(5500);
    assert.ok(await notice.isVisible(),'focus pauses the expiry timer');
    if(capture) await capture('focused-action-paused');
    const focusedNotice=await notice.elementHandle();
    await page.mouse.move(0,0);
    await button('Show notice').focus();
    assert.ok(await focusedNotice.evaluate(el=>el.isConnected && el.getClientRects().length>0),'the same focused notice survives until expiry resumes');
    await notice.waitFor({state:'hidden',timeout:8000});
    assert.equal(await root.locator('output').textContent(),'0','expiry did not invoke Undo');
    // Independently hold a pointer over a timed notice, then leave it. Do not
    // dismiss/recreate the notice between the pause and resumed expiry checks.
    await button('Show notice').click();
    await notice.waitFor({state:'visible'});
    await notice.hover();
    const hoveredNotice=await notice.elementHandle();
    await page.waitForTimeout(5500);
    assert.ok(await notice.isVisible(),'hover pauses expiry beyond its full duration');
    if(capture) await capture('hover-paused');
    await page.mouse.move(0,0);
    assert.ok(await hoveredNotice.evaluate(el=>el.isConnected),'leaving resumes the same notice');
    await notice.waitFor({state:'hidden',timeout:8000});
    // Keep independent action coverage after the two timer scenarios.
    await button('Show notice').click();
    await notice.waitFor({state:'visible'});
    await notice.getByRole('button',{name:'Undo',exact:true}).click();
    assert.equal(await root.locator('output').textContent(),'1');
    await notice.waitFor({state:'hidden'});
    if (family==='toast') {
      await button('Show notice').click();
      await notice.waitFor({state:'visible'});
      const box=await notice.boundingBox();
      await page.mouse.move(box.x+20,box.y+20);
      await page.mouse.down();
      await page.mouse.move(box.x+130,box.y+20,{steps:8});
      await page.mouse.up();
      await notice.waitFor({state:'hidden',timeout:2500});
    }
    for (const [action,title] of [['Resolve notice','Saved'],['Reject notice','Failed']]) {
      await button('Start promise').click();
      const pending=notices.filter({hasText:'Saving'});
      await pending.waitFor({state:'visible'});
      assert.equal(await notices.count(),1,'one TOTAL notice while pending');
      const status=async (notice,value)=>assert.ok(await notice.evaluate((el,value)=>
        el.getAttribute('data-status')===value || el.getAttribute('data-type')===value ||
        !!el.querySelector(`[aria-label="${value}"], [data-type="${value}"]`),value),`notice exposes ${value} status`);
      if(family==='sonner') await status(pending,'loading');
      await captureNotice('pending-'+title.toLowerCase(),pending);
      await button(action).click();
      const result=notices.filter({hasText:title});
      await result.waitFor({state:'visible'});
      assert.equal(await notices.count(),1,'one TOTAL notice after settlement, not merely one matching final title');
      assert.equal(await notices.filter({hasText:'Saving'}).count(),0,'no loading notice is left behind');
      // The contract is a keyed notice update, not DOM node identity: Rust may
      // rebuild the root when updating the queue's public reactive collection.
      if(family==='sonner') await status(result,title==='Saved'?'success':'error');
      if(capture) await capture(title.toLowerCase());
      // Dismiss before starting the next independent promise.
      // Base UI marks this visual control aria-hidden until its focus policy
      // exposes it, so a default accessibility-tree query misses the button.
      const close=family==='toast'
        ? result.locator('[data-slot="toast-close"]')
        : result.getByRole('button',{name:/Close/});
      if (await close.count()) {
        await close.click();
        // Base UI retains the closing root until its exit animation finishes.
        // The final capture must represent dismissed, not an exiting frame.
        await result.waitFor({state:'hidden'});
      } else await result.waitFor({state:'hidden',timeout:8000});
      await notices.waitFor({state:'detached',timeout:8000});
    }
  }
};
