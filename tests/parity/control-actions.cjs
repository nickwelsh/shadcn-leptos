const assert = require('node:assert/strict');

// Run against an untouched case on each page after taking baseline images.
// No generated IDs, focus from another fixture, or framework-specific markup.
module.exports = async (page, family, caseName) => {
  const root = page.locator(`[data-case="${family}/${caseName}"]`);
  const role = (role, name) => root.getByRole(role, {name, exact:true});
  const focused = loc => loc.evaluate(el => el === el.ownerDocument.activeElement);
  if (family === 'switch' || family === 'checkbox') {
    const input = role(family, family === 'switch' ? 'Wi-Fi' : 'Notify me');
    if (caseName.includes('disabled')) {
      assert.ok(await input.isDisabled());
      return;
    }
    if (family === 'checkbox' && caseName === 'mixed') {
      assert.ok(await input.evaluate(el => el.indeterminate));
      await input.press('Space');
      assert.ok(await input.evaluate(el => el.indeterminate));
      assert.equal(await root.locator('[data-slot="checkbox-indicator"] > svg').count(), 1);
      return;
    }
    const fixed = ['read-only','controlled'].includes(caseName);
    const initial = fixed || caseName.endsWith('-on') || caseName === 'checked';
    assert.equal(await input.isChecked(), initial);
    await input.press('Space');
    assert.equal(await input.isChecked(), fixed ? initial : !initial);
    if (family === 'checkbox') {
      assert.equal(await root.locator('[data-slot="checkbox-indicator"] > svg').count(), Number(fixed ? initial : !initial));
    } else {
      assert.equal(await root.locator('[data-slot="switch-thumb"]').getAttribute('data-selected'), (fixed ? initial : !initial) ? 'true' : null);
    }
    await root.locator(`[data-slot="${family}"]`).click();
    assert.equal(await input.isChecked(), initial);
  } else if (family === 'radio-group') {
    assert.equal(await role('radiogroup','Delivery').count(), 1);
    assert.ok(await role('radio','Rush').isDisabled());
    const ground = role('radio','Ground'), air = role('radio','Air');
    assert.equal(await ground.isChecked(), caseName === 'disabled' || caseName === 'selected');
    if (caseName === 'disabled') {
      assert.ok(await ground.isDisabled());
      assert.ok(await air.isDisabled());
      return;
    }
    await ground.press('ArrowDown');
    assert.ok(await focused(air));
    assert.ok(await air.isChecked());
    assert.ok(!await ground.isChecked());
    await air.press('ArrowDown');
    assert.ok(await focused(ground));
    assert.ok(await ground.isChecked());
    assert.ok(!await air.isChecked());
  } else if (family === 'tabs') {
    const vertical = caseName.startsWith('vertical');
    assert.equal(await role('tablist','Settings').getAttribute('aria-orientation'), vertical ? 'vertical' : 'horizontal');
    assert.ok(await role('tab','Team').isDisabled());
    const account = role('tab','Account'), billing = role('tab','Billing');
    const initial = caseName.endsWith('line') ? billing : account;
    assert.equal(await initial.getAttribute('aria-selected'), 'true');
    await initial.press('Home');
    assert.ok(await focused(account));
    if (!vertical) {
      await account.press('ArrowDown');
      assert.ok(await focused(account));
    }
    await account.press(vertical ? 'ArrowDown' : 'ArrowRight');
    assert.ok(await focused(billing));
    assert.equal(await billing.getAttribute('aria-selected'), 'true');
    assert.equal(await role('tabpanel','Billing').textContent(), 'Billing preferences');
    await billing.press('Tab');
    assert.ok(await focused(role('tabpanel','Billing')));
    const submitted = () => root.locator('form').evaluate(form=>new FormData(form).getAll('section'));
    assert.deepEqual(await submitted(), ['billing']);
    await account.click();
    assert.deepEqual(await submitted(), ['account']);
  } else if (family === 'toggle') {
    const button = role('button','Bold');
    const initial = caseName === 'disabled' || caseName.endsWith('-on');
    assert.equal(await button.getAttribute('aria-pressed'), String(initial));
    if (caseName === 'disabled') {
      assert.ok(await button.isDisabled());
      return;
    }
    await button.press('Space');
    assert.equal(await button.getAttribute('aria-pressed'), String(!initial));
    await button.press('Enter');
    assert.equal(await button.getAttribute('aria-pressed'), String(initial));
  } else if (family === 'toggle-group') {
    const single = ['single','vertical','item-variants'].includes(caseName);
    const vertical = ['vertical','spaced'].includes(caseName);
    const group = role(single ? 'radiogroup' : 'toolbar','Alignment');
    assert.equal(await group.getAttribute('aria-orientation'), vertical ? 'vertical' : 'horizontal');
    const item = name => role(single ? 'radio' : 'button',name);
    const state = name => item(name).getAttribute(single ? 'aria-checked' : 'aria-pressed');
    assert.ok(await item('Center').isDisabled());
    assert.equal(await state('Left'), 'true');
    await item('Left').press(vertical ? 'ArrowDown' : 'ArrowRight');
    assert.ok(await focused(item('Right')));
    assert.equal(await state('Right'), 'false', 'arrow navigation moves focus, not selection');
    await item('Right').press('Space');
    assert.equal(await state('Right'), 'true');
    assert.equal(await state('Left'), String(!single));
    await item('Right').press('Enter');
    assert.equal(await state('Right'), 'false');
  }
};
