const assert = require('node:assert/strict');
module.exports = async (page, family, name, capture) => {
  const root = page.locator(`[data-case="${family}/${name}"]`);
  const output = root.locator('output');
  if (family === 'data-table') {
    await root.getByRole('button',{name:'Hide email'}).click();
    assert.equal(await root.getByRole('columnheader', {name:'Email'}).count(), 0);
    if (capture) await capture('hidden-column');
    await root.getByText('Ada',{exact:true}).click();
    assert.ok((await output.textContent()).split('|')[0].split(',').includes('0'));
    if (name === 'api-controlled-selection') {
      assert.equal(await root.locator('[aria-selected=true]').filter({hasText:'Bo'}).count(),1);
      assert.equal(await root.locator('[aria-selected=true]').filter({hasText:'Ada'}).count(),0);
    }
    await root.getByRole('button',{name:'Copy name'}).first().click();
    assert.ok((await output.textContent()).endsWith('|Ada'));
    if (capture) await capture('selected-row-action');
  } else if (family === 'carousel') {
    await root.getByRole('button',{name:'Last slide'}).click();
    await page.waitForFunction(id=>document.querySelector(`[data-case="${id}"] output`).textContent==='2',`${family}/${name}`);
    if (capture) await capture('external-last-slide');
    await root.getByRole('button',{name:'Advance',exact:true}).click();
    await page.waitForFunction(id=>document.querySelector(`[data-case="${id}"] output`).textContent==='0',`${family}/${name}`);
    const viewport = root.locator('[data-slot=carousel-content]');
    assert.ok(await viewport.evaluate(e=>Math.abs(e.scrollLeft)<2));
    if(name==='api-looping') {
      await root.getByRole('button',{name:'Previous slide'}).click();
      await page.waitForFunction(id=>document.querySelector(`[data-case="${id}"] output`).textContent==='2',`${family}/${name}`);
    }
    // Put the composed and shortcut cases at the same starting edge.
    await root.getByRole('button',{name:'Last slide'}).click();
    await root.getByRole('button',{name:'Advance',exact:true}).click();
    await page.waitForFunction(id=>document.querySelector(`[data-case="${id}"] output`).textContent==='0',`${family}/${name}`);
    await page.waitForFunction(el=>Math.abs(el.querySelector('[data-slot=carousel-item]').getBoundingClientRect().right-el.getBoundingClientRect().right)<.001,await viewport.elementHandle());
    const box=await viewport.boundingBox();
    const slide=await viewport.locator('[data-slot=carousel-item]').first().boundingBox();
    await page.mouse.move(box.x+box.width*.2,box.y+box.height/2);
    await page.mouse.down();
    // Drag exactly one slide and pause while held. This tests looping through
    // a deliberate drag, without turning browser-dependent event timing into
    // a fling whose spring can stop at a fractional pixel upstream.
    await page.mouse.move(box.x+box.width*.2+slide.width,box.y+box.height/2,{steps:12});
    await page.waitForTimeout(250);
    // A wall-clock pause alone does not guarantee Embla rendered its held
    // endpoint. Observe that before releasing its spring. Native scroll-snap
    // wraps on release instead; both must settle at the same edge below.
    if (await output.getAttribute('data-settled') !== null) {
      await page.waitForFunction(el=>Math.abs(el.querySelector('[data-slot=carousel-item]:last-child').getBoundingClientRect().right-el.getBoundingClientRect().right)<.001,await viewport.elementHandle());
      await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
    }
    await page.mouse.up();
    await page.waitForFunction(id=>document.querySelector(`[data-case="${id}"] output`).textContent==='2',`${family}/${name}`);
    // Embla emits select when a drag chooses its destination, before its RAF
    // spring settles. A spring can cross its destination before coming to rest.
    // Wait for the public settle event in the reference fixture, then check the
    // actual last slide in both it and the native scroll-snap implementation.
    await page.waitForFunction(id=>{
      const output=document.querySelector(`[data-case="${id}"] output`);
      if(output.dataset.settled==='false') return false;
      const viewport=document.querySelector(`[data-case="${id}"] [data-slot=carousel-content]`);
      const last=viewport.querySelector('[data-slot=carousel-item]:last-child').getBoundingClientRect();
      const outer=viewport.getBoundingClientRect();
      return Math.abs(last.right-outer.right)<.01;
    },`${family}/${name}`);
    if (capture) await capture('gesture-looped-to-last');
  } else if (family === 'resizable') {
    if (name.startsWith('api-bounds-')) {
      const handle=root.getByRole('separator');
      const vertical=name.endsWith('vertical');
      const waitForBounds=async values=>{
        const expected=values.join(',');
        await page.waitForFunction(({id,expected})=>{
          const output=document.querySelector(`[data-case="${id}"] output`);
          return output.textContent===expected&&output.dataset.resized===expected;
        },{id:`${family}/${name}`,expected});
        assert.equal(Number(await handle.getAttribute('aria-valuenow')),values[0]);
        const extents=await root.locator('[data-slot=resizable-panel]').evaluateAll((panels,vertical)=>panels.map(e=>e.getBoundingClientRect()[vertical?'height':'width']),vertical);
        const total=extents.reduce((sum,n)=>sum+n,0);
        extents.forEach((extent,i)=>assert.ok(Math.abs(extent/total*100-values[i])<1,'Rendered panels obey callback percentages'));
      };
      await handle.focus();
      // Home/End request sizes outside BOTH configured bounds, not an interior
      // resize. An extra arrow at each limit must leave layout/payload intact.
      await page.keyboard.press('Home');
      await waitForBounds([20,80]);
      await page.keyboard.press(vertical?'ArrowUp':'ArrowLeft');
      await waitForBounds([20,80]);
      if (capture) await capture('minimum-clamped');
      await page.keyboard.press('End');
      await waitForBounds([60,40]);
      await page.keyboard.press(vertical?'ArrowDown':'ArrowRight');
      await waitForBounds([60,40]);
      if (capture) await capture('maximum-clamped');
      return;
    }
    const handle=root.getByRole('separator').nth(1);
    const vertical=name.endsWith('vertical');
    // The pinned upstream keyboard handler transfers five percentage points
    // between these adjacent panels, leaving the first panel unchanged.
    const initial=[30,40,30],step=5;
    const resized=[initial[0],initial[1]-step,initial[2]+step];
    const collapsed=[resized[0],0,resized[1]+resized[2]];
    const waitForLayout=async values=>{
      const expected=values.join(',');
      await page.waitForFunction(({id,expected})=>document.querySelector(`[data-case="${id}"] output`).textContent===expected,{id:`${family}/${name}`,expected});
      assert.equal(await output.textContent(),expected);
      const callbackExpected=['',...values.slice(1)].join(',');
      await page.waitForFunction(({id,expected})=>document.querySelector(`[data-case="${id}"] output`).dataset.resized===expected,{id:`${family}/${name}`,expected:callbackExpected});
      assert.equal(await output.getAttribute('data-resized'),callbackExpected,'Resize callback reports both changed panel indices and sizes, not the untouched panel');
    };
    assert.equal(await handle.getAttribute('aria-orientation'),vertical?'horizontal':'vertical');
    await handle.focus();
    await page.keyboard.press(vertical?'ArrowUp':'ArrowLeft');
    await waitForLayout(resized);
    const middle=root.locator('[data-slot=resizable-panel]').nth(1);
    assert.equal(Number(await handle.getAttribute('aria-valuenow')),resized[1]);
    if (capture) await capture('three-panels-resized');
    await page.keyboard.press('Enter');
    await waitForLayout(collapsed);
    assert.equal(Number(await handle.getAttribute('aria-valuenow')),0);
    // Group is a generic upstream div without aria-orientation. Separator
    // orientation describes the divider, perpendicular to the resizing axis.
    assert.ok(await middle.evaluate((e,vertical)=>e.getBoundingClientRect()[vertical?'height':'width']<2,vertical));
    if (capture) await capture('middle-panel-collapsed');
    await page.keyboard.press('Enter');
    await waitForLayout(resized);
    assert.equal(Number(await handle.getAttribute('aria-valuenow')),resized[1]);
  } else if (family === 'chart') {
    if (name === 'api-container-style') {
      const container=root.locator('[data-slot=chart]');
      assert.equal(await container.count(),1);
      assert.deepEqual(await container.evaluate(e=>['desktop','mobile'].map(key=>getComputedStyle(e).getPropertyValue(`--color-${key}`).trim())),['#2563eb','#e11d48']);
      const swatches=root.getByRole('img',{name:'Series colors'}).locator('rect');
      assert.deepEqual(await swatches.evaluateAll(elements=>elements.map(e=>getComputedStyle(e).fill)),['rgb(37, 99, 235)','rgb(225, 29, 72)']);
      assert.ok(await swatches.evaluateAll(elements=>elements.every(e=>{const r=e.getBoundingClientRect();return r.width>0&&r.height>0})));
      if (capture) await capture('public-container-series-style');
      return;
    }
    assert.ok((await root.textContent()).includes('Desktop / Mobile'));
    await page.waitForFunction(id=>{
      const chart=document.querySelector(`[data-case="${id}"] [data-slot=chart]`);
      const container=chart?.getBoundingClientRect(),svg=chart?.querySelector('svg')?.getBoundingClientRect();
      return container&&svg&&container.height>0&&svg.width>0&&svg.height>0&&svg.width<=container.width+1&&svg.height<=container.height+1;
    },`${family}/${name}`);
    const waitForTooltip=async text=>{
      await page.waitForFunction(({id,text})=>document.querySelector(`[data-case="${id}"] [role=tooltip]`)?.textContent===text,{id:`${family}/${name}`,text});
    };
    const marks=root.locator('[data-series]');
    if(await marks.count()) {
      assert.ok(await marks.evaluateAll(elements=>elements.every(e=>{
        const rect=e.getBoundingClientRect();
        return rect.width>0&&rect.height>0;
      })), 'Every series must have visible, nonzero plot marks');
      await marks.first().focus();
      await waitForTooltip('Desktop: 10 / Mobile: 20');
      await marks.nth(1).focus();
      await waitForTooltip('Desktop: 20 / Mobile: 10');
      await marks.nth(2).focus();
      await waitForTooltip('Desktop: 10 / Mobile: 20');
      await marks.nth(2).evaluate(e=>e.blur());
      await marks.first().hover({force:true});
      await waitForTooltip('Desktop: 10 / Mobile: 20');
      if (capture) await capture('desktop-january-hover');
      await marks.nth(3).hover({force:true});
      await waitForTooltip('Desktop: 20 / Mobile: 10');
      if (capture) await capture('mobile-february-hover');
      await marks.nth(2).hover({force:true});
      await waitForTooltip('Desktop: 10 / Mobile: 20');
    } else {
      // Recharts' shared tooltip reports both series for the hovered category.
      const plot=root.locator('.recharts-surface');
      const box=await plot.boundingBox();
      const hoverPoint=async (series,category)=>{
        if(name==='api-series-bar') {
          await root.locator('.recharts-bar-rectangle').nth(series*2+category).hover({force:true});
        } else {
          // dot=false leaves no focusable circles upstream. Target the actual
          // endpoint of each line, not just an arbitrary category hit region.
          const value=[[10,20],[20,10]][series][category];
          await page.mouse.move(box.x+(category?box.width-5:5),box.y+5+(box.height-10)*(1-value/20));
        }
      };
      await hoverPoint(0,0);
      await waitForTooltip('Desktop: 10 / Mobile: 20');
      if (capture) await capture('desktop-january-hover');
      await hoverPoint(1,1);
      await waitForTooltip('Desktop: 20 / Mobile: 10');
      if (capture) await capture('mobile-february-hover');
      await hoverPoint(1,0);
      await waitForTooltip('Desktop: 10 / Mobile: 20');
    }
    if (capture) await capture('series-tooltip-and-legend');
    await page.mouse.move(0,0);
  } else if (family === 'message-scroller') {
    if (name === 'api-visible-messages') {
      await root.getByRole('button',{name:'Message 3',exact:true}).click();
      await page.waitForFunction(id=>document.querySelector(`[data-case="${id}"] output`).textContent.split(',').includes('3'),`${family}/${name}`);
      assert.ok(!(await output.textContent()).split(',').includes('1'));
      if (capture) await capture('message-3-visible');
      await root.getByRole('button',{name:'Scroll to start',exact:true}).click();
      await page.waitForFunction(id=>document.querySelector(`[data-case="${id}"] output`).textContent.split(',').includes('1'),`${family}/${name}`);
      return;
    }
    await page.waitForFunction(id=>document.querySelector(`[data-case="${id}"] output`).textContent.startsWith('true:'),`${family}/${name}`);
    const before=await output.textContent();
    await root.getByRole('button',{name:'Jump'}).click();
    await page.waitForFunction(({id,before})=>document.querySelector(`[data-case="${id}"] output`).textContent!==before,{id:`${family}/${name}`,before});
    assert.equal(await output.textContent(),name.endsWith('start')?'true:false:true':'true:true:false');
    if (capture) await capture('controller-jump');
  } else if (family === 'scroll-area') {
    const viewport=root.locator('[data-slot=scroll-area-viewport]');
    const horizontal=name.includes('horizontal');
    const state=()=>viewport.evaluate((e,h)=>({value:Math.abs(h?e.scrollLeft:e.scrollTop),max:h?e.scrollWidth-e.clientWidth:e.scrollHeight-e.clientHeight}),horizontal);
    const waitForOffset=async predicate=>{
      await page.waitForFunction(({id,h,condition})=>{
        const e=document.querySelector(`[data-case="${id}"] [data-slot=scroll-area-viewport]`);
        const value=Math.abs(h?e.scrollLeft:e.scrollTop),max=h?e.scrollWidth-e.clientWidth:e.scrollHeight-e.clientHeight;
        return condition==='end'?max>0&&Math.abs(value-max)<2:condition==='start'?value===0:condition==='wheel'?Math.abs(value-Math.min(64,max))<0.01:value>2&&value<max;
      },{id:`${family}/${name}`,h:horizontal,condition:predicate});
    };
    await viewport.focus(); await page.keyboard.press('End');
    await waitForOffset('end');
    await viewport.evaluate(e=>e.blur());
    if (capture) await capture('scrollbar-end');
    await viewport.focus(); await page.keyboard.press('Home');
    await waitForOffset('start');
    await viewport.evaluate(e=>e.blur());
    // A real wheel gesture must move the native viewport and hence the thumb.
    await viewport.hover();
    await page.mouse.wheel(horizontal?64:0,horizontal?0:64);
    // WebKit delivers intermediate offsets before the full wheel delta settles.
    await waitForOffset('wheel');
    assert.ok((await state()).value>0);
    if (capture) await capture('native-wheel-scroll');
    await viewport.focus(); await page.keyboard.press('Home');
    await waitForOffset('start');
    await viewport.evaluate(e=>e.blur());
    const thumb=root.locator('[data-slot=scroll-area-thumb]');
    const track=root.locator('[data-slot=scroll-area-scrollbar]');
    const before=await thumb.boundingBox(),rail=await track.boundingBox();
    assert.ok(before&&rail);
    // Grab the thumb, not a synthetic track/value attribute. Moving half the
    // measured travel must visibly scroll the content in both implementations.
    const start={x:before.x+before.width/2,y:before.y+before.height/2};
    const distance=((horizontal?rail.width-before.width:rail.height-before.height)-2)/2;
    await page.mouse.move(start.x,start.y); await page.mouse.down();
    await page.mouse.move(start.x+(horizontal?distance:0),start.y+(horizontal?0:distance),{steps:8});
    await page.mouse.up(); await waitForOffset('middle');
    const after=await state();
    assert.ok(after.value>after.max*.4&&after.value<after.max*.6);
    const moved=await thumb.boundingBox();
    assert.ok(horizontal?moved.x>before.x:moved.y>before.y);
    if (capture) await capture('dragged-scrollbar');
  }
};
