const assert = require('node:assert/strict');
const {open} = require('./modals.cjs');

module.exports = async (page, family, caseName) => {
  if (!['dialog', 'alert-dialog', 'drawer', 'sheet'].includes(family)) return;
  const swipe = family === 'drawer' && caseName.endsWith('-handle');
  const touch = family === 'drawer' && caseName === 'down';
  const escape = family === 'drawer' && caseName === 'up';
  const backdrop = ['implicit', 'dismissable', 'persistent-backdrop'].includes(caseName);
  const close = family === 'alert-dialog' ? {implicit: 'Cancel', default: 'Remove'}[caseName]
    : family === 'drawer' ? {'styled-buttons': 'Done'}[caseName]
    : {'persistent-backdrop': 'Close', 'no-icon-close': 'Done'}[caseName];
  if (!backdrop && !swipe && !touch && !escape && !close) return;

  // The static catalog freezes animations. RAC waits for entry and exit to
  // finish; let those finite animations run while exercising its actual UI.
  const motion = await page.addStyleTag({content: `[data-slot="${family}-overlay"], [data-slot="${family}-content"] {animation-play-state:running!important}`});
  try {
    const modal = await open(page, family, caseName);
    const slot = family === 'drawer' ? 'drawer-popup' : `${family}-content`;
    const panel = page.locator(`[data-slot="${slot}"]:visible`);
    if (family === 'drawer') assert.ok(await panel.evaluate(el => el === document.activeElement), 'Drawer takes initial focus');
    if (escape) {
      await page.keyboard.press('Tab');
      assert.equal(await page.evaluate(() => document.activeElement.dataset.slot), 'drawer-close');
      await page.keyboard.press('Escape');
    }
    if (backdrop) {
      const box = await panel.boundingBox();
      const {width, height} = page.viewportSize();
      const point = [[2,2], [width-3,2], [2,height-3], [width-3,height-3]].find(([x,y]) =>
        x < box.x || x >= box.x + box.width || y < box.y || y >= box.y + box.height);
      assert.ok(point, 'Expected exposed backdrop outside the panel');
      await page.mouse.click(...point);
      // Persistent cases have an explicit close assertion below: looking up
      // that button and pressing it must work without reopening the modal.
    }
    if (swipe) {
      const direction = caseName.split('-')[0];
      const [dx,dy] = {down:[0,1], up:[0,-1], left:[-1,0], right:[1,0]}[direction];
      const box = await panel.boundingBox();
      const handle = await panel.locator('[data-slot="drawer-swipe-handle"]').boundingBox();
      const x = handle.x + handle.width/2, y = handle.y + handle.height/2;
      const distance = 0.75 * (dx ? box.width : box.height);
      await page.mouse.move(x,y);
      await page.mouse.down();
      await page.mouse.move(x + dx*distance, y + dy*distance, {steps:12});
      await checkDrag(page, panel, box, dx, dy);
      await page.mouse.up();
    }
    if (touch) {
      const box = await panel.boundingBox();
      const x = box.x + box.width / 2, y = box.y + 3;
      // Content is selectable with a mouse, but swipes from content on touch.
      await page.mouse.move(x,y);
      await page.mouse.down();
      await page.mouse.move(x,y + box.height * 0.7,{steps:8});
      await page.mouse.up();
      assert.deepEqual(await panel.boundingBox(), box);
      // End any text selection; Base UI leaves touch selection handles alone.
      await page.mouse.click(x,y);
      if (page.context().browser().browserType().name() !== 'chromium') {
        // Desktop mouse handling above applies on every engine. Only CDP can
        // deliver a trusted multi-step touchscreen swipe through Playwright.
        await page.keyboard.press('Escape');
      } else {
        const session = await page.context().newCDPSession(page);
        try {
          await session.send('Emulation.setTouchEmulationEnabled', {enabled:true});
          assert.ok(await page.evaluate(() => matchMedia('(pointer: coarse)').matches));
          const input = (type, points) => session.send('Input.dispatchTouchEvent', {type, touchPoints:points});
          await input('touchStart', [{x,y}]);
          for (let i=1; i<=10; i++) await input('touchMove', [{x,y:y + i * box.height * 0.075}]);
          await checkDrag(page, panel, box, 0, 1);
          await input('touchEnd', []);
        } finally {
          await session.send('Emulation.setTouchEmulationEnabled', {enabled:false});
          await session.detach();
        }
      }
    }
    if (close) {
      if (caseName === 'no-icon-close') assert.equal(await modal.getByRole('button', {name:'Close', exact:true}).count(), 0);
      await modal.getByRole('button', {name:close, exact:true}).click();
    }
    await modal.waitFor({state:'hidden'});
    await page.waitForFunction(id => document.activeElement.closest('[data-case]')?.dataset.case === id, `${family}/${caseName}`);
  } finally {
    await motion.evaluate(el => el.remove());
  }
};

async function checkDrag(page, panel, origin, dx, dy) {
  assert.ok(await panel.evaluate(el => el.hasAttribute('data-swiping')));
  const drag = await panel.boundingBox();
  assert.ok(dx ? dx*(drag.x-origin.x)>0 && drag.y===origin.y : dy*(drag.y-origin.y)>0 && drag.x===origin.x,
    'The panel must track the gesture on its own axis before release');
  const opacity = await page.locator('[data-slot="drawer-overlay"]:visible').evaluate(el => Number(getComputedStyle(el).opacity));
  assert.ok(opacity>0 && opacity<1, 'The live swipe must fade the backdrop');
}
