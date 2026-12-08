module.exports = ({add, pascal}) => {
  const aligns = ['inline-start', 'inline-end', 'block-start', 'block-end'];
  const sizes = ['xs', 'sm', 'icon-xs', 'icon-sm'];
  const variants = ['ghost', 'default', 'outline', 'secondary', 'destructive', 'link'];
  function inputGroup(name, align, size, variant, multiline = false) {
    const props = (axis, v) => v ? ` ${axis}="${v}"` : '';
    const method = (axis, type, v) => v ? `.${axis}(input_group::${type}::${pascal(v)})` : '';
    const control = multiline ? 'textarea' : 'input';
    const button = size?.startsWith('icon') ? '+' : 'Add';
    add('input-group', name,
      `input_group::input_group().child((input_group::input_group_${control}().attr("aria-label", "Address").placeholder("Enter address"), input_group::input_group_addon()${method('align','InputGroupAddonAlign',align)}.child((input_group::input_group_text().child("To"), input_group::input_group_button()${method('size','InputGroupButtonSize',size)}${method('variant','InputGroupButtonVariant',variant)}.child(html::span().child("${button}"))))))`,
      `<UI.InputGroup><UI.InputGroup${pascal(control)} aria-label="Address" placeholder="Enter address"/><UI.InputGroupAddon${props('align',align)}><UI.InputGroupText>To</UI.InputGroupText><UI.InputGroupButton${props('size',size)}${props('variant',variant)}><span>${button}</span></UI.InputGroupButton></UI.InputGroupAddon></UI.InputGroup>`);
  }
  inputGroup('defaults');
  // Exercise every size/variant pair and every align/size pair without rendering
  // an identical button 4 times solely to move its parent addon.
  variants.forEach((variant,v) => sizes.forEach((size,s) => {
    const align = aligns[(v+s) % aligns.length];
    inputGroup(`${align}-${size}-${variant}`, align, size, variant, align.startsWith('block'));
  }));

  for (const [name, rust, jsx] of [
    ['text', '.placeholder("Your name")', 'placeholder="Your name"'],
    ['email-invalid', '.r#type("email").value("invalid").attr("aria-invalid", "true")', 'type="email" defaultValue="invalid" aria-invalid="true"'],
    ['disabled', '.disabled(true).value("Locked")', 'disabled defaultValue="Locked"'],
    ['readonly', '.readonly(true).value("Saved")', 'readOnly defaultValue="Saved"'],
    ['file', '.r#type("file").accept("image/*")', 'type="file" accept="image/*"'],
  ]) add('input', name, `input::input().attr("aria-label", "Field")${rust}`, `<UI.Input aria-label="Field" ${jsx}/>`);

  for (const size of ['default','sm']) for (const disabled of [false,true]) {
    add('native-select', `${size}-${disabled ? 'disabled' : 'enabled'}`,
      `html::form().child(native_select::native_select().size(native_select::NativeSelectSize::${pascal(size)}).name("fruit").label("Fruit").required(true).disabled(${disabled}).child((native_select::native_select_option().value("").child("Choose"), native_select::native_select_opt_group().label("Orchard").child((native_select::native_select_option().value("pear").child("Pear"), native_select::native_select_option().value("apple").disabled(true).child("Apple"))))))`,
      `<form><UI.NativeSelect size="${size}" name="fruit" aria-label="Fruit" required disabled={${disabled}}><UI.NativeSelectOption value="">Choose</UI.NativeSelectOption><UI.NativeSelectOptGroup label="Orchard"><UI.NativeSelectOption value="pear">Pear</UI.NativeSelectOption><UI.NativeSelectOption value="apple" disabled>Apple</UI.NativeSelectOption></UI.NativeSelectOptGroup></UI.NativeSelect></form>`);
  }

  for (const multiple of [false,true]) for (const expanded of [false,true]) {
    const items = [['Shipping','Two days.'], ['Returns','Thirty days.'], ['Sold out','Unavailable.']];
    const keys = expanded ? (multiple ? [0,1] : [0]) : [];
    const rustItems = items.map(([title,body],i) => `accordion::accordion_item("item-${i}").disabled(${i===2}).child((accordion::accordion_trigger().child("${title}"), accordion::accordion_content().class("pt-1".to_owned()).child(html::p().child("${body}"))))`);
    const jsxItems = items.map(([title,body],i) => `<UI.AccordionItem id="item-${i}" isDisabled={${i===2}}><UI.AccordionTrigger>${title}</UI.AccordionTrigger><UI.AccordionContent className="pt-1"><p>${body}</p></UI.AccordionContent></UI.AccordionItem>`);
    add('accordion', `${multiple ? 'multiple' : 'single'}-${expanded ? 'open' : 'closed'}`,
      `accordion::accordion().mode(accordion::AccordionMode::${multiple ? 'Multiple' : 'Single'}).default_open(vec![${keys.map(i=>`"item-${i}".to_owned()`).join(',')}]).child((${rustItems.join(',')}))`,
      `<UI.Accordion allowsMultipleExpanded={${multiple}} defaultExpandedKeys={${JSON.stringify(keys.map(i=>`item-${i}`))}}>${jsxItems.join('')}</UI.Accordion>`);
  }

  for (const open of [false,true]) for (const disabled of [false,true]) {
    const name = `${open ? 'open' : 'closed'}-${disabled ? 'disabled' : 'enabled'}`;
    add('collapsible', name,
      `collapsible::disclosure("sources-${name}").default_expanded(${open}).disabled(${disabled}).parts("Sources", html::p().child("Manual and notes."))`,
      `<UI.Collapsible defaultExpanded={${open}} isDisabled={${disabled}}><UI.CollapsibleTrigger>Sources</UI.CollapsibleTrigger><UI.CollapsibleContent><p>Manual and notes.</p></UI.CollapsibleContent></UI.Collapsible>`);
  }

  add('separator','horizontal', 'html::div().child(("First",separator::separator().render(),"Second"))', '<div>First<UI.Separator/>Second</div>');
  add('separator','vertical', 'html::div().class("flex gap-2").child(("First",separator::separator().orientation("vertical").label("Divider").render(),"Second"))', '<div className="flex gap-2">First<UI.Separator orientation="vertical" aria-label="Divider"/>Second</div>');
  for (const [name,w,h] of [['square',1,1],['landscape',16,9],['portrait',3,4]]) {
    add('aspect-ratio', name, `aspect_ratio::aspect_ratio(${w}.0/${h}.0).class("w-32 bg-muted".to_owned()).child(html::span().child("Poster"))`,
      `<UI.AspectRatio ratio={${w}/${h}} className="w-32 bg-muted"><span>Poster</span></UI.AspectRatio>`);
  }

  for (const [name,min,value,max,indeterminate] of [
    ['empty',0,0,100,false], ['complete',0,100,100,false], ['offset',10,35,60,false],
    ['above-max',0,120,100,false], ['below-min',20,0,100,false], ['zero-range',5,5,5,false], ['indeterminate',0,40,100,true],
  ]) {
    const customLabel = name === 'offset';
    add('progress', name,
      `progress::progress().min_value(${min}.0).value(${value}.0).max_value(${max}.0).indeterminate(${indeterminate}).label("Uploading").show_value(true)${customLabel ? '.value_label("Half done")' : ''}.render()`,
      `<UI.Progress minValue={${min}} value={${value}} maxValue={${max}} isIndeterminate={${indeterminate}}${customLabel ? ' valueLabel="Half done"' : ''}><UI.ProgressLabel>Uploading</UI.ProgressLabel><UI.ProgressValue/></UI.Progress>`);
  }

  add('spinner','loading','spinner::spinner()', '<UI.Spinner/>');

  for (const status of [null, 'running', 'error', 'pending']) {
    add('trace', status ?? 'default',
      `trace::trace().child(trace::trace_line()${status ? `.attr("data-status", "${status}")` : ''}.child((trace::trace_icon().child("•"), trace::trace_title().child("Compile"), trace::trace_description().child("12 ms"))))`,
      `<UI.Trace><UI.TraceLine${status ? ` status="${status}"` : ''}><UI.TraceIcon>•</UI.TraceIcon><UI.TraceTitle>Compile</UI.TraceTitle><UI.TraceDescription>12 ms</UI.TraceDescription></UI.TraceLine></UI.Trace>`);
  }
  for (const open of [false,true]) {
    add('trace', `details-${open ? 'open' : 'closed'}`,
      `trace::trace().child(trace::trace_collapsible().open(${open}).child((trace::trace_collapsible_trigger().child(trace::trace_line().attr("data-status", "error").child(trace::trace_title().child("Compile"))),trace::trace_collapsible_content().child("Missing file."))))`,
      `<UI.Trace><UI.TraceCollapsible defaultExpanded={${open}}><UI.TraceCollapsibleTrigger><UI.TraceLine status="error"><UI.TraceTitle>Compile</UI.TraceTitle></UI.TraceLine></UI.TraceCollapsibleTrigger><UI.TraceCollapsibleContent>Missing file.</UI.TraceCollapsibleContent></UI.TraceCollapsible></UI.Trace>`);
  }
};
