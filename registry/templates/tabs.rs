use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub tabs_style {
        slots: {
            list: "{{tabs.TabsList.TabListPrimitive1}}",
            base: "{{tabs.Tabs.TabsPrimitive1}}",
            trigger: "{{tabs.TabsTrigger.TabPrimitive1}}",
            content: "{{tabs.TabsContent.TabPanelPrimitive1}}",
        },
        variants: {
            variant: {
                Default => { list: "{{tabs.tabsListVariants.variant.default}}" },
                Line => { list: "{{tabs.tabsListVariants.variant.line}}" },
            },
            orientation: {
                Horizontal => { base: "" },
                Vertical => { base: "" },
            },
        },
        defaults: { variant: Default, orientation: Horizontal },
    }
}

pub use tabs_style::{Orientation as TabsOrientation, Variant as TabsVariant};

pub struct TabBuilder {
    key: String,
    label: String,
    disabled: Signal<bool>,
}
pub struct TabItem {
    tab: TabBuilder,
    content: Box<dyn Fn() -> AnyView + Send>,
}
pub fn tab(key: impl Into<String>, label: impl Into<String>) -> TabBuilder {
    TabBuilder {
        key: key.into(),
        label: label.into(),
        disabled: false.into(),
    }
}
impl TabBuilder {
    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }
    pub fn child(self, child: impl IntoView + Clone + 'static) -> TabItem {
        self.children(move || child.clone())
    }
    pub fn children<V: IntoView + 'static>(
        self,
        child: impl Fn() -> V + Send + 'static,
    ) -> TabItem {
        TabItem {
            tab: self,
            content: Box::new(move || child().into_any()),
        }
    }
}

pub struct TabsBuilder {
    id: String,
    label: String,
    initial: Option<String>,
    value: Option<Signal<Option<String>>>,
    on_change: Option<Callback<Option<String>>>,
    variant: TabsVariant,
    orientation: TabsOrientation,
    manual: bool,
    keep_mounted: bool,
}
pub fn tabs(id: impl Into<String>, label: impl Into<String>) -> TabsBuilder {
    TabsBuilder {
        id: id.into(),
        label: label.into(),
        initial: None,
        value: None,
        on_change: None,
        variant: TabsVariant::Default,
        orientation: TabsOrientation::Horizontal,
        manual: false,
        keep_mounted: false,
    }
}
impl TabsBuilder {
    pub fn default_value(mut self, key: impl Into<String>) -> Self {
        self.initial = Some(key.into());
        self
    }
    pub fn value(mut self, value: impl Into<Signal<Option<String>>>) -> Self {
        self.value = Some(value.into());
        self
    }
    pub fn on_change(mut self, change: impl Fn(Option<String>) + Send + Sync + 'static) -> Self {
        self.on_change = Some(Callback::new(change));
        self
    }
    pub fn manual_activation(mut self, manual: bool) -> Self {
        self.manual = manual;
        self
    }
    pub fn keep_mounted(mut self, keep: bool) -> Self {
        self.keep_mounted = keep;
        self
    }
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn orientation(mut self, orientation: TabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }
    pub fn items(self, items: impl IntoIterator<Item = TabItem>) -> impl IntoView {
        let items: Vec<_> = items.into_iter().collect();
        self.children(move || {
            let (triggers, panels): (Vec<_>, Vec<_>) = items
                .into_iter()
                .map(|item| {
                    (
                        tabs_trigger(item.tab.key.clone())
                            .disabled(item.tab.disabled)
                            .child(item.tab.label),
                        tabs_content(item.tab.key).children(item.content),
                    )
                })
                .unzip();
            (tabs_list().child(triggers), panels)
        })
    }
    /// Build a root with independently placed lists, rich triggers and panels.
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        scoped(move || {
            let local = RwSignal::new(self.initial);
            let selected = self.value.unwrap_or_else(|| local.into());
            let context = TabsContext {
                id: StoredValue::new(self.id.clone()),
                label: StoredValue::new(self.label),
                selected,
                local: self.value.is_none().then_some(local),
                change: Callback::new(move |next: Option<String>| {
                    if selected.get_untracked() == next {
                        return;
                    }
                    if self.value.is_none() {
                        local.set(next.clone());
                    }
                    if let Some(change) = self.on_change {
                        change.run(next);
                    }
                }),
                entries: RwSignal::new(Vec::new()),
                focus: RwSignal::new(None),
                variant: self.variant,
                orientation: self.orientation,
                manual: self.manual,
                keep_mounted: self.keep_mounted,
            };
            provide_context(context);
            html::div()
                .id(self.id)
                .attr("data-slot", "tabs")
                .attr("data-orientation", self.orientation.as_str())
                .class(tabs_style().base().classes())
                .child(children())
        })
    }
}

