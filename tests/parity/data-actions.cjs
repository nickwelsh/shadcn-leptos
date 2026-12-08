const assert = require('node:assert/strict');

module.exports = async (page, family, name) => {
  const root = page.locator(`[data-case="${family}/${name}"]`);
  const output = root.locator('output');
  const day = (calendar, number) => calendar.getByText(String(number), {exact:true});
  if (family === 'calendar') {
    const grid = root.getByRole('grid');
    await day(grid.locator('td:not([data-outside-month]):not(:has([data-outside-month]))'),29).waitFor();
    const selected = grid.locator('td[aria-selected="true"]');
    if (name === 'disabled') {
      assert.ok(await grid.locator('td').filter({hasText:/^15$/}).isDisabled());
      assert.equal(await selected.count(), 0);
      assert.equal((await output.textContent()).trim(), '');
    } else if (name === 'range') {
      await day(grid,20).click();
      await day(grid,17).click();
      assert.equal(await output.textContent(), '17–20');
      assert.deepEqual(await selected.allTextContents(), ['17','18','19','20']);
    } else {
      if (name === 'unavailable') {
        assert.ok(await grid.locator('td').filter({hasText:/^16$/}).isDisabled());
      } else {
        await root.locator('header').getByRole('button',{name:/next/i}).click();
        await root.getByText('March 2024', {exact:true}).first().waitFor();
        await root.locator('header').getByRole('button',{name:/previous/i}).click();
      }
      await day(grid,26).click();
      await page.keyboard.press('ArrowRight');
      await page.keyboard.press('Enter');
      assert.equal(await output.textContent(), '27');
      assert.equal(await selected.textContent(), '27');
    }
  } else if (family === 'date-picker') {
    const filled = name === 'selected';
    const trigger = root.getByRole('button',{name:filled ? '2024-02-15' : 'Pick a date',exact:true});
    const field = root.locator('input[name=appointment]');
    assert.equal(await field.inputValue(), filled ? '2024-02-15' : '');
    await trigger.click();
    const panel = page.locator('[data-slot="popover-content"]:visible').filter({has:page.getByRole('grid')});
    await panel.waitFor();
    if (filled) {
      await day(panel,22).click();
      await panel.waitFor({state:'hidden'});
      assert.equal(await field.inputValue(), '2024-02-22');
      assert.equal(await output.textContent(), '22');
      await root.getByRole('button',{name:'2024-02-22',exact:true}).click();
      await panel.waitFor();
      assert.equal(await panel.locator('td[aria-selected=true]').textContent(), '22');
    }
    await page.keyboard.press('Escape');
    await panel.waitFor({state:'hidden'});
    assert.equal(await field.inputValue(), filled ? '2024-02-22' : '');
  } else if (family === 'data-table') {
    const prev = root.getByRole('button',{name:'Previous'}), next = root.getByRole('button',{name:'Next'});
    const status = root.getByRole('status');
    const names = () => root.locator('tbody tr td:first-child').allTextContents();
    assert.ok(await prev.isDisabled());
    if (name === 'empty') {
      assert.deepEqual(await names(), ['No results.']);
      assert.ok(await next.isDisabled());
      return;
    }
    assert.deepEqual(await names(), ['Zoe','Ada']);
    await next.click();
    assert.equal(await status.textContent(), 'Page 2 of 2');
    assert.deepEqual(await names(), ['Bo']);
    assert.ok(await next.isDisabled());
    const heading = root.getByRole('columnheader', {name:/Name/});
    await heading.getByText('Name',{exact:true}).click();
    assert.equal(await heading.getAttribute('aria-sort'), 'ascending');
    assert.deepEqual(await names(), ['Ada','Bo']);
    await heading.getByText('Name',{exact:true}).click();
    assert.deepEqual(await names(), ['Zoe','Bo']);
    const filter = root.getByRole('searchbox');
    await filter.fill('pARiS');
    assert.equal(await status.textContent(), 'Page 1 of 1');
    assert.deepEqual(await names(), ['Zoe','Bo']);
    await filter.fill('not found');
    assert.deepEqual(await names(), ['No results.']);
    await filter.fill('');
    await next.click(); await prev.click();
    assert.deepEqual(await names(), ['Zoe','Bo']);
  } else if (family === 'combobox') {
    const input = root.getByRole('combobox', {name:'Cities'});
    if (name === 'disabled') {
      assert.ok(await input.isDisabled());
      assert.equal(await input.inputValue(),'Paris');
      return;
    }
    if (name === 'multiple') {
      await root.locator('[data-slot="combobox-chip"]').filter({hasText:'Paris'}).getByRole('button').click();
      assert.equal(await output.textContent(),'lyo');
      await input.press('Backspace');
      assert.equal(await output.textContent(),'');
    } else assert.equal(await input.inputValue(), name === 'single' ? '' : 'Paris');
    await input.fill('lil');
    const option = page.getByRole('option',{name:'Lille',exact:true});
    await option.waitFor();
    assert.equal(await page.getByRole('option',{name:'Paris',exact:true}).count(),0);
    if (name === 'selected') {
      await input.press('ArrowDown');
      assert.equal(await input.getAttribute('aria-activedescendant'), await option.getAttribute('id'));
      await input.press('Enter');
    } else await option.click();
    assert.equal(await output.textContent(),'lil');
    if (name === 'multiple' || name === 'controlled') {
      assert.equal(await input.getAttribute('aria-expanded'), 'true');
      if (name === 'multiple') {
        assert.equal(await root.locator('[data-slot="combobox-chip"]').textContent(), 'Lille');
      } else assert.equal(await input.inputValue(), 'lil');
      await input.press('Escape');
      await page.getByRole('listbox',{name:'Cities'}).waitFor({state:'hidden'});
      assert.equal(await input.inputValue(), name === 'multiple' ? '' : 'Paris');
    } else assert.equal(await input.inputValue(),'Lille');
    if (name === 'single') {
      await input.fill('missing');
      await page.locator('[data-slot="combobox-empty"]:visible').waitFor();
      await input.press('Escape');
      assert.equal(await input.getAttribute('aria-expanded'), 'false');
      assert.equal(await input.inputValue(), 'Lille');
    }
  } else if (family === 'command') {
    const input = root.getByRole('searchbox',{name:'Commands'});
    if (name === 'actions') {
      await input.fill('save');
      assert.deepEqual(await root.getByRole('menu',{name:'Commands'}).getByRole('menuitem').allTextContents(), ['Save file']);
      await input.press('ArrowDown');
      await input.press('Enter');
      assert.equal(await output.textContent(), 'save');
      await input.fill('');
      await root.getByText('Close window',{exact:true}).click();
      assert.equal(await output.textContent(), 'close');
      await input.fill('nothing matches');
    }
    await root.getByText('No results found.',{exact:true}).waitFor();
    assert.equal(await root.locator('[data-slot="command-item"]').count(),0);
  }
};
