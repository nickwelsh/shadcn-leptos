module.exports = ({add, pascal}) => {
  function pair(family, name, rust, jsx) {
    add(family, name, `{ use crate::components::ui::${family.replaceAll('-', '_')}::*; ${rust} }`, jsx);
  }

  // One desktop series from chart-example; no axes or multi-series tooltip are
  // implicit in the Rust builder. Exercise actual Recharts layout and marks.
  for (const kind of ['bar', 'line', 'area', 'pie']) {
    const type = pascal(kind);
    const rows = [['January',186], ['February',305], ['March',237], ['April',73]];
    const data = rows.map(([month,desktop], i) => ({month, desktop, fill:`var(--chart-${i+1})`}));
    const series = {
      bar:'<R.Bar dataKey="desktop" fill="var(--color-desktop)" isAnimationActive={false}/>',
      line:'<R.Line dataKey="desktop" stroke="var(--color-desktop)" strokeWidth={2} dot={false} isAnimationActive={false}/>',
      area:'<R.Area dataKey="desktop" stroke="var(--color-desktop)" fill="var(--color-desktop)" fillOpacity={0.4} isAnimationActive={false}/>',
      pie:`<R.Pie data={${JSON.stringify(data)}} dataKey="desktop" nameKey="month" stroke="none" isAnimationActive={false}/>`,
    }[kind];
    pair('chart', kind,
      `chart("Desktop").kind(ChartKind::${type}).legend(false).data([${rows.map(([m,n])=>`ChartPoint::new("${m}",${n}.)`)}])`,
      `{React.createElement(React.lazy(() => import('recharts').then(R => ({ default: () => <UI.ChartContainer config={{desktop:{label:'Desktop', color:'var(--chart-1)'}}}><R.${type}Chart aria-label="Desktop" data={${JSON.stringify(rows.map(([month, desktop])=>({month,desktop})))}}>${kind === 'pie' ? '' : '<R.XAxis dataKey="month" hide/><R.YAxis domain={[0,"dataMax"]} hide/>'}${series}</R.${type}Chart></UI.ChartContainer> }))))}`);
  }

  // Constrain the viewport for the fixed sidebar as the registry preview does;
  // never let one example's fixed panel cover another example.
  for (const [name, appearance, side, mode, open, variant, size] of [
    ['default','sidebar','left','offcanvas',true,'default','default'],
    ['right-collapsed','sidebar','right','offcanvas',false,'outline','sm'],
    ['floating','floating','left','icon',true,'outline','default'],
    ['floating-icon','floating','right','icon',false,'default','lg'],
    ['inset','inset','left','icon',true,'outline','lg'],
    ['static','sidebar','left','none',true,'default','sm'],
    ['standalone','sidebar','right','offcanvas',false,'default','default'],
  ]) {
    const frame = 'relative h-32 overflow-hidden [transform:translateZ(0)] [&_[data-slot=sidebar-container]]:h-full [&_[data-slot=sidebar-wrapper]]:h-full [&_[data-slot=sidebar-wrapper]]:min-h-0';
    const menu = `sidebar_content().child(sidebar_group().child((sidebar_group_label().child("Dashboard"), sidebar_menu().child(sidebar_menu_item().child(sidebar_menu_button().active(true).variant(SidebarMenuButtonVariant::${pascal(variant)}).size(SidebarMenuButtonSize::${pascal(size)}).child(html::span().child("Overview")))))))`;
    const jsx = `<UI.SidebarContent><UI.SidebarGroup><UI.SidebarGroupLabel>Dashboard</UI.SidebarGroupLabel><UI.SidebarMenu><UI.SidebarMenuItem><UI.SidebarMenuButton isActive variant="${variant}" size="${size}"><span>Overview</span></UI.SidebarMenuButton></UI.SidebarMenuItem></UI.SidebarMenu></UI.SidebarGroup></UI.SidebarContent>`;
    const sidebar = `sidebar(state).variant(SidebarAppearance::${pascal(appearance)}).side(SidebarSide::${pascal(side)}).collapsible(SidebarCollapsible::${pascal(mode)}).child(${menu})`;
    const panel = `<UI.Sidebar variant="${appearance}" side="${side}" collapsible="${mode}">${jsx}</UI.Sidebar>`;
    const inset = 'sidebar_inset().child(sidebar_trigger(state))', insetJSX = '<UI.SidebarInset><UI.SidebarTrigger/></UI.SidebarInset>';
    const wrapper = name === 'standalone' ? 'html::div().class("flex h-full w-full")' : 'sidebar_provider()';
    pair('sidebar', name,
      `let state = SidebarState::new("nav-${name}",${open}); html::div().class("${frame}").child(${wrapper}.child((${side === 'right' ? [inset,sidebar] : [sidebar,inset]})))`,
      `<div className="${frame}"><UI.SidebarProvider defaultOpen={${open}}>${(side === 'right' ? [insetJSX,panel] : [panel,insetJSX]).join('')}</UI.SidebarProvider></div>`);
  }

  for (const [name, type, title, required, description] of [
    ['single','Single','Choose a plan',true,''], ['multiple','Multiple','Choose signals',false,'Select all that apply.'],
    ['text','Text','Team name',true,'Enter a name.'],
  ]) {
    const options = ['Plus','Pro'];
    // Firefox can leave the input unowned after the primitive removes form="".
    // Associate it explicitly so native FormData includes each named answer.
    const form = `survey-${name}`;
    const field = type === 'Text' ? `<UI.QuestionnaireInput form="${form}" aria-label="${title}"/>` : `<UI.QuestionnaireChoices>${options.map(o=>`<UI.QuestionnaireChoice value="${o}">${o}</UI.QuestionnaireChoice>`).join('')}</UI.QuestionnaireChoices>`;
    pair('questionnaire',name,
      `let saved = RwSignal::new(String::new()); let mut q = Question::new("${title}", AnswerType::${type}${type === 'Text' ? '' : '(vec!["Plus".into(),"Pro".into()])'}); q.required=${required}; q.description="${description}".into(); (questionnaire([q,Question::new("Notes", AnswerType::Text)]).on_submit(move |a| saved.set(a.concat().join(","))), html::output().child(move || saved.get()))`,
      `{React.createElement(function Survey() { const [saved,setSaved] = React.useState(''); return <><UI.Questionnaire id="${form}" defaultItem="first" items={[{name:'first',required:${required}${type === 'Text' ? '' : ",choices:[{value:'Plus'},{value:'Pro'}]"}},{name:'notes',required:true}]} onSubmit={e=>{e.preventDefault(); setSaved([...new FormData(e.currentTarget).values()].join(','));}}><UI.QuestionnaireProgress/><UI.QuestionnaireItem name="first" required={${required}} multiple={${type === 'Multiple'}}><UI.QuestionnaireTitle>${title}</UI.QuestionnaireTitle>${description ? `<UI.QuestionnaireDescription>${description}</UI.QuestionnaireDescription>` : ''}${field}<UI.QuestionnaireError/></UI.QuestionnaireItem><UI.QuestionnaireItem name="notes" required><UI.QuestionnaireTitle>Notes</UI.QuestionnaireTitle><UI.QuestionnaireInput form="${form}" aria-label="Notes"/><UI.QuestionnaireError/></UI.QuestionnaireItem><UI.QuestionnaireActions><UI.QuestionnairePrevious/><UI.QuestionnaireSkip/><UI.QuestionnaireNext/><UI.QuestionnaireSubmit/></UI.QuestionnaireActions></UI.Questionnaire><output>{saved}</output></>})}`);
  }

  for (const [name,n,position,direction] of [['short',1,'end','end'],['overflow',14,'end','end'],['to-end',14,'start','end'],['to-start',14,'end','start']]) {
    pair('message-scroller',name,
      `html::div().class("h-32").child(message_scroller("Messages").default_scroll_position(ScrollEdge::${pascal(position)}).button_direction(ScrollEdge::${pascal(direction)}).child((1..=${n}).map(|n| message_scroller_item().child(format!("Message {n}"))).collect_view()))`,
      `<div className="h-32"><UI.MessageScrollerProvider autoScroll defaultScrollPosition="${position}"><UI.MessageScroller><UI.MessageScrollerViewport><UI.MessageScrollerContent>{Array.from({length:${n}},(_,i)=><UI.MessageScrollerItem messageId={String(i+1)} key={i}>Message {i+1}</UI.MessageScrollerItem>)}</UI.MessageScrollerContent></UI.MessageScrollerViewport><UI.MessageScrollerButton direction="${direction}" behavior="instant"/></UI.MessageScroller></UI.MessageScrollerProvider></div>`);
  }

  // Seed a long-lived notice *after* mount so the baseline captures the
  // notification itself, not just the Show Toast button. Constrain fixed
  // positioning to a separate containing block for each simultaneous example.
  for (const family of ['toast','sonner']) for (const detail of [false,true]) {
    const name = detail ? 'with-description' : 'basic', id = `${family}-${name}`;
    const title = 'Event created', desc = 'Sunday, December 3 at 9:00 AM';
    const frame = 'relative h-40 w-[400px] origin-top-left scale-[0.72] [transform:translateZ(0)]';
    const push = `Toast {key: String::new(),message:"${title}".into(),politeness:ToastPoliteness::Polite,expiry:Some(std::time::Duration::from_secs(3600))}`;
    const child = `let queue=${detail ? 'use_notifications()' : 'use_toast_queue()'}; let show=move || queue.push(${push}${detail ? `,"${desc}"` : ''}); let initial=show.clone(); Effect::new(move |_| initial()); button::button().variant(button::ButtonVariant::Outline).on_press(move |_| show()).child("Show Toast")`;
    let jsx;
    if (family === 'sonner') {
      jsx = `{React.createElement(function Example(){
        const dark=React.useSyncExternalStore(cb=>{const ob=new MutationObserver(cb);ob.observe(document.documentElement,{attributes:true,attributeFilter:['class']});return ()=>ob.disconnect()},()=>document.documentElement.classList.contains('dark'));
        const show=()=>import('sonner').then(({toast})=>toast('${title}',{toasterId:'${id}',duration:Infinity${detail ? `,description:'${desc}'` : ''}}));
        React.useEffect(()=>{show()},[]); return <><Button.Button variant="outline" onPress={show}>Show Toast</Button.Button><UI.Toaster id="${id}" theme={dark?'dark':'light'} closeButton={${detail}}/></>
      })}`;
    } else {
      // Use public slots because the default Toaster portals into document.body.
      // The content below is the pinned base/ui/toast.tsx ToastList composition.
      jsx = `<UI.ToastProvider timeout={0}>{React.createElement(function Example(){const manager=UI.useToastManager(); const show=()=>manager.add({title:'${title}'${detail ? `,description:'${desc}'` : ''}}); React.useEffect(()=>{show()},[]); return <><Button.Button variant="outline" onPress={show}>Show Toast</Button.Button><UI.ToastViewport>{manager.toasts.map(t=><UI.Toast key={t.id} toast={t}><UI.ToastContent><div className="flex min-w-0 flex-1 flex-col gap-1"><UI.ToastTitle/><UI.ToastDescription/></div><UI.ToastAction/><UI.ToastClose/></UI.ToastContent></UI.Toast>)}</UI.ToastViewport></>})}</UI.ToastProvider>`;
    }
    pair(family,name,`html::div().class("${frame}").child(toaster().close_button(${family === 'toast' || detail}).children(|| { ${child} }))`, `<div className="${frame}">${jsx}</div>`);
  }
};
