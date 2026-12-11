const assert = require('node:assert/strict');
module.exports = async (page, family, name, capture) => {
  if (!name.startsWith('api-')) return;
  if (!['attachment','badge','bubble','button-group','marker','avatar','breadcrumb','separator','code-block','progress','typography'].includes(family)) return;
  const root = page.locator(`[data-case="${family}/${name}"]`);
  const part = slot => root.locator(`[data-slot="${slot}"]`);
  if (family === 'bubble' && name === 'api-replaced-parts') {
    assert.equal(await root.getByRole('region',{name:'Conversation'}).count(),1);
    assert.equal(await root.getByRole('article',{name:'Message'}).count(),1);
    assert.equal(await root.getByRole('group',{name:'Reactions'}).count(),1);
    for (const [slot,tag] of [['bubble-group','SECTION'],['bubble','ARTICLE'],['bubble-reactions','SPAN']]) {
      assert.equal(await part(slot).count(),1);
      assert.equal(await part(slot).evaluate(el=>el.tagName),tag);
    }
    assert.equal(await root.locator('section > article[data-slot=bubble] > span[data-slot=bubble-reactions] > button').count(),1,'Replace all three parts directly, with no recipe wrappers');
    assert.equal(await root.locator('[data-slot=bubble] > [data-slot=bubble-content]').count(),1);
    assert.equal(await part('bubble').getAttribute('data-variant'),'secondary');
    assert.equal(await part('bubble').getAttribute('data-align'),'end');
    assert.equal(await part('bubble-reactions').getAttribute('data-side'),'top');
    assert.equal(await part('bubble-reactions').getAttribute('data-align'),'start');
    assert.equal(await part('bubble-content').textContent(),'On my way');
    await page.mouse.move(0,0);
    if (capture) await capture('replaced-root-group-reactions');
    const reaction=root.getByRole('button',{name:'Like message'});
    await reaction.focus();
    assert.equal(await reaction.evaluate(el=>el===document.activeElement),true);
    if (capture) await capture('replaced-parts-reaction-focus');
  } else if (name === 'api-anchor') {
    const slot = {attachment:'attachment-trigger',bubble:'bubble-content'}[family] || family;
    const link = part(slot);
    assert.equal(await link.evaluate(el => el.tagName),'A');
    assert.equal(await link.getAttribute('href'), `#${family}-target`);
    assert.equal(await root.locator(`a [data-slot="${slot}"]`).count(),0,'No extra recipe wrapper');
    await link.focus();
    await page.keyboard.press('Enter');
    assert.equal(await page.evaluate(()=>location.hash),`#${family}-target`);
  } else if (family === 'button-group' && name === 'api-label') {
    assert.equal(await part('button-group-text').evaluate(el=>el.tagName),'LABEL');
    await part('button-group-text').click();
    assert.equal(await root.locator('input').evaluate(el=>el===document.activeElement),true);
  } else if (family === 'attachment' && name.startsWith('api-action-')) {
    const custom = name === 'api-action-outline';
    assert.equal(await part('attachment-action').getAttribute('data-size'),custom?'sm':'icon-xs');
    assert.equal(await part('attachment-action').getAttribute('data-variant'),custom?'outline':'ghost');
    assert.equal(await part('attachment-action').getAttribute('type'),'button');
  } else if (family === 'separator') {
    const decorative = name.endsWith('decorative');
    assert.equal(await root.getByRole('separator').count(),decorative?0:1);
    assert.equal(await part('separator').getAttribute('aria-label'),decorative?null:'Sections');
    assert.equal(await part('separator').getAttribute('aria-orientation'),!decorative && name.includes('vertical')?'vertical':null);
  } else if (family === 'breadcrumb') {
    const count = Number(name.split('-').at(-1));
    assert.equal(await root.locator('li').count(),count);
    assert.equal(await part('breadcrumb-separator').count(),Math.max(0,count-1));
    assert.equal(await root.locator('[aria-current="page"]').count(),count?1:0);
    if (count) assert.equal(await root.locator('li').last().locator('[aria-current="page"]').count(),1);
  } else if (family === 'code-block') {
    const numbered = name.includes('numbered');
    assert.equal(await part('code-block-content').evaluate(el=>el.style.counterReset),'line 41');
    assert.equal(await part('code-block-line').count(),numbered?3:0);
    if (numbered) assert.deepEqual(await part('code-block-line-content').allTextContents(),['let message = "A sufficiently long message that should wrap at the edge of this narrow code block";','\n','println!("done");']);
    assert.equal(await part('code-block-content').evaluate(el=>getComputedStyle(el).whiteSpace),name.endsWith('wrap')?'pre-wrap':'pre');
  } else if (family === 'progress') {
    const bar = root.getByRole('progressbar');
    if (name === 'api-reactive-parts') {
      assert.equal(await bar.getAttribute('aria-valuenow'),'20');
      if (capture) await capture('initial-value');
      await root.getByRole('button',{name:'Advance'}).click();
      await page.waitForFunction(el=>el.getAttribute('aria-valuenow')==='80',await bar.elementHandle());
      assert.equal(await part('progress-value').textContent(),'Done: 80%');
      if (capture) await capture('advanced-value');
      await root.getByRole('button',{name:'Pending',exact:true}).click();
      await page.waitForFunction(el=>!el.hasAttribute('aria-valuenow'),await bar.elementHandle());
      assert.equal(await part('progress-value').textContent(),'');
      assert.equal(await part('progress-indicator').evaluate(el=>el.style.width),'100%');
      if (capture) await capture('indeterminate');
      await root.getByRole('button',{name:'Pending',exact:true}).click();
      await page.waitForFunction(el=>el.getAttribute('aria-valuenow')==='80',await bar.elementHandle());
      if (capture) await capture('determinate-again');
    } else {
      assert.equal(await bar.getAttribute('aria-valuenow'),'35');
      assert.equal(await part('progress-value').textContent(),name==='api-value-renderer'?'Done: 35%':'35%');
      assert.equal(await part('progress-indicator').evaluate(el=>el.style.width),'35%');
    }
    assert.equal(await part('progress-track').count(),1);
    assert.equal(await bar.getAttribute('aria-labelledby'),await part('progress-label').getAttribute('id'));
  } else if (family === 'avatar') {
    await root.getByRole('button',{name:'Show avatar'}).click();
    if (name.endsWith('delayed')) {
      assert.equal(await part('avatar-fallback').evaluate(el=>getComputedStyle(el).visibility),'hidden');
      if (capture) await capture('fallback-hidden');
    }
    await part('avatar-fallback').waitFor({state:'visible'});
    assert.equal(await part('avatar-fallback').textContent(),'AB');
    if (capture) await capture('fallback-shown');
  } else if (family === 'typography') {
    assert.deepEqual(await root.locator('th').allTextContents(),["King's Treasury","People's happiness"]);
    assert.deepEqual(await root.locator('tbody tr').allTextContents(),['EmptyOverflowing','ModestSatisfied','FullEcstatic']);
  }
};
