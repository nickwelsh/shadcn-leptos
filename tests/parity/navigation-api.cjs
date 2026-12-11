module.exports = ({add}) => {
  for (const family of ['dropdown-menu','context-menu']) {
    const m = family.replaceAll('-', '_'), ui = family === 'dropdown-menu' ? 'DropdownMenu' : 'ContextMenu';
    const trigger = family === 'dropdown-menu' ? `${m}("Search actions")` : `${m}("Search actions",button::button().variant(button::ButtonVariant::Outline).child("Search actions"))`;
    add(family, 'api-visible-prefix',
      `{ use ${m}::*; let selected=RwSignal::new(String::new()); (${trigger}.child((${m}_item("internal-z").on_action(move || selected.set("Open".into())).child("Open"),${m}_item("internal-a").on_action(move || selected.set("Options".into())).child("Options"),${m}_item("internal-b").disabled(true).child("Optimize"))),html::output().child(move || selected.get())) }`,
      `{React.createElement(function Example(){const [selected,setSelected]=React.useState('');return <><UI.${ui}Trigger><Button.Button variant="outline">Search actions</Button.Button><UI.${ui} aria-label="Search actions" onAction={key=>setSelected(key==='internal-z'?'Open':'Options')}><UI.${ui}Item id="internal-z">Open</UI.${ui}Item><UI.${ui}Item id="internal-a">Options</UI.${ui}Item><UI.${ui}Item id="internal-b" isDisabled>Optimize</UI.${ui}Item></UI.${ui}></UI.${ui}Trigger><output>{selected}</output></>})}`);
    add(family,'api-target-placement',
      `{use ${m}::*;(html::div().id("api-${family}-target"),${trigger}.portal_target("#api-${family}-target").placement(preview_portal::PopupPlacement {side:preview_portal::PopupSide::Right,align:preview_portal::PopupAlign::Start,side_offset:12.,..Default::default()}).child(${m}_item("save").child("Save")))}`,
      `{React.createElement(React.lazy(()=>import('react-aria/PortalProvider').then(({UNSAFE_PortalProvider:P})=>({default:function Example(){const target=React.useRef(null);return <><div id="api-${family}-target" ref={target}/><P getContainer={()=>target.current}><UI.${ui}Trigger><Button.Button variant="outline">Search actions</Button.Button><UI.${ui} aria-label="Search actions" placement="right top" offset={12}><UI.${ui}Item id="save">Save</UI.${ui}Item></UI.${ui}></UI.${ui}Trigger></P></>}}))))}`);
  }
  add('dropdown-menu', 'api-controlled',
    `{ let open=RwSignal::new(false); let changes=RwSignal::new(0); (html::button().on(leptos::ev::click,move |_| open.set(true)).child("Open externally"), dropdown_menu::dropdown_menu("Actions").open(open).on_open_change(move |_| changes.update(|n| *n+=1)).trigger(html::span().child("Rich actions")).placement(preview_portal::PopupPlacement { side:preview_portal::PopupSide::Right,align:preview_portal::PopupAlign::Start,side_offset:8.,..Default::default() }).child(dropdown_menu::dropdown_menu_item("save").child("Save")),html::output().child(move || changes.get().to_string())) }`,
    `{React.createElement(function Example(){const [open,setOpen]=React.useState(false),[changes,setChanges]=React.useState(0);return <><button onClick={()=>{setOpen(true);setChanges(n=>n+1)}}>Open externally</button><UI.DropdownMenuTrigger isOpen={open} onOpenChange={v=>{setOpen(v);setChanges(n=>n+1)}}><Button.Button variant="outline"><span>Rich actions</span></Button.Button><UI.DropdownMenu aria-label="Actions" placement="right top" offset={8}><UI.DropdownMenuItem id="save">Save</UI.DropdownMenuItem></UI.DropdownMenu></UI.DropdownMenuTrigger><output>{changes}</output></>})}`);
  add('dropdown-menu', 'api-trigger-root',
    `{ let clicks=RwSignal::new(0); (dropdown_menu::dropdown_menu("Actions").trigger_root(move || html::button().r#type("button").id("caller-trigger").class(format!("{} caller-root",dropdown_menu::dropdown_menu_style().trigger().classes())).attr("data-variant","outline").attr("data-size","default").attr("data-caller","retained").on(leptos::ev::click,move |_| clicks.update(|n| *n+=1)).child(html::strong().child("Custom actions"))).child(dropdown_menu::dropdown_menu_item("save").child("Save")),html::output().child(move || clicks.get().to_string())) }`,
    `{React.createElement(function Example(){const [clicks,setClicks]=React.useState(0);return <><UI.DropdownMenuTrigger><Button.Button variant="outline" id="caller-trigger" className="caller-root" data-caller="retained" onPressStart={()=>setClicks(n=>n+1)}><strong>Custom actions</strong></Button.Button><UI.DropdownMenu aria-label="Actions"><UI.DropdownMenuItem id="save">Save</UI.DropdownMenuItem></UI.DropdownMenu></UI.DropdownMenuTrigger><output>{clicks}</output></>})}`);
  add('menubar', 'api-sibling-switch',
    `{use menubar::*; menubar().child((menubar_menu("File").child(menubar_group().child(menubar_item("open").child("Open"))),menubar_menu("Edit").child(menubar_radio_group("View").child(menubar_radio_item("grid",RwSignal::new("grid".to_owned())).child("Grid"))))) }`,
    '<UI.Menubar><UI.MenubarMenu><UI.MenubarTrigger>File</UI.MenubarTrigger><UI.MenubarContent><UI.MenubarGroup><UI.MenubarItem>Open</UI.MenubarItem></UI.MenubarGroup></UI.MenubarContent></UI.MenubarMenu><UI.MenubarMenu><UI.MenubarTrigger>Edit</UI.MenubarTrigger><UI.MenubarContent><UI.MenubarRadioGroup aria-label="View" value="grid"><UI.MenubarRadioItem value="grid">Grid</UI.MenubarRadioItem></UI.MenubarRadioGroup></UI.MenubarContent></UI.MenubarMenu></UI.Menubar>');
  add('menubar','api-target-alignment',
    `{use menubar::*;(html::div().id("api-menubar-target"),menubar().child(menubar_menu("Aligned actions").portal_target("#api-menubar-target").placement(preview_portal::PopupPlacement {align:preview_portal::PopupAlign::End,side_offset:12.,..Default::default()}).child(menubar_item("save").child("Save"))))}`,
    `{React.createElement(function Example(){const target=React.useRef(null);return <><div id="api-menubar-target" ref={target}/><UI.Menubar><UI.MenubarMenu><UI.MenubarTrigger>Aligned actions</UI.MenubarTrigger><UI.MenubarPortal container={target}><UI.MenubarContent align="end" alignOffset={0} sideOffset={12}><UI.MenubarItem>Save</UI.MenubarItem></UI.MenubarContent></UI.MenubarPortal></UI.MenubarMenu></UI.Menubar></>})}`);
  add('navigation-menu', 'api-shared-viewport',
    `{ use navigation_menu::*; navigation_menu_shared(NavigationMenuState::new(),NavigationMenuAlign::Start,|| navigation_menu_list().child((navigation_menu_item().child(navigation_menu_disclosure("Products",html::a().href("#products").child("Product guide"))),navigation_menu_item().child(navigation_menu_disclosure("Learn",html::a().href("#learn").child("Learning guide")))))) }`,
    '<UI.NavigationMenu><UI.NavigationMenuList><UI.NavigationMenuItem value="products"><UI.NavigationMenuTrigger>Products</UI.NavigationMenuTrigger><UI.NavigationMenuContent><a href="#products">Product guide</a></UI.NavigationMenuContent></UI.NavigationMenuItem><UI.NavigationMenuItem value="learn"><UI.NavigationMenuTrigger>Learn</UI.NavigationMenuTrigger><UI.NavigationMenuContent><a href="#learn">Learning guide</a></UI.NavigationMenuContent></UI.NavigationMenuItem></UI.NavigationMenuList></UI.NavigationMenu>');
  add('sidebar', 'api-cookie-mobile',
    `{ let state=sidebar::SidebarState::new("api-sidebar",true); sidebar::sidebar_provider().child((sidebar::sidebar(state).child(sidebar::sidebar_content().child("Mobile navigation")),html::button().on(leptos::ev::click,move |_| state.open.update(|v| *v=!*v)).child("Desktop toggle"),html::button().on(leptos::ev::click,move |_| state.toggle_mobile()).child("Mobile toggle"),html::output().child(move || format!("{}:{}",state.open.get(),state.mobile_open.get())))) }`,
    `{React.createElement(function Example(){return <UI.SidebarProvider><UI.Sidebar><UI.SidebarContent>Mobile navigation</UI.SidebarContent></UI.Sidebar>{React.createElement(function Controls(){const state=UI.useSidebar();return <><button onClick={()=>state.setOpen(v=>!v)}>Desktop toggle</button><button onClick={()=>state.setOpenMobile(v=>!v)}>Mobile toggle</button><output>{String(state.open)}:{String(state.openMobile)}</output></>})}</UI.SidebarProvider>})}`);
  add('sidebar', 'api-tooltip-action-skeleton',
    `{ use sidebar::*;
       let state=SidebarState::new("api-tools",false); let actions=RwSignal::new(0);
       let projects=sidebar_menu_item().child(sidebar_menu_button().tooltip(state,"Projects").tooltip_content(html::strong().child("Project shortcuts")).child(html::span().attr("aria-label","Projects").child("P")));
       let recent=sidebar_menu_item().child((sidebar_menu_button().child("Recent"),sidebar_menu_hover_action().attr("aria-label","More recent").on(leptos::ev::click,move |_| actions.update(|n| *n+=1)).child("+")));
       sidebar_provider().child((sidebar(state).collapsible(SidebarCollapsible::Icon).child(sidebar_content().child(sidebar_menu().child(projects))),html::div().class("[&_[data-sidebar=menu-skeleton]_div]:animate-none").style("width:200px").child(sidebar_menu().child((recent,sidebar_menu_item().child(sidebar_menu_skeleton_content(true,"72px")),sidebar_menu_item().child(sidebar_menu_skeleton_content(false,"96px"))))),html::output().child(move || actions.get().to_string()))) }`,
    `{React.createElement(function Example(){const [actions,setActions]=React.useState(0);return <UI.SidebarProvider defaultOpen={false}><UI.Sidebar collapsible="icon"><UI.SidebarContent><UI.SidebarMenu><UI.SidebarMenuItem><UI.SidebarMenuButton tooltip={{children:<strong>Project shortcuts</strong>}}><span aria-label="Projects">P</span></UI.SidebarMenuButton></UI.SidebarMenuItem></UI.SidebarMenu></UI.SidebarContent></UI.Sidebar><div className="[&_[data-sidebar=menu-skeleton]_div]:animate-none" style={{width:200}}><UI.SidebarMenu><UI.SidebarMenuItem><UI.SidebarMenuButton>Recent</UI.SidebarMenuButton><UI.SidebarMenuAction showOnHover aria-label="More recent" onPress={()=>setActions(n=>n+1)}>+</UI.SidebarMenuAction></UI.SidebarMenuItem><UI.SidebarMenuItem><UI.SidebarMenuSkeleton showIcon className="[&_[data-sidebar=menu-skeleton-text]]:max-w-none [&_[data-sidebar=menu-skeleton-text]]:flex-none [&_[data-sidebar=menu-skeleton-text]]:w-[72px]"/></UI.SidebarMenuItem><UI.SidebarMenuItem><UI.SidebarMenuSkeleton className="[&_[data-sidebar=menu-skeleton-text]]:max-w-none [&_[data-sidebar=menu-skeleton-text]]:flex-none [&_[data-sidebar=menu-skeleton-text]]:w-[96px]"/></UI.SidebarMenuItem></UI.SidebarMenu></div><output>{actions}</output></UI.SidebarProvider>})}`);
  for (const family of ['toast','sonner']) {
    const rust = `{ use ${family}::*;
      let manager=Notifications::new(); let saved=RwSignal::new(0); let show=manager.clone(); let pending=manager.clone();
      let result=StoredValue::new(None::<Result<String,String>>); let wake=StoredValue::new(None::<std::task::Waker>);
      toaster().manager(manager).children(move || (
        html::button().on(leptos::ev::click,move |_| show.push_with_options(Toast {key:"work".into(),message:"Draft saved".into(),politeness:ToastPoliteness::Polite,expiry:Some(std::time::Duration::from_millis(5000))},"",ToastOptions {action:Some(ToastAction::new("Undo",move || saved.update(|n| *n+=1))),..Default::default()})).child("Show notice"),
        html::button().on(leptos::ev::click,move |_| {result.set_value(None);pending.promise("work","Saving",std::future::poll_fn(move |cx| {if let Some(value)=result.get_value(){result.set_value(None);std::task::Poll::Ready(value)}else{wake.set_value(Some(cx.waker().clone()));std::task::Poll::Pending}}));}).child("Start promise"),
        html::button().on(leptos::ev::click,move |_| {result.set_value(Some(Ok("Saved".into())));if let Some(w)=wake.get_value(){wake.set_value(None);w.wake();}}).child("Resolve notice"),
        html::button().on(leptos::ev::click,move |_| {result.set_value(Some(Err("Failed".into())));if let Some(w)=wake.get_value(){wake.set_value(None);w.wake();}}).child("Reject notice"),
        html::output().child(move || saved.get().to_string()))) }`;
    const jsx = family === 'sonner'
      ? `{React.createElement(function Example(){
          const [saved,setSaved]=React.useState(0), timer=React.useRef(null), settle=React.useRef(null);
          const show=()=>import('sonner').then(({toast})=>{
            timer.current={toast,remaining:5000,started:performance.now(),paused:false};
            toast('Draft saved',{id:'work',toasterId:'api-actions',duration:5000,action:{label:'Undo',onClick:()=>{timer.current=null;setSaved(n=>n+1)}}});
          });
          // Pinned Sonner pauses on hover, not focus. Its public keyed duration
          // updates compose a focus-pause recipe without replacing its markup.
          const pause=e=>{
            const t=timer.current;
            if(!t || t.paused || !e.target.closest('[data-sonner-toast]')) return;
            t.remaining=Math.max(0,t.remaining-(performance.now()-t.started));t.paused=true;
            t.toast('Draft saved',{id:'work',toasterId:'api-actions',duration:Infinity});
          };
          const resume=e=>{
            if(e.currentTarget.contains(e.relatedTarget)) return;
            const t=timer.current;
            if(!t || !t.paused || !t.toast.getToasts().some(n=>n.id==='work')) return;
            t.paused=false;t.started=performance.now();
            t.toast('Draft saved',{id:'work',toasterId:'api-actions',duration:Math.max(1,t.remaining)});
          };
          // Reusing the key also preserves its old Infinity pause duration
          // unless the next notice explicitly restores the timed policy.
          const promise=()=>import('sonner').then(({toast})=>{timer.current=null;toast.promise(new Promise((resolve,reject)=>{settle.current={resolve,reject}}),{id:'work',toasterId:'api-actions',duration:5000,action:undefined,cancel:undefined,loading:'Saving',success:v=>v,error:v=>v})});
          return <><button onClick={show}>Show notice</button><button onClick={promise}>Start promise</button><button onClick={()=>settle.current.resolve('Saved')}>Resolve notice</button><button onClick={()=>settle.current.reject('Failed')}>Reject notice</button><output>{saved}</output><div onFocusCapture={pause} onBlurCapture={resume}><UI.Toaster id="api-actions"/></div></>})}`
      : `<UI.ToastProvider timeout={5000}>{React.createElement(function Example(){const manager=UI.useToastManager(),[saved,setSaved]=React.useState(0),settle=React.useRef(null);return <><button onClick={()=>manager.add({id:'work',title:'Draft saved'})}>Show notice</button><button onClick={()=>manager.promise(new Promise((resolve,reject)=>{settle.current={resolve,reject}}),{loading:{id:'work',title:'Saving'},success:v=>({title:v}),error:v=>({title:v})}).catch(()=>{})}>Start promise</button><button onClick={()=>settle.current.resolve('Saved')}>Resolve notice</button><button onClick={()=>settle.current.reject('Failed')}>Reject notice</button><output>{saved}</output><UI.ToastViewport>{manager.toasts.map(t=><UI.Toast key={t.id} toast={t}><UI.ToastContent><div className="flex min-w-0 flex-1 flex-col gap-1"><UI.ToastTitle/></div>{t.title==='Draft saved' && <UI.ToastAction onClick={()=>{setSaved(n=>n+1);manager.close(t.id)}}>Undo</UI.ToastAction>}<UI.ToastClose/></UI.ToastContent></UI.Toast>)}</UI.ToastViewport></>})}</UI.ToastProvider>`;
    add(family,'api-actions-pause-promise',rust,jsx);
    add(family,'api-publisher-lifetime-retry',
      `{use ${family}::*;
        let manager=Notifications::new();let publish=manager.clone();let mounted=RwSignal::new(true);let calls=RwSignal::new(0);let disposed=RwSignal::new(0);
        let result=StoredValue::new(None::<String>);let wake=StoredValue::new(None::<std::task::Waker>);
        toaster().manager(manager).children(move || (
          move || mounted.get().then(|| {
            // This reactive child owns the publishing handler and its action,
            // but not the manager, settlement channel, or parent counters.
            on_cleanup(move || disposed.update(|n|*n+=1));
            let publish=publish.clone();
            html::button().on(leptos::ev::click,move |_| {
              let retry=publish.clone();
              publish.push_with_options(Toast {key:"retry-work".into(),message:"Retry available".into(),politeness:ToastPoliteness::Polite,expiry:Some(std::time::Duration::from_secs(30))},"",ToastOptions {action:Some(ToastAction::new("Retry",move || {
                calls.update(|n|*n+=1);
                retry.promise("retry-work","Retrying",std::future::poll_fn(move |cx| {
                  if let Some(value)=result.get_value(){result.set_value(None);std::task::Poll::Ready(Ok(value))}else{wake.set_value(Some(cx.waker().clone()));std::task::Poll::Pending}
                }));
              })),..Default::default()});
            }).child("Publish retry")
          }),
          html::button().on(leptos::ev::click,move |_|mounted.set(false)).child("Unmount publisher"),
          html::button().on(leptos::ev::click,move |_|{result.set_value(Some("Retry saved".into()));if let Some(w)=wake.get_value(){wake.set_value(None);w.wake();}}).child("Resolve retry"),
          html::output().attr("data-counter","calls").child(move ||calls.get().to_string()),
          html::output().attr("data-counter","disposed").child(move ||disposed.get().to_string())))}`,
      family==='sonner'
        ? `{React.createElement(function Example(){
            const [mounted,setMounted]=React.useState(true),[calls,setCalls]=React.useState(0),[disposed,setDisposed]=React.useState(0),settle=React.useRef(null);
            const Publisher=React.useMemo(()=>function Publisher(){
              React.useEffect(()=>()=>setDisposed(n=>n+1),[]);
              const publish=()=>import('sonner').then(({toast})=>toast('Retry available',{id:'retry-work',toasterId:'api-retry',duration:30000,action:{label:'Retry',onClick:event=>{
                // Sonner's documented preventDefault escape hatch keeps its
                // post-callback dismissal from deleting this keyed update.
                event.preventDefault();setCalls(n=>n+1);
                toast.promise(new Promise(resolve=>{settle.current=resolve}),{id:'retry-work',toasterId:'api-retry',action:undefined,loading:'Retrying',success:value=>value,error:value=>value});
              }}}));
              return <button onClick={publish}>Publish retry</button>;
            },[]);
            return <>{mounted && <Publisher/>}<button onClick={()=>setMounted(false)}>Unmount publisher</button><button onClick={()=>settle.current('Retry saved')}>Resolve retry</button><output data-counter="calls">{calls}</output><output data-counter="disposed">{disposed}</output><UI.Toaster id="api-retry"/></>;
          })}`
        : `<UI.ToastProvider>{React.createElement(function Example(){
            const manager=UI.useToastManager(),[mounted,setMounted]=React.useState(true),[calls,setCalls]=React.useState(0),[disposed,setDisposed]=React.useState(0),settle=React.useRef(null);
            const Publisher=React.useMemo(()=>function Publisher(){
              React.useEffect(()=>()=>setDisposed(n=>n+1),[]);
              const publish=()=>manager.add({id:'retry-work',title:'Retry available',timeout:30000,actionProps:{children:'Retry',onClick:()=>{
                setCalls(n=>n+1);
                manager.promise(new Promise(resolve=>{settle.current=resolve}),{loading:{id:'retry-work',title:'Retrying',actionProps:undefined},success:value=>({title:value}),error:value=>({title:value})}).catch(()=>{});
              }}});
              return <button onClick={publish}>Publish retry</button>;
            },[]);
            return <>{mounted && <Publisher/>}<button onClick={()=>setMounted(false)}>Unmount publisher</button><button onClick={()=>settle.current('Retry saved')}>Resolve retry</button><output data-counter="calls">{calls}</output><output data-counter="disposed">{disposed}</output><UI.ToastViewport>{manager.toasts.map(t=><UI.Toast key={t.id} toast={t}><UI.ToastContent><div className="flex min-w-0 flex-1 flex-col gap-1"><UI.ToastTitle/></div><UI.ToastAction/><UI.ToastClose/></UI.ToastContent></UI.Toast>)}</UI.ToastViewport></>;
          })}</UI.ToastProvider>`);
    add(family,'api-empty-key-promise',
      `{use ${family}::*;let manager=Notifications::new();let pending=manager.clone();let result=StoredValue::new(None::<String>);let wake=StoredValue::new(None::<std::task::Waker>);
        toaster().manager(manager).children(move || (
          html::button().on(leptos::ev::click,move |_|pending.promise("","Anonymous saving",std::future::poll_fn(move |cx|{if let Some(value)=result.get_value(){result.set_value(None);std::task::Poll::Ready(Ok(value))}else{wake.set_value(Some(cx.waker().clone()));std::task::Poll::Pending}}))).child("Start anonymous promise"),
          html::button().on(leptos::ev::click,move |_|{result.set_value(Some("Anonymous saved".into()));if let Some(w)=wake.get_value(){wake.set_value(None);w.wake();}}).child("Resolve anonymous promise")))}`,
      family==='sonner'
        ? `{React.createElement(function Example(){const settle=React.useRef(null);return <><button onClick={()=>import('sonner').then(({toast})=>toast.promise(new Promise(resolve=>{settle.current=resolve}),{id:'',toasterId:'api-empty',loading:'Anonymous saving',success:value=>value,error:value=>value}))}>Start anonymous promise</button><button onClick={()=>settle.current('Anonymous saved')}>Resolve anonymous promise</button><UI.Toaster id="api-empty"/></>})}`
        : `<UI.ToastProvider>{React.createElement(function Example(){const manager=UI.useToastManager(),settle=React.useRef(null);return <><button onClick={()=>manager.promise(new Promise(resolve=>{settle.current=resolve}),{loading:{id:'',title:'Anonymous saving'},success:value=>({title:value}),error:value=>({title:value})}).catch(()=>{})}>Start anonymous promise</button><button onClick={()=>settle.current('Anonymous saved')}>Resolve anonymous promise</button><UI.ToastViewport>{manager.toasts.map(t=><UI.Toast key={t.id} toast={t}><UI.ToastContent><div className="flex min-w-0 flex-1 flex-col gap-1"><UI.ToastTitle/></div><UI.ToastClose/></UI.ToastContent></UI.Toast>)}</UI.ToastViewport></>})}</UI.ToastProvider>`);
  }
  add('sonner','api-placement-cancel',
    `{use sonner::*;let manager=Notifications::new();let show=manager.clone();let cancelled=RwSignal::new(0);toaster().manager(manager).position(ToastPosition::TopLeft).children(move || (html::button().on(leptos::ev::click,move |_| show.push_with_options(Toast {key:"cancel".into(),message:"Upload ready".into(),politeness:ToastPoliteness::Polite,expiry:Some(std::time::Duration::from_secs(30))},"",ToastOptions {cancel:Some(ToastAction::new("Cancel upload",move ||cancelled.update(|n|*n+=1))),..Default::default()})).child("Show upload"),html::output().child(move ||cancelled.get().to_string())))}`,
    `{React.createElement(function Example(){const [cancelled,setCancelled]=React.useState(0);return <><button onClick={()=>import('sonner').then(({toast})=>toast('Upload ready',{id:'cancel',toasterId:'api-cancel',duration:30000,cancel:{label:'Cancel upload',onClick:()=>setCancelled(n=>n+1)}}))}>Show upload</button><output>{cancelled}</output><UI.Toaster id="api-cancel" position="top-left"/></>})}`);
  add('toast','api-composable-parts',
    `{use toast::*;let queue=ToastQueue::new();let show=queue.clone();let render=queue.clone();let actions=RwSignal::new(0);(html::button().on(leptos::ev::click,move |_|show.push(Toast {key:"parts".into(),message:"Composed notice".into(),politeness:ToastPoliteness::Polite,expiry:Some(std::time::Duration::from_secs(30))})).child("Show composed notice"),html::output().child(move ||actions.get().to_string()),toast_viewport_part(queue).child(move ||render.toasts().into_iter().map(|notice|toast_root().attr("aria-label",notice.message.clone()).child(toast_content().child((html::div().class("flex min-w-0 flex-1 flex-col gap-1").child((toast_title().child(notice.message),toast_description().child("Caller supplied description"))),toast_action(ToastAction::new("Acknowledge",move ||actions.update(|n|*n+=1)),render.clone(),notice.key.clone()),toast_close(render.clone(),notice.key))))).collect_view()))}`,
    `<UI.ToastProvider>{React.createElement(function Example(){const manager=UI.useToastManager(),[actions,setActions]=React.useState(0);return <><button onClick={()=>manager.add({id:'parts',title:'Composed notice',description:'Caller supplied description',timeout:30000})}>Show composed notice</button><output>{actions}</output><UI.ToastViewport>{manager.toasts.map(t=><UI.Toast key={t.id} toast={t}><UI.ToastContent><div className="flex min-w-0 flex-1 flex-col gap-1"><UI.ToastTitle/><UI.ToastDescription/></div><UI.ToastAction onClick={()=>{setActions(n=>n+1);manager.close(t.id)}}>Acknowledge</UI.ToastAction><UI.ToastClose/></UI.ToastContent></UI.Toast>)}</UI.ToastViewport></>})}</UI.ToastProvider>`);
};
