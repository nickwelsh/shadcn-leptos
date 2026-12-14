const assert = require('node:assert/strict');
module.exports = async (page, family, name, capture) => {
  if (!name.startsWith('api-')) return;
  const root = page.locator(`[data-case="${family}/${name}"]`);
  const tabInto = async () => {
    await root.evaluate(root => {
      const sentinel = document.createElement('button');
      sentinel.style.position = 'absolute';
      sentinel.style.left = '-9999px';
      root.prepend(sentinel);
      sentinel.focus();
    });
    await page.keyboard.press('Tab');
    await root.evaluate(root => root.firstChild.remove());
  };
  if (['checkbox','switch'].includes(family) && name === 'api-form') {
    const input = root.getByRole(family,{name:'Accept',exact:true});
    const values = () => root.locator('form').evaluate(f => [...new FormData(f).entries()]);
    assert.deepEqual(await values(), []);
    assert.ok(await input.evaluate(el => el.validity.valueMissing));
    assert.equal(await root.locator('form').evaluate(form => form.checkValidity()), false);
    await input.press('Space');
    assert.ok(await input.isChecked());
    assert.ok(await input.evaluate(el => el.validity.valid));
    assert.equal(await root.locator('form').evaluate(form => form.checkValidity()), true);
    assert.deepEqual(await values(), [['choice','accepted']]);
    if (capture) await capture('checked-form');
    await input.press('Space');
    assert.deepEqual(await values(), []);
  } else if (['button','item'].includes(family) && name === 'api-anchor') {
    const link = root.getByRole('link',{name:'Read docs'});
    assert.equal(await link.evaluate(el => el.tagName),'A');
    await tabInto();
    assert.ok(await link.evaluate(el => el === document.activeElement));
    await link.press('Enter');
    assert.equal(await page.evaluate(() => location.hash), `#${family}-target`);
  } else if (family === 'table' && name === 'api-grid-selection-sort') {
    await tabInto();
    assert.equal(await page.evaluate(() => document.activeElement.textContent), 'Tea3');
    await page.keyboard.press('ArrowRight');
    assert.equal(await page.evaluate(() => document.activeElement.textContent), 'Tea');
    await page.keyboard.press('ArrowDown');
    assert.equal(await page.evaluate(() => document.activeElement.textContent), 'Coffee');
    await page.keyboard.press('Space');
    assert.equal(await root.locator('output').textContent(),'coffee|');
    assert.equal(await root.getByRole('row').filter({hasText:'Coffee'}).getAttribute('aria-selected'),'true');
    if (capture) await capture('selected-row');
    const head = root.getByRole('columnheader',{name:'Name'});
    await head.click();
    assert.equal(await root.locator('output').textContent(),'coffee|name:ascending');
    assert.equal(await head.getAttribute('aria-sort'),'ascending');
    if (capture) await capture('sort-ascending');
    await head.click();
    assert.equal(await root.locator('output').textContent(),'coffee|name:descending');
    assert.equal(await head.getAttribute('aria-sort'),'descending');
  }
};
