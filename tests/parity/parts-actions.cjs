const assert = require('node:assert/strict');

module.exports = async (page, family, name) => {
  const cell = page.locator(`[data-case="${family}/${name}"]`);
  const slot = key => cell.locator(`[data-slot="${key}"]`);
  if (family === 'table' && name === 'with-footer') {
    await cell.evaluate(cell => {
      const sentinel = document.createElement('button');
      cell.prepend(sentinel);
      sentinel.focus();
    });
    await page.keyboard.press('Tab');
    await cell.evaluate(cell => cell.firstChild.remove());
    assert.equal(await page.evaluate(() => document.activeElement.textContent), 'Tea3');
    await page.keyboard.press('ArrowRight');
    assert.equal(await page.evaluate(() => document.activeElement.textContent), 'Tea');
    await page.keyboard.press('ArrowDown');
    assert.equal(await page.evaluate(() => document.activeElement.textContent), 'Total');
  } else if (family === 'input-group' && (name === 'defaults' || name === 'block-start-icon-xs-ghost')) {
    const input = cell.getByRole('textbox', {name:'Address'});
    const textarea = name !== 'defaults';
    await cell.getByText('To', {exact:true}).click();
    assert.equal(await input.evaluate(el => el === document.activeElement), !textarea);
    await input.fill('hello');
    const button = cell.getByRole('button');
    // A click on a descendant of a button must not redirect focus to the input.
    await button.locator('span').click();
    assert.ok(await button.evaluate(el => el === document.activeElement));
    assert.equal(await input.inputValue(), 'hello');
  } else if (family === 'input') {
    const input = cell.getByLabel('Field');
    if (name === 'text') {
      await input.fill('Ada');
      assert.equal(await input.inputValue(), 'Ada');
    } else if (name === 'disabled') assert.ok(await input.isDisabled());
    else if (name === 'readonly') assert.equal(await input.isEditable(), false);
    else if (name === 'email-invalid') {
      assert.ok(await input.evaluate(el => el.validity.typeMismatch));
      await input.fill('ada@example.org');
      assert.ok(await input.evaluate(el => el.validity.valid));
    } else if (name === 'file') assert.equal(await input.getAttribute('accept'), 'image/*');
  } else if (family === 'native-select') {
    const select = cell.getByRole('combobox', {name:'Fruit'});
    const disabled = name.endsWith('-disabled');
    assert.equal(await select.isDisabled(), disabled);
    assert.ok(await select.getByRole('option', {name:'Apple'}).isDisabled());
    if (!disabled) {
      assert.ok(await select.evaluate(el => el.validity.valueMissing));
      await select.selectOption('pear');
      assert.ok(await select.evaluate(el => el.validity.valid));
    }
    assert.equal(await select.evaluate(el => new FormData(el.form).get('fruit')), disabled ? null : 'pear');
  } else if (family === 'accordion') {
    const first = cell.getByRole('button', {name:'Shipping'});
    const second = cell.getByRole('button', {name:'Returns'});
    const expanded = name.endsWith('-open');
    const multiple = name.startsWith('multiple-');
    assert.equal(await first.getAttribute('aria-expanded'), String(expanded));
    assert.equal(await second.getAttribute('aria-expanded'), String(multiple && expanded));
    assert.ok(await cell.getByRole('button', {name:'Sold out'}).isDisabled());
    if (!expanded) await first.press('Enter');
    if (multiple && expanded) await second.click();
    assert.equal(await second.getAttribute('aria-expanded'), 'false');
    await second.press('Space');
    assert.equal(await second.getAttribute('aria-expanded'), 'true');
    assert.equal(await first.getAttribute('aria-expanded'), String(multiple));
    const panel = slot('accordion-content').nth(1);
    assert.equal(await panel.getAttribute('aria-labelledby'), await second.getAttribute('id'));
    assert.equal(await second.getAttribute('aria-controls'), await panel.getAttribute('id'));
  } else if (family === 'collapsible' || (family === 'trace' && name.startsWith('details-'))) {
    const prefix = family === 'trace' ? 'trace-collapsible' : 'collapsible';
    const open = name.split('-').includes('open');
    const button = slot(`${prefix}-trigger`);
    const panel = slot(`${prefix}-content`);
    assert.equal(await button.getAttribute('aria-expanded'), String(open));
    assert.equal(await button.getAttribute('aria-controls'), await panel.getAttribute('id'));
    assert.equal(await panel.getAttribute('aria-labelledby'), await button.getAttribute('id'));
    assert.equal(await panel.getAttribute('aria-hidden'), String(!open));
    if (name.endsWith('-disabled')) assert.ok(await button.isDisabled());
    else {
      await button.press('Enter');
      assert.equal(await panel.getAttribute('aria-hidden'), String(open));
      await button.click();
      assert.equal(await button.getAttribute('aria-expanded'), String(open));
    }
  } else if (family === 'separator') {
    const separator = cell.getByRole('separator');
    assert.equal(await separator.evaluate(el => el.tagName), name === 'vertical' ? 'DIV' : 'HR');
    if (name === 'vertical') assert.equal(await separator.getAttribute('aria-orientation'), 'vertical');
  } else if (family === 'aspect-ratio') {
    const ratio = {square:1,landscape:16/9,portrait:3/4}[name];
    const {width,height} = await slot('aspect-ratio').boundingBox();
    assert.ok(Math.abs(width / height - ratio) < 0.001);
  } else if (family === 'progress') {
    const bar = cell.getByRole('progressbar', {name:'Uploading'});
    const [min,max,now,text,width] = {
      empty:[0,100,0,'0%',0], complete:[0,100,100,'100%',100], offset:[10,60,35,'Half done',50],
      'above-max':[0,100,100,'100%',100], 'below-min':[20,100,20,'0%',0],
      'zero-range':[5,5,5,'0%',0], indeterminate:[0,100,null,null,100],
    }[name];
    assert.equal(await bar.getAttribute('aria-valuemin'), String(min));
    assert.equal(await bar.getAttribute('aria-valuemax'), String(max));
    assert.equal(await bar.getAttribute('aria-valuenow'), now === null ? null : String(now));
    assert.equal(await bar.getAttribute('aria-valuetext'), text);
    assert.equal(await slot('progress-value').textContent(), text ?? '');
    assert.equal(await slot('progress-indicator').evaluate(el => el.style.width), `${width}%`);
  } else if (family === 'spinner') {
    assert.equal(await cell.getByRole('status', {name:'Loading'}).evaluate(el => el.localName), 'svg');
  }
};
