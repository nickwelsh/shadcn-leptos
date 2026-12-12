// Public Phase 5 APIs, installed through the CLI just like the original cases.
module.exports = ({add}) => {
  const component = (name, body) => `{React.createElement(function ${name}() { ${body} })}`;
  const pair = (family, name, rust, jsx) => add(family, `api-${name}`, `{use crate::components::ui::${family.replaceAll('-', '_')}::*; ${rust}}`, jsx);
  for (const controlled of [false, true]) {
    pair('data-table', controlled ? 'controlled-selection' : 'payments',
      `let selected = RwSignal::new(Vec::<String>::new()); let hidden = RwSignal::new(Vec::<usize>::new()); let action = RwSignal::new(String::new()); (html::button().on(leptos::ev::click, move |_| hidden.set(vec![1])).child("Hide email"), data_table("Payments", ["Name", "Email"]).selection_mode(table::TableSelectionMode::Multiple)${controlled ? '.selected_keys(Signal::derive(|| vec!["1".into()]))' : '.selected_keys(selected)'}.on_selection_change(move |keys| selected.set(keys)).hidden_columns(hidden).cell(|_, col, value| html::span().class(if col == 0 {"font-medium"} else {""}).child(value)).actions(move |_, row| html::button().on(leptos::ev::click, move |_| action.set(row[0].clone())).child("Copy name")).rows([["Ada", "ada@example.com"], ["Bo", "bo@example.com"]]), html::output().child(move || format!("{}|{}", selected.get().join(","), action.get())))`,
      component(`Payments${controlled}`, `const [selected,setSelected] = React.useState(new Set()), [hidden,hide] = React.useState(false), [action,setAction] = React.useState(''); const rows = [['Ada','ada@example.com'],['Bo','bo@example.com']]; return <><button onClick={()=>hide(true)}>Hide email</button><div className="w-full"><div className="flex items-center py-4"><UI.Input type="search" aria-label="Filter Payments" className="max-w-sm"/></div><div className="overflow-hidden rounded-md border"><UI.Table aria-label="Payments" selectionMode="multiple" selectedKeys={${controlled ? "new Set(['1'])" : 'selected'}} onSelectionChange={setSelected}><UI.TableHeader><UI.TableHead id="name" isRowHeader>Name</UI.TableHead>{!hidden && <UI.TableHead id="email">Email</UI.TableHead>}<UI.TableHead id="actions">Actions</UI.TableHead></UI.TableHeader><UI.TableBody>{rows.map((row,i)=><UI.TableRow id={String(i)} key={i}><UI.TableCell><span className="font-medium">{row[0]}</span></UI.TableCell>{!hidden && <UI.TableCell><span>{row[1]}</span></UI.TableCell>}<UI.TableCell><button onClick={()=>setAction(row[0])}>Copy name</button></UI.TableCell></UI.TableRow>)}</UI.TableBody></UI.Table></div><div className="flex items-center justify-end space-x-2 py-4"><span role="status" className="flex-1 text-sm text-muted-foreground">Page 1 of 1</span><div className="space-x-2"><UI.Button variant="outline" size="sm" isDisabled>Previous</UI.Button><UI.Button variant="outline" size="sm" isDisabled>Next</UI.Button></div></div></div><output>{[...selected].join(',')}|{action}</output></>`));
  }
  for (const composed of [false, true]) {
    pair('carousel', composed ? 'composed' : 'looping',
      `let controller = CarouselController::new(); let selected = RwSignal::new(0usize); (html::div().class("px-12 py-4").child(${composed ? 'carousel_root("Slides").child(carousel("Slides").controller(controller).looping(true).on_select(move |i| selected.set(i)).content(["First", "Second", "Third"]))' : 'carousel("Slides").controller(controller).looping(true).on_select(move |i| selected.set(i)).slides(["First", "Second", "Third"])'}), html::button().on(leptos::ev::click, move |_| controller.scroll_to(2)).child("Last slide"), html::button().on(leptos::ev::click, move |_| controller.next()).child("Advance"), html::output().child(move || selected.get().to_string()))`,
      component(`Slides${composed}`, `const [api,setApi] = React.useState(), [selected,setSelected] = React.useState(0), [settled,setSettled] = React.useState(true); React.useEffect(()=>{if (!api) return; const sync=()=>setSelected(api.selectedScrollSnap()), drag=()=>setSettled(false), settle=()=>setSettled(true); api.on('select',sync).on('pointerDown',drag).on('settle',settle); return ()=>{api.off('select',sync).off('pointerDown',drag).off('settle',settle)}},[api]); return <><div className="px-12 py-4"><UI.Carousel aria-label="Slides" opts={{loop:true}} setApi={setApi}><UI.CarouselContent>{['First','Second','Third'].map(s=><UI.CarouselItem key={s}>{s}</UI.CarouselItem>)}</UI.CarouselContent>${composed ? '' : '<UI.CarouselPrevious/><UI.CarouselNext/>'}</UI.Carousel></div><button onClick={()=>api?.scrollTo(2,true)}>Last slide</button><button onClick={()=>api?.scrollNext(true)}>Advance</button><output data-settled={settled}>{selected}</output></>`));
  }
  // Panel onResize observes physical pixels, unlike onLayoutChanged's logical
  // percentages. Ignore observer notifications that do not change the rounded
  // percentage contract (including subpixel reflow of an untouched panel).
  for (const vertical of [false, true]) {
    pair('resizable', vertical ? 'three-vertical' : 'three-horizontal',
      `let result = RwSignal::new(String::new()); let resized = RwSignal::new(vec![String::new(); 3]); (html::div().class("h-40").child(resizable("Resize panels").vertical(${vertical}).with_handle(true).on_layout_change(move |v| result.set(v.iter().map(|n| format!("{n:.0}")).collect::<Vec<_>>().join(","))).on_resize(move |(i, value)| resized.update(|v| v[i] = format!("{value:.0}"))).panel_list([resizable_panel("Left").initial_percent(30.).min_percent(10.).max_percent(60.), resizable_panel("Middle").initial_percent(40.).min_percent(20.).max_percent(70.).collapsible(0.), resizable_panel("Right").initial_percent(30.).min_percent(10.).max_percent(80.)])), html::output().attr("data-resized", move || resized.get().join(",")).child(move || result.get()))`,
      component(`Panels${vertical}`, `const [result,setResult] = React.useState(''), [resized,setResized] = React.useState(['','','']); const onResize=(size,id,previous)=>{if(previous && Math.round(size.asPercentage)!==Math.round(previous.asPercentage)) setResized(v=>v.map((value,i)=>['left','middle','right'][i]===id?String(Math.round(size.asPercentage)):value))}; return <><div className="h-40"><UI.ResizablePanelGroup orientation="${vertical ? 'vertical' : 'horizontal'}" onLayoutChanged={v=>setResult(['left','middle','right'].map(k=>Math.round(v[k])).join(','))}><UI.ResizablePanel id="left" defaultSize="30%" minSize="10%" maxSize="60%" onResize={onResize}>Left</UI.ResizablePanel><UI.ResizableHandle aria-label="Resize panels 1" withHandle/><UI.ResizablePanel id="middle" defaultSize="40%" minSize="20%" maxSize="70%" collapsible collapsedSize="0%" onResize={onResize}>Middle</UI.ResizablePanel><UI.ResizableHandle aria-label="Resize panels 2" withHandle/><UI.ResizablePanel id="right" defaultSize="30%" minSize="10%" maxSize="80%" onResize={onResize}>Right</UI.ResizablePanel></UI.ResizablePanelGroup></div><output data-resized={resized.join(',')}>{result}</output></>`));
  }
  // Isolate clamping from upstream's multi-panel redistribution and keyboard
  // collapse snapping: the three-panel cases above retain collapse/restore.
  for (const vertical of [false, true]) {
    pair('resizable', vertical ? 'bounds-vertical' : 'bounds-horizontal',
      `let result = RwSignal::new(String::new()); let resized = RwSignal::new(vec![String::new(); 2]); (html::div().class("h-40").child(resizable("Constrained panels").vertical(${vertical}).with_handle(true).on_layout_change(move |v| result.set(v.iter().map(|n| format!("{n:.0}")).collect::<Vec<_>>().join(","))).on_resize(move |(i, value)| resized.update(|v| v[i] = format!("{value:.0}"))).panel_list([resizable_panel("Left").initial_percent(40.).min_percent(20.).max_percent(60.), resizable_panel("Right").initial_percent(60.).min_percent(40.).max_percent(80.)])), html::output().attr("data-resized", move || resized.get().join(",")).child(move || result.get()))`,
      component(`Bounds${vertical}`, `const [result,setResult] = React.useState(''), [resized,setResized] = React.useState(['','']); const onResize=(size,id,previous)=>{if(previous) setResized(v=>v.map((value,i)=>['left','right'][i]===id?String(Math.round(size.asPercentage)):value))}; return <><div className="h-40"><UI.ResizablePanelGroup orientation="${vertical ? 'vertical' : 'horizontal'}" onLayoutChanged={v=>setResult(['left','right'].map(k=>Math.round(v[k])).join(','))}><UI.ResizablePanel id="left" defaultSize="40%" minSize="20%" maxSize="60%" onResize={onResize}>Left</UI.ResizablePanel><UI.ResizableHandle aria-label="Constrained panels 1" withHandle/><UI.ResizablePanel id="right" defaultSize="60%" minSize="40%" maxSize="80%" onResize={onResize}>Right</UI.ResizablePanel></UI.ResizablePanelGroup></div><output data-resized={resized.join(',')}>{result}</output></>`));
  }
  for (const kind of ['Bar','Line']) {
    pair('chart', `series-${kind.toLowerCase()}`,
      `chart("Traffic").kind(ChartKind::${kind}).legend_content(|series| html::div().class("text-xs pt-3").child(series.into_iter().map(|s| s.label).collect::<Vec<_>>().join(" / "))).series([ChartSeries::new("desktop", "Desktop", [ChartPoint::new("Jan", 10.), ChartPoint::new("Feb", 20.)]).color("#2563eb"), ChartSeries::new("mobile", "Mobile", [ChartPoint::new("Jan", 20.), ChartPoint::new("Feb", 10.)]).color("#e11d48")])`,
      `{React.createElement(React.lazy(()=>import('recharts').then(R=>({default:()=> <>
        <UI.ChartContainer config={{desktop:{label:'Desktop',color:'#2563eb'},mobile:{label:'Mobile',color:'#e11d48'}}}>
          <R.${kind}Chart data={[{month:'Jan',desktop:10,mobile:20},{month:'Feb',desktop:20,mobile:10}]} barGap={0}>
            <R.XAxis dataKey="month" hide/><R.YAxis domain={[0,20]} hide/>
            ${['desktop','mobile'].map((key,i)=>`<R.${kind} name="${i?'Mobile':'Desktop'}" dataKey="${key}" ${kind==='Bar' ? 'fill' : 'stroke'}="var(--color-${key})" ${kind==='Line'?'strokeWidth={2} dot={false} activeDot={false}':''} isAnimationActive={false}/>`).join('')}
            <R.Tooltip cursor={false} isAnimationActive={false} position={{x:0,y:0}} wrapperStyle={{top:8,right:8,left:'auto',transform:'none',pointerEvents:'none'}}
              content={({active,payload})=>active&&payload?.length ? <div role="tooltip" className="rounded-md border bg-background px-3 py-2 text-xs shadow-md pointer-events-none">{payload.map(p=>p.name+': '+p.value).join(' / ')}</div>:null}/>
          </R.${kind}Chart>
        </UI.ChartContainer><div className="text-xs pt-3">Desktop / Mobile</div></> }))))}`);
  }
  // A caller-owned plot must receive scoped variables from the public helpers,
  // independently of ChartBuilder's internally generated container and style.
  pair('chart', 'container-style',
    `chart_container().style(chart_series_style(&[ChartSeries::new("desktop", "Desktop", []).color("#2563eb"), ChartSeries::new("mobile", "Mobile", []).color("#e11d48")])).child(leptos::svg::svg().class("absolute inset-0").attr("role", "img").attr("aria-label", "Series colors").attr("width", "100%").attr("height", "100%").child((leptos::svg::rect().attr("width", "50%").attr("height", "100%").attr("fill", "var(--color-desktop)"), leptos::svg::rect().attr("x", "50%").attr("width", "50%").attr("height", "100%").attr("fill", "var(--color-mobile)"))))`,
    `<UI.ChartContainer className="relative min-w-0" config={{desktop:{label:'Desktop',color:'#2563eb'},mobile:{label:'Mobile',color:'#e11d48'}}}><svg className="absolute inset-0" role="img" aria-label="Series colors" width="100%" height="100%"><rect width="50%" height="100%" fill="var(--color-desktop)"/><rect x="50%" width="50%" height="100%" fill="var(--color-mobile)"/></svg></UI.ChartContainer>`);
  for (const start of [false,true]) {
    pair('message-scroller', start ? 'controller-start' : 'controller-end',
      `let controller = MessageScrollController::new(); (html::div().class("relative h-28").child(message_scroller("Messages").controller(controller).default_scroll_position(ScrollEdge::${start?'Start':'End'}).auto_scroll(false).viewport(html::div().class("h-80").child("Conversation"))), html::button().on(leptos::ev::click, move |_| controller.scroll_to(ScrollEdge::${start?'End':'Start'})).child("Jump"), html::output().child(move || format!("{}:{}:{}", controller.scrollable.get(), controller.at_start.get(), controller.at_end.get())))`,
      component(`Messages${start}`, `
        const [state,setState] = React.useState('false:true:true'); const ref=React.useRef();
        const sync=()=>{const e=ref.current; if(e)setState([e.scrollHeight>e.clientHeight,e.scrollTop<=8,e.scrollHeight-e.clientHeight-e.scrollTop<=8].join(':'))};
        React.useLayoutEffect(()=>{const e=ref.current; e.scrollTop=${start?'0':'e.scrollHeight'};sync()},[]);
        return <UI.MessageScrollerProvider autoScroll={false} defaultScrollPosition="${start?'start':'end'}">
          <div className="relative h-28"><UI.MessageScrollerViewport ref={ref} aria-label="Messages" onScroll={sync}>
            <UI.MessageScrollerContent><div className="h-80">Conversation</div></UI.MessageScrollerContent>
          </UI.MessageScrollerViewport></div>
          <button onClick={()=>{const e=ref.current;e.scrollTop=${start?'e.scrollHeight':'0'};sync()}}>Jump</button><output>{state}</output>
        </UI.MessageScrollerProvider>`));
  }
  // Native Leptos .class() replaces the prior attribute, whereas the upstream
  // Item merges className. Keep its containment/content-visibility classes:
  // apart from virtualization, they affect Chromium's composited border paint.
  pair('message-scroller', 'visible-messages',
    `let controller = MessageScrollController::new(); (html::div().class("relative h-20").child((message_scroller("Messages").controller(controller).auto_scroll(false).default_scroll_position(ScrollEdge::Start).parts(message_scroller_content(controller).child((1..=4).map(|i| message_scroller_message(i.to_string()).class(message_scroller_style().item().class("h-20").classes()).child(format!("Message {i}"))).collect_view())), message_scroller_button(controller, ScrollEdge::Start))), html::button().on(leptos::ev::click, move |_| { controller.scroll_to_message("3", MessageScrollAlign::Start); }).child("Message 3"), html::output().child(move || controller.visible_message_ids.get().join(",")))`,
    `<UI.MessageScrollerProvider autoScroll={false} defaultScrollPosition="start">${component('VisibleMessages', `const controller=UI.useMessageScroller(); const visibility=UI.useMessageScrollerVisibility(); return <><div className="relative h-20"><UI.MessageScrollerViewport aria-label="Messages"><UI.MessageScrollerContent>{[1,2,3,4].map(i=><UI.MessageScrollerItem key={i} messageId={String(i)} className="h-20">Message {i}</UI.MessageScrollerItem>)}</UI.MessageScrollerContent></UI.MessageScrollerViewport><UI.MessageScrollerButton direction="start" behavior="instant"/></div><button onClick={()=>controller.scrollToMessage('3',{align:'start',behavior:'instant'})}>Message 3</button><output>{visibility.visibleMessageIds.join(',')}</output></>` )}</UI.MessageScrollerProvider>`);
  // Keep Aria's native default. The opt-in recipe uses the pinned Base primitive
  // for measurement/dragging, and the actual transformed upstream ScrollBar.
  for (const horizontal of [false,true]) {
    pair('scroll-area', horizontal ? 'horizontal-bar' : 'vertical-bar',
      `scroll_area().class("h-24".to_owned()).scrollbar(ScrollBar { horizontal: ${horizontal}, visibility: ScrollBarVisibility::Always, ..Default::default() }).child(html::div().class("${horizontal?'w-[640px] h-12':'h-80'}").child("Scrollable content"))`,
      `{React.createElement(React.lazy(()=>import('./base-scroll-area').then(B=>import('@base-ui/react/scroll-area').then(({ScrollArea:P})=>({default:function Scroll${horizontal}() {
        const horizontal=${horizontal};
        const onKeyDown=e=>{
          const el=e.currentTarget, axis=horizontal?'scrollLeft':'scrollTop', client=horizontal?el.clientWidth:el.clientHeight;
          let next;
          switch(e.key) {
            case 'Home': next=0; break;
            case 'End': next=horizontal?el.scrollWidth:el.scrollHeight; break;
            case 'PageDown': next=el[axis]+client; break;
            case 'PageUp': next=el[axis]-client; break;
            case 'ArrowRight': if(horizontal)next=el[axis]+40; break;
            case 'ArrowLeft': if(horizontal)next=el[axis]-40; break;
            case 'ArrowDown': if(!horizontal)next=el[axis]+40; break;
            case 'ArrowUp': if(!horizontal)next=el[axis]-40; break;
          }
          if(next!==undefined){e.preventDefault();el[axis]=next}
        };
        return <P.Root data-slot="scroll-area" className="relative h-24">
          <P.Viewport data-slot="scroll-area-viewport" role="region" aria-label="${horizontal?'Horizontal':'Vertical'} scroll" onKeyDown={onKeyDown}
            className="size-full rounded-[inherit] transition-[color,box-shadow] outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-1">
            <P.Content>
              <div className="${horizontal?'w-[640px] h-12':'h-80'}">Scrollable content</div>
            </P.Content>
          </P.Viewport>
          <B.ScrollBar orientation="${horizontal?'horizontal':'vertical'}" keepMounted/>
          <P.Corner/>
        </P.Root>;
      }})))))}`);
  }
};
