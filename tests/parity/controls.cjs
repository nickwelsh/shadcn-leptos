// Explicitly hide the name only when the caller wants an icon-only control.
// In the inline-child cases, the component must not hide arbitrary children.
const hiddenRust = name => `html::span().class("sr-only").child("${name}")`;
const hiddenJsx = name => `<span className="sr-only">${name}</span>`;

module.exports = ({add, pascal}) => {
  for (const size of ['default', 'sm']) {
    for (const [state, rust, jsx] of [
      ['off', '', ''], ['on', '.default_checked(true)', 'defaultSelected'],
      ['disabled', '.default_checked(true).disabled(true)', 'defaultSelected isDisabled'],
    ]) {
      add('switch', `${size}-${state}`,
        `switch::switch().size(switch::SwitchSize::${pascal(size)})${rust}.child(${hiddenRust('Wi-Fi')})`,
        `<UI.Switch size="${size}" ${jsx}>${hiddenJsx('Wi-Fi')}</UI.Switch>`);
    }
  }
  add('switch', 'inline-child', 'switch::switch().child("Wi-Fi")', '<UI.Switch>Wi-Fi</UI.Switch>');
  add('switch', 'read-only', `switch::switch().default_checked(true).read_only(true).child(${hiddenRust('Wi-Fi')})`,
    `<UI.Switch defaultSelected isReadOnly>${hiddenJsx('Wi-Fi')}</UI.Switch>`);
  add('switch', 'controlled', `switch::switch().checked(true).child(${hiddenRust('Wi-Fi')})`,
    `<UI.Switch isSelected>${hiddenJsx('Wi-Fi')}</UI.Switch>`);

  for (const [state, rust, jsx] of [
    ['unchecked', '', ''], ['checked', '.default_selected(true)', 'defaultSelected'],
    ['mixed', '.indeterminate(true)', 'isIndeterminate'], ['disabled', '.disabled(true)', 'isDisabled'],
    ['read-only', '.read_only(true).default_selected(true)', 'isReadOnly defaultSelected'],
    ['controlled', '.selected(true)', 'isSelected'],
  ]) {
    add('checkbox', state, `checkbox::checkbox()${rust}.child(${hiddenRust('Notify me')})`,
      `<UI.Checkbox ${jsx}>${hiddenJsx('Notify me')}</UI.Checkbox>`);
  }
  add('checkbox', 'inline-child', 'checkbox::checkbox().child("Notify me")', '<UI.Checkbox>Notify me</UI.Checkbox>');

  for (const [name, props, jsx] of [
    ['empty', '', ''], ['selected', '.default_value("ground")', 'defaultValue="ground"'],
    ['disabled', '.default_value("ground").disabled(true)', 'defaultValue="ground" isDisabled'],
    ['inline-child', '', ''],
  ]) {
    const options = [['ground', 'Ground'], ['rush', 'Rush'], ['air', 'Air']];
    add('radio-group', name,
      `radio_group::radio_group().name("delivery-${name}").label("Delivery")${props}.child((${options.map(([id,label]) =>
        `radio_group::radio_group_item("${id}")${id === 'rush' ? '.disabled(true)' : ''}.child(${name === 'inline-child' ? JSON.stringify(label) : hiddenRust(label)})`).join(',')}))`,
      `<UI.RadioGroup name="delivery-${name}" aria-label="Delivery" ${jsx}><span>Delivery</span>${options.map(([id,label]) =>
        `<UI.RadioGroupItem value="${id}" ${id === 'rush' ? 'isDisabled' : ''}>${name === 'inline-child' ? label : hiddenJsx(label)}</UI.RadioGroupItem>`).join('')}</UI.RadioGroup>`);
  }

  for (const orientation of ['horizontal', 'vertical']) for (const variant of ['default', 'line']) {
    const name = `${orientation}-${variant}`;
    const selected = variant === 'line' ? 'billing' : 'account';
    const tabs = [['account','Account'], ['team','Team'], ['billing','Billing']];
    add('tabs', name,
      `html::form().child(tabs::tabs("settings-${name}", "Settings").variant(tabs::TabsVariant::${pascal(variant)}).orientation(tabs::TabsOrientation::${pascal(orientation)}).default_value("${selected}").items([${tabs.map(([id,label]) =>
        `tabs::tab("${id}", "${label}")${id === 'team' ? '.disabled(true)' : ''}.children(|| ("${label} preferences", html::input().attr("type","hidden").name("section").value("${id}")))`).join(',')}]))`,
      `<form><UI.Tabs orientation="${orientation}" defaultSelectedKey="${selected}"><UI.TabsList aria-label="Settings" variant="${variant}">${tabs.map(([id,label]) =>
        `<UI.TabsTrigger id="${id}" ${id === 'team' ? 'isDisabled' : ''}>${label}</UI.TabsTrigger>`).join('')}</UI.TabsList>${tabs.map(([id,label]) =>
        `<UI.TabsContent id="${id}">${label} preferences<input type="hidden" name="section" value="${id}"/></UI.TabsContent>`).join('')}</UI.Tabs></form>`);
  }

  for (const variant of ['default','outline']) for (const size of ['default','sm','lg']) {
    for (const selected of [false,true]) {
      add('toggle', `${variant}-${size}-${selected ? 'on' : 'off'}`,
        `toggle::toggle().variant(toggle::ToggleVariant::${pascal(variant)}).size(toggle::ToggleSize::${pascal(size)}).default_selected(${selected}).child("Bold")`,
        `<UI.Toggle variant="${variant}" size="${size}" defaultSelected={${selected}}>Bold</UI.Toggle>`);
    }
  }
  add('toggle', 'disabled', 'toggle::toggle().disabled(true).default_selected(true).child("Bold")',
    '<UI.Toggle isDisabled defaultSelected>Bold</UI.Toggle>');

  const items = [['left','Left'], ['center','Center'], ['right','Right']];
  // Cover both selection semantics, both axes, spacing zero vs nonzero,
  // inherited vs item-only styles and parent precedence over item props.
  for (const [name, mode, orientation, variant, size, spacing] of [
    ['single', 'single', 'horizontal'], ['multiple', 'multiple', 'horizontal'],
    ['vertical', 'single', 'vertical', 'outline', 'lg', 0],
    ['connected', 'multiple', 'horizontal', 'outline', 'sm', 0],
    ['spaced', 'multiple', 'vertical', 'default', 'default', 3],
    ['item-variants', 'single', 'horizontal'],
  ]) {
    const group = `toggle_group::toggle_group().label("Alignment").mode(toggle_group::ToggleGroupMode::${pascal(mode)}).orientation(toggle_group::ToggleGroupOrientation::${pascal(orientation)})`;
    const variantProps = variant ? `.variant(toggle_group::ToggleGroupVariant::${pascal(variant)}).size(toggle_group::ToggleGroupSize::${pascal(size)})` : '';
    const itemOverride = id => id === 'right' && (name === 'item-variants' || name === 'vertical');
    add('toggle-group', name,
      `${group}${variantProps}${spacing == null ? '' : `.spacing(${spacing})`}.default_value(vec!["left".to_string()]).child((${items.map(([id,label]) =>
        `toggle_group::toggle_group_item("${id}")${itemOverride(id) ? '.variant(toggle_group::ToggleGroupVariant::Outline).size(toggle_group::ToggleGroupSize::Sm)' : ''}${id === 'center' ? '.disabled(true)' : ''}.child("${label}")`).join(',')}))`,
      `<UI.ToggleGroup aria-label="Alignment" selectionMode="${mode}" orientation="${orientation}" defaultSelectedKeys={['left']} ${variant ? `variant="${variant}" size="${size}"` : ''} ${spacing == null ? '' : `spacing={${spacing}}`}>${items.map(([id,label]) =>
        `<UI.ToggleGroupItem id="${id}" ${itemOverride(id) ? 'variant="outline" size="sm"' : ''} ${id === 'center' ? 'isDisabled' : ''}>${label}</UI.ToggleGroupItem>`).join('')}</UI.ToggleGroup>`);
  }
};
