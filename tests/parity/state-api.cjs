// Phase 2 contracts. Every case uses the public installed API; api-* cases are
// routed to state-api-actions rather than the legacy family action handlers.
module.exports = ({add}) => {
  const react = body => `{React.createElement(function StateExample() { ${body} })}`;
  const program = `html::button().r#type("button").on(leptos::ev::click, move |_| value.set(true)).child("Set open")`;
  for (const family of ['collapsible', 'trace']) {
    const rust = family === 'trace'
      ? `trace::trace_collapsible().expanded(value).on_expanded_change(move |next| {payload.set(next.to_string()); requests.update(|n| *n += 1)}).child((trace::trace_collapsible_trigger().child("Details"),trace::trace_collapsible_content().child("Panel")))`
      : `collapsible::disclosure("api-controlled").expanded(value).on_expanded_change(move |next| {payload.set(next.to_string()); requests.update(|n| *n += 1)}).parts("Details",html::p().child("Panel"))`;
    const tag = family === 'trace' ? 'TraceCollapsible' : 'Collapsible';
    add(family, 'api-controlled',
      `{let value = RwSignal::new(false); let requests = RwSignal::new(0); let payload = RwSignal::new("null".to_owned()); (${program}, ${rust}, html::output().child(move || requests.get().to_string()),html::span().attr("data-callback-payload", "").child(move || payload.get()))}`,
      react(`const [open,setOpen] = React.useState(false); const [requests,setRequests] = React.useState(0); const [payload,setPayload] = React.useState(null); return <><button type="button" onClick={()=>setOpen(true)}>Set open</button><UI.${tag} isExpanded={open} onExpandedChange={next=>{setPayload(next);setRequests(n=>n+1)}}><UI.${tag}Trigger>Details</UI.${tag}Trigger><UI.${tag}Content>${family === 'collapsible' ? '<p>Panel</p>' : 'Panel'}</UI.${tag}Content></UI.${tag}><output>{requests}</output><span data-callback-payload="">{JSON.stringify(payload)}</span></>;`));
  }
  for (const keep of [true, false]) {
    // RAC DisclosurePanel retains its children. Conditional application content
    // is the RAC recipe for unmounting; Leptos exposes that policy on the root.
    add('collapsible', `api-composed-${keep ? 'keep' : 'unmount'}`,
      `collapsible::disclosure("api-${keep}").default_expanded(true).keep_mounted(${keep}).children(|| (html::div().child(collapsible::disclosure_trigger().child("Details")),html::div().child(collapsible::disclosure_content().children(|| html::input().attr("aria-label","Draft")))))`,
      react(`const [open,setOpen] = React.useState(true); return <UI.Collapsible isExpanded={open} onExpandedChange={setOpen}><div><UI.CollapsibleTrigger>Details</UI.CollapsibleTrigger></div><div><UI.CollapsibleContent>${keep ? '<input aria-label="Draft"/>' : '{open && <input aria-label="Draft"/>}'}</UI.CollapsibleContent></div></UI.Collapsible>;`));
  }
  add('collapsible', 'api-factory-unmount',
    `collapsible::disclosure("api-factory").default_expanded(true).keep_mounted(false).parts_with("Details",|| html::input().attr("aria-label","Draft"))`,
    react(`const [open,setOpen] = React.useState(true); return <UI.Collapsible isExpanded={open} onExpandedChange={setOpen}><UI.CollapsibleTrigger>Details</UI.CollapsibleTrigger><UI.CollapsibleContent>{open && <input aria-label="Draft"/>}</UI.CollapsibleContent></UI.Collapsible>;`));
  const accordionItems = ['one', 'two', 'three'].map(key => `accordion::accordion_item("${key}").child((accordion::accordion_trigger().child("${key}"),accordion::accordion_content().child("Panel ${key}")))`).join(',');
  const accordionJsx = ['one', 'two', 'three'].map(key => `<UI.AccordionItem id="${key}"><UI.AccordionTrigger>${key}</UI.AccordionTrigger><UI.AccordionContent>Panel ${key}</UI.AccordionContent></UI.AccordionItem>`).join('');
  // RAC doesn't implement the optional APG inter-disclosure arrows. Its DOM
  // event API supplies that recipe; the installed builder supplies it directly.
  const accordionNavigation = `onKeyDownCapture={e=>{const group=e.target.closest('[data-slot=accordion]');if(!group)return;const buttons=[...group.querySelectorAll('[data-slot=accordion-trigger]:not(:disabled)')].filter(b=>b.closest('[data-slot=accordion]')===group);const i=buttons.indexOf(e.target);if(i<0)return;const next={ArrowDown:(i+1)%buttons.length,ArrowUp:(i+buttons.length-1)%buttons.length,Home:0,End:buttons.length-1}[e.key];if(next!==undefined){e.preventDefault();e.stopPropagation();buttons[next].focus()}}}`;
  add('accordion', 'api-controlled',
    `{let value = RwSignal::new(vec!["one".to_owned()]); let requests = RwSignal::new(0); let payload = RwSignal::new("null".to_owned()); (html::button().r#type("button").on(leptos::ev::click, move |_| value.set(vec!["two".to_owned()])).child("Set two"),accordion::accordion().open(value).on_change(move |next| {payload.set(format!("{:?}",next)); requests.update(|n| *n += 1)}).child((${accordionItems})),html::output().child(move || requests.get().to_string()),html::span().attr("data-callback-payload", "").child(move || payload.get()))}`,
    react(`const [keys,setKeys] = React.useState(['one']); const [requests,setRequests] = React.useState(0); const [payload,setPayload] = React.useState(null); return <><button type="button" onClick={()=>setKeys(['two'])}>Set two</button><div ${accordionNavigation}><UI.Accordion expandedKeys={keys} onExpandedChange={next=>{setPayload([...next]);setRequests(n=>n+1)}}>${accordionJsx}</UI.Accordion></div><output>{requests}</output><span data-callback-payload="">{JSON.stringify(payload)}</span></>;`));
  add('accordion', 'api-required-single',
    `accordion::accordion().default_open(vec!["one".to_owned()]).collapsible(false).child((${accordionItems}))`,
    react(`const [keys,setKeys] = React.useState(new Set(['one'])); return <div ${accordionNavigation}><UI.Accordion expandedKeys={keys} onExpandedChange={next=>{if(next.size)setKeys(next)}}>${accordionJsx}</UI.Accordion></div>;`));
  add('accordion', 'api-disabled', `accordion::accordion().disabled(true).child((${accordionItems}))`, `<UI.Accordion isDisabled>${accordionJsx}</UI.Accordion>`);

  for (const keep of [false, true]) {
    // RAC force-mounting makes inactive panels inert, not visually hidden.
    // Its public style render prop supplies the retained-but-hidden recipe.
    add('tabs', `api-manual-${keep ? 'keep' : 'unmount'}`,
      `tabs::tabs("api-manual-${keep}","Settings").default_value("one").manual_activation(true).keep_mounted(${keep}).children(|| (tabs::tabs_list().child((tabs::tabs_trigger("one").child(html::strong().child("One")),tabs::tabs_trigger("two").child(html::strong().child("Two")))),html::div().child((tabs::tabs_content("one").children(|| html::input().attr("aria-label","Draft")),tabs::tabs_content("two").child("Second panel")))))`,
      `<UI.Tabs defaultSelectedKey="one" keyboardActivation="manual"><UI.TabsList aria-label="Settings"><UI.TabsTrigger id="one"><strong>One</strong></UI.TabsTrigger><UI.TabsTrigger id="two"><strong>Two</strong></UI.TabsTrigger></UI.TabsList><div><UI.TabsContent id="one" shouldForceMount={${keep}} style={({isInert})=>({display:isInert?'none':undefined})}><input aria-label="Draft"/></UI.TabsContent><UI.TabsContent id="two" shouldForceMount={${keep}} style={({isInert})=>({display:isInert?'none':undefined})}>Second panel</UI.TabsContent></div></UI.Tabs>`);
  }
  add('tabs', 'api-controlled',
    `{let value = RwSignal::new(Some("one".to_owned())); let requests = RwSignal::new(0); let payload = RwSignal::new("null".to_owned()); (html::button().r#type("button").on(leptos::ev::click, move |_| value.set(Some("two".to_owned()))).child("Set two"),tabs::tabs("api-controlled-tabs","Settings").value(value).on_change(move |next| {payload.set(next.map(|key| format!("{:?}",key)).unwrap_or_else(|| "null".to_owned())); requests.update(|n| *n += 1)}).items([tabs::tab("one","One").child("First panel"),tabs::tab("two","Two").child("Second panel")]),html::output().child(move || requests.get().to_string()),html::span().attr("data-callback-payload", "").child(move || payload.get()))}`,
    react(`const [key,setKey] = React.useState('one'); const [requests,setRequests] = React.useState(0); const [payload,setPayload] = React.useState(null); return <><button type="button" onClick={()=>setKey('two')}>Set two</button><UI.Tabs selectedKey={key} onSelectionChange={next=>{setPayload(next);setRequests(n=>n+1)}}><UI.TabsList aria-label="Settings"><UI.TabsTrigger id="one">One</UI.TabsTrigger><UI.TabsTrigger id="two">Two</UI.TabsTrigger></UI.TabsList><UI.TabsContent id="one">First panel</UI.TabsContent><UI.TabsContent id="two">Second panel</UI.TabsContent></UI.Tabs><output>{requests}</output><span data-callback-payload="">{JSON.stringify(payload)}</span></>;`));

  const radios = `radio_group::radio_group_item("ground").child("Ground"),radio_group::radio_group_item("air").child("Air")`;
  const radioJsx = `<UI.RadioGroupItem value="ground">Ground</UI.RadioGroupItem><UI.RadioGroupItem value="air">Air</UI.RadioGroupItem>`;
  add('radio-group', 'api-dynamic-disabled',
    `{let disabled = RwSignal::new(false); (html::button().r#type("button").on(leptos::ev::click, move |_| disabled.set(!disabled.get_untracked())).child("Disable"),html::form().child(radio_group::radio_group().label("Delivery").name("delivery").default_value("ground").horizontal(true).required(true).disabled(disabled).child((${radios}))))}`,
    react(`const [disabled,setDisabled] = React.useState(false); return <><button type="button" onClick={()=>setDisabled(v=>!v)}>Disable</button><form><UI.RadioGroup aria-label="Delivery" name="delivery" defaultValue="ground" orientation="horizontal" isRequired validationBehavior="native" isDisabled={disabled}><span>Delivery</span>${radioJsx}</UI.RadioGroup></form></>;`));
  add('radio-group', 'api-read-only', `radio_group::radio_group().label("Delivery").name("read-only-delivery").default_value("ground").read_only(true).child((${radios}))`, `<UI.RadioGroup aria-label="Delivery" name="read-only-delivery" defaultValue="ground" isReadOnly><span>Delivery</span>${radioJsx}</UI.RadioGroup>`);
  add('radio-group', 'api-required', `html::form().child(radio_group::radio_group().label("Delivery").name("required-delivery").horizontal(true).required(true).child((${radios})))`, `<form><UI.RadioGroup aria-label="Delivery" name="required-delivery" orientation="horizontal" isRequired validationBehavior="native"><span>Delivery</span>${radioJsx}</UI.RadioGroup></form>`);
  // React Aria always loops native radios. Its public capture handler provides
  // the non-wrapping recipe; Leptos exposes the policy directly.
  add('radio-group', 'api-no-loop', `radio_group::radio_group().label("Delivery").name("no-loop-delivery").default_value("ground").horizontal(true).focus_loop(false).child((${radios}))`, `<div onKeyDownCapture={e=>{if((e.key==='ArrowRight'&&e.target.value==='air')||(e.key==='ArrowLeft'&&e.target.value==='ground')){e.preventDefault();e.stopPropagation()}}}><UI.RadioGroup aria-label="Delivery" name="no-loop-delivery" defaultValue="ground" orientation="horizontal"><span>Delivery</span>${radioJsx}</UI.RadioGroup></div>`);

  add('slider', 'api-commit',
    `{let commits = RwSignal::new(0); let payload = RwSignal::new("null".to_owned()); html::form().child((slider::slider().label("Range").default_values(vec![20.,80.]).names(["low","high"]).on_value_commit(move |next| {payload.set(format!("[{}]",next.iter().map(ToString::to_string).collect::<Vec<_>>().join(","))); commits.update(|n| *n += 1)}).render(),html::output().child(move || commits.get().to_string()),html::span().attr("data-callback-payload", "").child(move || payload.get())))}`,
    react(`const [values,setValues] = React.useState([20,80]); const [commits,setCommits] = React.useState(0); const [payload,setPayload] = React.useState(null); return <form><UI.Slider aria-label="Range" value={values} onChange={setValues} onChangeEnd={next=>{setPayload([...next]);setCommits(n=>n+1)}}/><input type="hidden" name="low" value={values[0]}/><input type="hidden" name="high" value={values[1]}/><output>{commits}</output><span data-callback-payload="">{JSON.stringify(payload)}</span></form>;`));
  // RAC's bundled Slider doesn't expose thumb names or spacing. Use its
  // controlled-state/native-form recipe, comparing the same visible range and
  // submitted accepted values rather than claiming identical prop names.
  // RAC keeps the raw drag proposal in valuesRef even when controlled state
  // clamps it. Project onChangeEnd through the same policy as onChange.
  add('slider', 'api-separation-form',
    `{let commits = RwSignal::new(0); let payload = RwSignal::new("null".to_owned()); html::form().child((slider::slider().label("Range").default_values(vec![20.,80.]).names(["low","high"]).min_steps_between_thumbs(10).on_value_commit(move |next| {payload.set(format!("[{}]",next.iter().map(ToString::to_string).collect::<Vec<_>>().join(","))); commits.update(|n| *n += 1)}).render(),html::output().child(move || commits.get().to_string()),html::span().attr("data-callback-payload", "").child(move || payload.get())))}`,
    react(`const [values,setValues] = React.useState([20,80]); const [commits,setCommits] = React.useState(0); const [payload,setPayload] = React.useState(null); const separate=(next,old)=>next[0]!==old[0]?[Math.min(next[0],old[1]-10),old[1]]:[old[0],Math.max(next[1],old[0]+10)]; return <form><UI.Slider aria-label="Range" value={values} onChange={next=>setValues(old=>separate(next,old))} onChangeEnd={next=>{setPayload(separate(next,values));setCommits(n=>n+1)}}/><input type="hidden" name="low" value={values[0]}/><input type="hidden" name="high" value={values[1]}/><output>{commits}</output><span data-callback-payload="">{JSON.stringify(payload)}</span></form>;`));
  add('slider', 'api-disabled-form',
    `html::form().child(slider::slider().label("Range").default_values(vec![20.,80.]).name("range").disabled(true).render())`,
    `<form><UI.Slider aria-label="Range" defaultValue={[20,80]} isDisabled/><input type="hidden" name="range" value="20" disabled/><input type="hidden" name="range" value="80" disabled/></form>`);
  // RTL is RAC's horizontal inverted-direction recipe. The fixture statically
  // imports I18nProvider so the initial comparison cannot capture Suspense's
  // empty fallback (a DOM dir attribute alone would not drive its primitive).
  add('slider', 'api-inverted',
    `slider::slider().label("Amount").default_value(20.).inverted(true).render()`,
    `<I18nProvider locale="ar"><div dir="rtl"><UI.Slider aria-label="Amount" defaultValue={20}/></div></I18nProvider>`);
  // WebKit shapes adjacent React text runs differently from Rust's single status string.
  add('toggle', 'api-press-type',
    `{let presses = RwSignal::new(0); let pointer = RwSignal::new(String::new()); html::form().child((toggle::toggle().button_type(toggle::ToggleButtonType::Button).on_press(move |event| {pointer.set(format!("{:?}",event.pointer_type).to_lowercase()); presses.update(|n| *n += 1)}).child("Bold"),html::output().child(move || format!("{}:{}",presses.get(),pointer.get()))))}`,
    react(`const [presses,setPresses] = React.useState(0); const [pointer,setPointer] = React.useState(''); return <form><UI.Toggle type="button" onPress={event=>{setPointer(event.pointerType);setPresses(n=>n+1)}}>Bold</UI.Toggle><output>{presses+':'+pointer}</output></form>;`));
  add('toggle', 'api-submit',
    `{let submits = RwSignal::new(0); html::form().on(leptos::ev::submit, move |e| {e.prevent_default();submits.update(|n| *n += 1)}).child((toggle::toggle().button_type(toggle::ToggleButtonType::Submit).child("Submit"),html::output().child(move || submits.get().to_string())))}`,
    react(`const [submits,setSubmits] = React.useState(0); return <form onSubmit={e=>{e.preventDefault();setSubmits(n=>n+1)}}><UI.Toggle type="submit">Submit</UI.Toggle><output>{submits}</output></form>;`));
  for (const roving of [true, false]) {
    add('toggle-group', `api-${roving ? 'loop' : 'no-roving'}`,
      `toggle_group::toggle_group().label("Alignment").focus_loop(true).roving_focus(${roving}).child((toggle_group::toggle_group_item("left").child("Left"),toggle_group::toggle_group_item("right").child("Right")))`,
      `<div ${roving ? 'onKeyDownCapture={e=>{if(e.key===\'ArrowRight\'&&e.target.textContent===\'Right\'){e.preventDefault();e.stopPropagation();e.currentTarget.querySelector(\'[data-slot=toggle-group-item]\').focus()}}}' : 'onKeyDownCapture={e=>{if(e.key.startsWith(\'Arrow\')){e.preventDefault();e.stopPropagation()}if(e.key===\'Tab\'){const buttons=[...e.currentTarget.querySelectorAll(\'[data-slot=toggle-group-item]\')];const next=buttons[buttons.indexOf(e.target)+(e.shiftKey?-1:1)];if(next){e.preventDefault();e.stopPropagation();next.focus()}}}}'}><UI.ToggleGroup aria-label="Alignment" selectionMode="single"><UI.ToggleGroupItem id="left" ${roving ? '' : 'tabIndex={0}'}>Left</UI.ToggleGroupItem><UI.ToggleGroupItem id="right" ${roving ? '' : 'tabIndex={0}'}>Right</UI.ToggleGroupItem></UI.ToggleGroup></div>`);
  }
  add('direction', 'api-nearest-scope',
    `direction::direction_provider("rtl".to_owned()).locale("ar".to_owned()).children(|| {let outer = direction::use_direction(); (html::div().attr("dir",move || outer.direction.get()).child(move || format!("{}:{}",outer.direction.get(),outer.locale.get())),direction::direction_provider("ltr".to_owned()).locale("en-US".to_owned()).children(|| {let inner = direction::use_direction();html::div().attr("dir",move || inner.direction.get()).child(move || format!("{}:{}",inner.direction.get(),inner.locale.get()))}))})`,
    react(`function ReadScope(){const {direction,locale} = UI.useLocale();return <div dir={direction}>{direction}:{locale}</div>} return <UI.DirectionProvider locale="ar"><div dir="rtl" lang="ar"><ReadScope/><UI.DirectionProvider locale="en-US"><div dir="ltr" lang="en-US"><ReadScope/></div></UI.DirectionProvider></div></UI.DirectionProvider>;`));
  add('label', 'api-context',
    `label::label_scope("scoped-field").children(|| (label::contextual_label().child("Scoped"),html::input().id("scoped-field"),label::label().r#for("explicit-field").child("Explicit"),html::input().id("explicit-field")))`,
    `<><UI.Label htmlFor="scoped-field">Scoped</UI.Label><input id="scoped-field"/><UI.Label htmlFor="explicit-field">Explicit</UI.Label><input id="explicit-field"/></>`);
  add('label', 'api-nested', `label::label_scope("unrelated-field").children(|| label::label().child(("Nested",html::input())))`, `<UI.Label>Nested<input/></UI.Label>`);
};
