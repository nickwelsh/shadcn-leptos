// Public-API recipes: every api-* name is routed to presentation-api-actions.
module.exports = ({add}) => {
  for (const custom of [false, true]) {
    const name = custom ? 'api-anchor' : 'api-default-root';
    add('badge', name,
      custom ? 'badge::badge().on(html::a().attr("href", "#badge-target")).child("Release")' : 'badge::badge().child("Release")',
      custom ? '<UI.Badge render={props => <a {...props} href="#badge-target"/>}>Release</UI.Badge>' : '<UI.Badge>Release</UI.Badge>');
    add('marker', name,
      custom ? 'marker::marker().on(html::a().attr("href", "#marker-target")).child("Today")' : 'marker::marker().child("Today")',
      custom ? '<UI.Marker render={props => <a {...props} href="#marker-target"/>}>Today</UI.Marker>' : '<UI.Marker>Today</UI.Marker>');
    add('bubble', name,
      `bubble::bubble().child(${custom ? 'bubble::bubble_content_on(html::a().attr("href", "#bubble-target"))' : 'bubble::bubble_content()'}.child("Read message"))`,
      `<UI.Bubble><UI.BubbleContent ${custom ? 'render={props => <a {...props} href="#bubble-target"/>}' : ''}>Read message</UI.BubbleContent></UI.Bubble>`);
    add('button-group', custom ? 'api-label' : name,
      `button_group::button_group().child((${custom ? 'button_group::button_group_text_on(html::label().attr("for", "presentation-email-custom"))' : 'button_group::button_group_text()'}.child("Email"), html::input().id("presentation-email-${custom ? 'custom' : 'default'}").attr("aria-label", "Email")))`,
      `<UI.ButtonGroup><UI.ButtonGroupText ${custom ? 'render={props => <label {...props} htmlFor="presentation-email-custom"/>}' : ''}>Email</UI.ButtonGroupText><input id="presentation-email-${custom ? 'custom' : 'default'}" aria-label="Email"/></UI.ButtonGroup>`);
    add('attachment', name,
      `attachment::attachment().child((attachment::attachment_title().child("report.pdf"), ${custom ? 'attachment::attachment_trigger_on(html::a().attr("href", "#attachment-target"))' : 'attachment::attachment_trigger()'}.attr("aria-label", "Open report")))`,
      `<UI.Attachment><UI.AttachmentTitle>report.pdf</UI.AttachmentTitle><UI.AttachmentTrigger aria-label="Open report" ${custom ? 'render={props => <a {...props} href="#attachment-target"/>}' : ''}/></UI.Attachment>`);
  }
  // These pinned upstream recipes expose render only on BubbleContent. Reuse
  // their exported, hook-free recipe props on native roots for this reference
  // composition rather than passing an unsupported render prop or adding divs.
  add('bubble', 'api-replaced-parts',
    'bubble::bubble_group_on(html::section().attr("aria-label", "Conversation")).child(bubble::bubble().variant(bubble::BubbleVariant::Secondary).align(bubble::BubbleAlign::End).on(html::article().attr("aria-label", "Message")).child((bubble::bubble_content().child("On my way"), bubble::bubble_reactions().side(bubble::BubbleReactionsSide::Top).align(bubble::BubbleReactionsAlign::Start).on(html::span().attr("role", "group").attr("aria-label", "Reactions")).child(html::button().attr("type", "button").attr("aria-label", "Like message").child("+1")))))',
    '{React.createElement(function ReplacedBubbleParts(){const replace=(tag,recipe,props)=>React.createElement(tag,recipe(props).props);return replace("section",UI.BubbleGroup,{"aria-label":"Conversation",children:replace("article",UI.Bubble,{"aria-label":"Message",variant:"secondary",align:"end",children:<><UI.BubbleContent>On my way</UI.BubbleContent>{replace("span",UI.BubbleReactions,{role:"group","aria-label":"Reactions",side:"top",align:"start",children:<button type="button" aria-label="Like message">+1</button>})}</>})})})}');
  for (const custom of [false,true]) {
    add('attachment', custom ? 'api-action-outline' : 'api-action-default',
      `${custom ? 'attachment::attachment_action_with(attachment::AttachmentActionVariant::Outline, attachment::AttachmentActionSize::Sm)' : 'attachment::attachment_action()'}.child("+")`,
      `<UI.AttachmentAction ${custom ? 'variant="outline" size="sm"' : ''}>+</UI.AttachmentAction>`);
  }
  for (const vertical of [false,true]) for (const decorative of [false,true]) {
    add('separator', `api-${vertical ? 'vertical' : 'horizontal'}-${decorative ? 'decorative' : 'semantic'}`,
      `separator::separator().orientation("${vertical ? 'vertical' : 'horizontal'}").decorative(${decorative}).label("Sections").class("h-8".to_owned()).render()`,
      `<UI.Separator orientation="${vertical ? 'vertical' : 'horizontal'}" ${decorative ? `render={props => <${vertical ? 'div' : 'hr'} {...props} role="none" aria-label={undefined} aria-orientation={undefined} className={props.className + ${JSON.stringify(vertical ? ' w-px self-stretch' : '')}}/>}` : 'aria-label="Sections"'} className="h-8"/>`);
  }
  for (const count of [0,1,3]) {
    const labels = ['Home','Library','Page'].slice(0,count);
    add('breadcrumb', `api-collection-${count}`,
      `breadcrumb::breadcrumb_collection(vec![${labels.map(s => `breadcrumb::BreadcrumbEntry::new("${s}", Some("#${s.toLowerCase()}".to_owned()))`).join(',')}])`,
      `<UI.Breadcrumb><UI.BreadcrumbList>${labels.map(s=>`<UI.BreadcrumbItem><UI.BreadcrumbLink href="#${s.toLowerCase()}">${s}</UI.BreadcrumbLink></UI.BreadcrumbItem>`).join('')}</UI.BreadcrumbList></UI.Breadcrumb>`);
  }
  for (const numbered of [false,true]) for (const wrap of [false,true]) {
    const text = 'let message = "A sufficiently long message that should wrap at the edge of this narrow code block";\n\nprintln!("done");\n';
    add('code-block', `api-${numbered ? 'numbered' : 'plain'}-${wrap ? 'wrap' : 'scroll'}`,
      `code_block::code_block().child(code_block::code_block_content_options().line_numbers(${numbered}).wrap(${wrap}).start_line(42).text(${JSON.stringify(text)}))`,
      `<UI.CodeBlock><UI.CodeBlockContent lineNumbers={${numbered}} wrap={${wrap}} startLine={42}>{${JSON.stringify(text)}}</UI.CodeBlockContent></UI.CodeBlock>`);
  }
  for (const custom of [false,true]) {
    add('progress', custom ? 'api-value-renderer' : 'api-value-default',
      custom ? 'progress::progress().value(35.0).label("Upload").child(|parts| (parts.label().child("Upload"), parts.value_with(|text| html::strong().child(format!("Done: {text}"))), progress::progress_track().child(parts.indicator())))' : 'progress::progress().value(35.0).label("Upload").show_value(true).render()',
      `<UI.Progress value={35}><UI.ProgressLabel>Upload</UI.ProgressLabel><UI.ProgressValue>${custom ? '{text => <strong>Done: {text}</strong>}' : ''}</UI.ProgressValue></UI.Progress>`);
  }
  add('progress','api-reactive-parts',
    '{ let value = RwSignal::new(20.0); let pending = RwSignal::new(false); (progress::progress().value(value).indeterminate(pending).label("Upload").child(|parts| (parts.label().child("Upload"), parts.value_with(|text| format!("Done: {text}")), progress::progress_track().child(parts.indicator()))), html::button().on(leptos::ev::click, move |_| value.set(80.0)).child("Advance"), html::button().on(leptos::ev::click, move |_| pending.update(|v| *v = !*v)).child("Pending")) }',
    '{React.createElement(function Example(){const [value,setValue]=React.useState(20);const [pending,setPending]=React.useState(false);return <><UI.Progress value={value} isIndeterminate={pending}><UI.ProgressLabel>Upload</UI.ProgressLabel><UI.ProgressValue>{text=>`Done: ${text}`}</UI.ProgressValue></UI.Progress><button onClick={()=>setValue(80)}>Advance</button><button onClick={()=>setPending(!pending)}>Pending</button></>})}');
  // The aria recipe has no delay prop; this reference composition waits before
  // exposing its fallback, equivalent to Radix AvatarFallback's delayMs option.
  for (const delayed of [false,true]) {
    add('avatar', delayed ? 'api-fallback-delayed' : 'api-fallback-immediate',
      `{ let mounted = RwSignal::new(false); (html::button().on(leptos::ev::click, move |_| mounted.set(true)).child("Show avatar"), move || mounted.get().then(|| avatar::avatar().child(${delayed ? 'avatar::avatar_fallback_delayed(std::time::Duration::from_millis(1500))' : 'avatar::avatar_fallback()'}.child("AB")))) }`,
      `{React.createElement(function Example(){const [mounted,setMounted]=React.useState(false);const [ready,setReady]=React.useState(${!delayed});React.useEffect(()=>{if(!mounted)return;const t=setTimeout(()=>setReady(true),1500);return ()=>clearTimeout(t)},[mounted]);return <><button onClick={()=>setMounted(true)}>Show avatar</button>{mounted&&<UI.Avatar><UI.AvatarFallback style={{visibility:ready?undefined:"hidden"}}>AB</UI.AvatarFallback></UI.Avatar>}</>})}`);
  }
  const rows = [['Empty','Overflowing'],['Modest','Satisfied'],['Full','Ecstatic']];
  add('typography','api-table',
    `typography::table_container().child(typography::table().child((html::thead().child(typography::table_row().child((typography::table_head().child("King's Treasury"), typography::table_head().child("People's happiness")))), html::tbody().child((${rows.map(row=>`typography::table_row().child((${row.map(s=>`typography::table_cell().child("${s}")`).join(',')}))`).join(',')})))))`,
    '<UI.TypographyTable/>');
};