#[derive(Clone, Copy)]
struct TabsContext {
    id: StoredValue<String>,
    label: StoredValue<String>,
    selected: Signal<Option<String>>,
    local: Option<RwSignal<Option<String>>>,
    change: Callback<Option<String>>,
    entries: RwSignal<Vec<(String, Signal<bool>)>>,
    focus: RwSignal<Option<String>>,
    variant: TabsVariant,
    orientation: TabsOrientation,
    manual: bool,
    keep_mounted: bool,
}
impl TabsContext {
    fn tab_id(self, key: &str) -> String {
        self.id
            .with_value(|id| format!("leptos-aria-tab-{id}-{key}"))
    }
    fn panel_id(self, key: &str) -> String {
        self.id
            .with_value(|id| format!("leptos-aria-tab-panel-{id}-{key}"))
    }
}
fn scoped<V: IntoView + 'static>(render: impl FnOnce() -> V + Send + 'static) -> impl IntoView {
    Unsuspend::new(move || {
        let owner = Owner::new();
        let view = owner.with(render);
        leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
    })
}

pub struct TabsList {}
pub fn tabs_list() -> TabsList {
    TabsList {}
}
impl TabsList {
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        scoped(move || {
            let context = expect_context::<TabsContext>();
            html::div()
                .role("tablist")
                .aria_label(context.label.get_value())
                .aria_orientation(context.orientation.as_str())
                .attr("data-slot", "tabs-list")
                .attr("data-orientation", context.orientation.as_str())
                .attr("data-variant", context.variant.as_str())
                .class(tabs_style().variant(context.variant).list().classes())
                .on(leptos::ev::keydown, move |e| {
                    use leptos::wasm_bindgen::JsCast;
                    let Some(active) = e
                        .target()
                        .and_then(|n| n.dyn_into::<leptos::web_sys::HtmlElement>().ok())
                    else {
                        return;
                    };
                    let keys: Vec<_> = context.entries.with_untracked(|entries| {
                        entries
                            .iter()
                            .filter(|(_, disabled)| !disabled.get_untracked())
                            .map(|(key, _)| key.clone())
                            .collect()
                    });
                    let Some(i) = keys
                        .iter()
                        .position(|key| context.tab_id(key) == active.id())
                    else {
                        return;
                    };
                    let vertical = context.orientation == TabsOrientation::Vertical;
                    let rtl = active.matches(":dir(rtl)").unwrap_or(false);
                    let next = match e.key().as_str() {
                        "Home" => 0,
                        "End" => keys.len() - 1,
                        "ArrowDown" if vertical => (i + 1) % keys.len(),
                        "ArrowUp" if vertical => (i + keys.len() - 1) % keys.len(),
                        "ArrowRight" | "ArrowLeft" if !vertical => {
                            if (e.key() == "ArrowRight") != rtl {
                                (i + 1) % keys.len()
                            } else {
                                (i + keys.len() - 1) % keys.len()
                            }
                        }
                        _ => return,
                    };
                    e.prevent_default();
                    e.stop_propagation();
                    let key = keys[next].clone();
                    context.focus.set(Some(key.clone()));
                    if !context.manual {
                        context.change.run(Some(key.clone()));
                    }
                    if let Some(tab) = document()
                        .get_element_by_id(&context.tab_id(&key))
                        .and_then(|n| n.dyn_into::<leptos::web_sys::HtmlElement>().ok())
                    {
                        let _ = tab.focus();
                    }
                })
                .child(child)
        })
    }
}

pub struct TabsTrigger {
    key: String,
    disabled: Signal<bool>,
}
pub fn tabs_trigger(key: impl Into<String>) -> TabsTrigger {
    TabsTrigger {
        key: key.into(),
        disabled: false.into(),
    }
}
impl TabsTrigger {
    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        scoped(move || {
            let context = expect_context::<TabsContext>();
            context
                .entries
                .update(|entries| entries.push((self.key.clone(), self.disabled)));
            if let Some(local) = context.local {
                if local.get_untracked().is_none() && !self.disabled.get_untracked() {
                    local.set(Some(self.key.clone()));
                }
            }
            let key = StoredValue::new(self.key);
            let selected = move || {
                context
                    .selected
                    .with(|selected| selected.as_ref() == Some(&key.get_value()))
            };
            let focused = RwSignal::new(false);
            html::button()
                .r#type("button")
                .role("tab")
                .id(context.tab_id(&key.get_value()))
                .aria_controls(context.panel_id(&key.get_value()))
                .aria_selected(move || selected().to_string())
                .aria_disabled(move || self.disabled.get().to_string())
                .disabled(move || self.disabled.get())
                .attr("data-slot", "tabs-trigger")
                .attr("data-selected", move || selected().then_some("true"))
                .attr("data-disabled", move || {
                    self.disabled.get().then_some("true")
                })
                .attr("data-focused", move || focused.get().to_string())
                .tabindex(move || {
                    if !self.disabled.get()
                        && context
                            .focus
                            .get()
                            .or_else(|| context.selected.get())
                            .as_ref()
                            == Some(&key.get_value())
                    {
                        0
                    } else {
                        -1
                    }
                })
                .class(tabs_style().trigger().classes())
                .on(leptos::ev::focus, move |_| {
                    focused.set(true);
                    context.focus.set(Some(key.get_value()));
                })
                .on(leptos::ev::blur, move |_| focused.set(false))
                .on(leptos::ev::click, move |_| {
                    if !self.disabled.get_untracked() {
                        context.change.run(Some(key.get_value()));
                        use leptos::wasm_bindgen::JsCast;
                        if let Some(tab) = document()
                            .get_element_by_id(&context.tab_id(&key.get_value()))
                            .and_then(|n| n.dyn_into::<leptos::web_sys::HtmlElement>().ok())
                        {
                            let _ = tab.focus();
                        }
                    }
                })
                .child(child)
        })
    }
}

pub struct TabsContent {
    key: String,
}
pub fn tabs_content(key: impl Into<String>) -> TabsContent {
    TabsContent { key: key.into() }
}
impl TabsContent {
    pub fn child(self, child: impl IntoView + Clone + 'static) -> impl IntoView {
        self.children(move || child.clone())
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl Fn() -> V + Send + 'static,
    ) -> impl IntoView {
        scoped(move || {
            let context = expect_context::<TabsContext>();
            let key = StoredValue::new(self.key);
            let selected = Memo::new(move |_| {
                context
                    .selected
                    .with(|selected| selected.as_ref() == Some(&key.get_value()))
            });
            let render = move || {
                let panel = NodeRef::<html::Div>::new();
                html::div().node_ref(panel).id(context.panel_id(&key.get_value())).role("tabpanel")
                    .aria_labelledby(context.tab_id(&key.get_value()))
                    .attr("data-slot", "tabs-content").attr("hidden", move || (!selected.get()).then_some(""))
                    .tabindex(move || {
                        let has_tabbable = panel.get().is_some_and(|el| el.query_selector(":is(a[href],button,input,select,textarea,[tabindex]):not(:disabled,[tabindex='-1'],[hidden],input[type=hidden])").ok().flatten().is_some());
                        (!has_tabbable).then_some("0")
                    }).class(tabs_style().content().classes()).child(children())
            };
            move || (context.keep_mounted || selected.get()).then(&render)
        })
    }
}

#[leptos::component]
pub fn Tabs(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] id: String,
    #[prop(into)] label: String,
    #[prop(optional, into)] default_value: Option<String>,
    #[prop(optional, into)] value: Option<Signal<Option<String>>>,
    #[prop(optional)] on_change: Option<Callback<Option<String>>>,
    #[prop(optional)] manual_activation: Option<bool>,
    #[prop(optional)] keep_mounted: Option<bool>,
    #[prop(optional)] variant: Option<TabsVariant>,
    #[prop(optional)] orientation: Option<TabsOrientation>,
) -> impl IntoView {
    let mut builder = tabs(id, label);
    if let Some(default_value) = default_value {
        builder = builder.default_value(default_value);
    }
    if let Some(value) = value {
        builder = builder.value(value);
    }
    if let Some(on_change) = on_change {
        builder = builder.on_change(move |a| on_change.run(a));
    }
    if let Some(manual_activation) = manual_activation {
        builder = builder.manual_activation(manual_activation);
    }
    if let Some(keep_mounted) = keep_mounted {
        builder = builder.keep_mounted(keep_mounted);
    }
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(orientation) = orientation {
        builder = builder.orientation(orientation);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn TabsList(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    tabs_list().child(children.map(|children| children()))
}

#[leptos::component]
pub fn TabsTrigger(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
) -> impl IntoView {
    let mut builder = tabs_trigger(key);
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn TabsContent(
    #[prop(optional)] children: Option<ChildrenFn>,
    #[prop(into)] key: String,
) -> impl IntoView {
    tabs_content(key).children(move || children.as_ref().map(|children| children()))
}
