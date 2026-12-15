use super::icons::ACCORDION_COLLAPSE;
use super::icons::ACCORDION_EXPAND;
use super::icons::icon_with_slot;
use leptos::{html, prelude::*};
pub use leptos_aria_accordion::AccordionMode;
use std::sync::atomic::{AtomicUsize, Ordering};
use tailwind_variants::tv;

tv! {
    pub accordion_style {
        slots: {
            base: "{{accordion.Accordion.AccordionPrimitive1}}",
            item: "{{accordion.AccordionItem.AccordionItemPrimitive1}}",
            header: "{{accordion.AccordionTrigger.AccordionHeaderPrimitive1}}",
            expand_icon: "{{accordion.AccordionTrigger.IconPlaceholder1}}",
            collapse_icon: "{{accordion.AccordionTrigger.IconPlaceholder2}}",
            trigger: "{{accordion.AccordionTrigger.AccordionTriggerPrimitive1}}",
            body: "{{accordion.AccordionContent.div1}}",
            content: "{{accordion.AccordionContent.AccordionContentPrimitive1}}",
        },
    }
}

pub struct AccordionBuilder {
    mode: Signal<AccordionMode>,
    default_open: Vec<String>,
    open: Option<Signal<Vec<String>>>,
    on_change: Option<Callback<Vec<String>>>,
    disabled: Signal<bool>,
    collapsible: bool,
    class: Signal<String>,
}
pub fn accordion() -> AccordionBuilder {
    AccordionBuilder {
        mode: AccordionMode::Single.into(),
        default_open: Vec::new(),
        open: None,
        on_change: None,
        disabled: false.into(),
        collapsible: true,
        class: Signal::default(),
    }
}

#[derive(Clone, Copy)]
struct Group {
    mode: Signal<AccordionMode>,
    open: Signal<Vec<String>>,
    change: Callback<Vec<String>>,
    disabled: Signal<bool>,
    collapsible: bool,
}

#[derive(Clone)]
struct Item {
    trigger_id: String,
    panel_id: String,
    disabled: Signal<bool>,
    expanded: Signal<bool>,
    toggle: Callback<()>,
}

// Builders may receive already-built children via `.child`. Defer context reads
// until those children render inside the intended group/item owner.
fn scoped<V: IntoView + 'static>(render: impl FnOnce() -> V + Send + 'static) -> impl IntoView {
    Unsuspend::new(move || {
        let owner = Owner::new();
        let content = owner.with(render);
        leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
    })
}

impl AccordionBuilder {
    pub fn open(mut self, value: impl Into<Signal<Vec<String>>>) -> Self {
        self.open = Some(value.into());
        self
    }
    pub fn on_change(mut self, change: impl Fn(Vec<String>) + Send + Sync + 'static) -> Self {
        self.on_change = Some(Callback::new(change));
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.disabled = value.into();
        self
    }
    /// Whether an expanded item in single mode can be collapsed. Defaults to true.
    pub fn collapsible(mut self, value: bool) -> Self {
        self.collapsible = value;
        self
    }
    pub fn mode(mut self, value: impl Into<Signal<AccordionMode>>) -> Self {
        self.mode = value.into();
        self
    }
    pub fn default_open(mut self, value: impl Into<Vec<String>>) -> Self {
        self.default_open = value.into();
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.class = value.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        scoped(move || {
            let local = RwSignal::new(self.default_open);
            provide_context(Group {
                mode: self.mode,
                open: self.open.unwrap_or_else(|| local.into()),
                change: Callback::new(move |next: Vec<String>| {
                    if self.open.is_none() {
                        local.set(next.clone());
                    }
                    if let Some(change) = self.on_change {
                        change.run(next);
                    }
                }),
                disabled: self.disabled,
                collapsible: self.collapsible,
            });
            html::div()
                .attr("data-slot", "accordion")
                .attr("data-disabled", move || {
                    self.disabled.get().then_some("true")
                })
                .on(leptos::ev::keydown, move |e| {
                    use leptos::wasm_bindgen::JsCast;
                    let Some(active) = e
                        .target()
                        .and_then(|n| n.dyn_into::<leptos::web_sys::HtmlElement>().ok())
                    else {
                        return;
                    };
                    let Some(group) = active.closest("[data-slot=accordion]").ok().flatten() else {
                        return;
                    };
                    let Ok(nodes) =
                        group.query_selector_all("[data-slot=accordion-trigger]:not(:disabled)")
                    else {
                        return;
                    };
                    let buttons: Vec<_> = (0..nodes.length())
                        .filter_map(|i| {
                            nodes
                                .item(i)?
                                .dyn_into::<leptos::web_sys::HtmlElement>()
                                .ok()
                        })
                        .filter(|button| {
                            button
                                .closest("[data-slot=accordion]")
                                .ok()
                                .flatten()
                                .as_ref()
                                == Some(&group)
                        })
                        .collect();
                    let Some(i) = buttons.iter().position(|b| b == &active) else {
                        return;
                    };
                    let next = match e.key().as_str() {
                        "ArrowDown" => (i + 1) % buttons.len(),
                        "ArrowUp" => (i + buttons.len() - 1) % buttons.len(),
                        "Home" => 0,
                        "End" => buttons.len() - 1,
                        _ => return,
                    };
                    e.prevent_default();
                    e.stop_propagation();
                    let _ = buttons[next].focus();
                })
                .class(move || accordion_style().base().class(self.class.get()).classes())
                .child(children())
        })
    }
}

pub struct AccordionItemBuilder {
    key: String,
    disabled: Signal<bool>,
    class: Signal<String>,
}
pub fn accordion_item(key: impl Into<String>) -> AccordionItemBuilder {
    AccordionItemBuilder {
        key: key.into(),
        disabled: false.into(),
        class: Signal::default(),
    }
}
impl AccordionItemBuilder {
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.disabled = value.into();
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.class = value.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        scoped(move || {
            let group = expect_context::<Group>();
            let disabled = Signal::derive(move || self.disabled.get() || group.disabled.get());
            let key = self.key.clone();
            let expanded = Signal::derive(move || group.open.with(|keys| keys.contains(&key)));
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            provide_context(Item {
                trigger_id: format!("accordion-trigger-{id}"),
                panel_id: format!("accordion-panel-{id}"),
                expanded,
                disabled,
                toggle: Callback::new(move |()| {
                    if disabled.get_untracked() {
                        return;
                    }
                    let mut keys = group.open.get_untracked();
                    if keys.contains(&self.key) {
                        if !group.collapsible && group.mode.get_untracked() == AccordionMode::Single
                        {
                            return;
                        }
                        keys.retain(|k| k != &self.key);
                    } else {
                        if group.mode.get_untracked() == AccordionMode::Single {
                            keys.clear();
                        }
                        keys.push(self.key.clone());
                    }
                    group.change.run(keys);
                }),
            });
            html::div()
                .attr("data-slot", "accordion-item")
                .attr("data-expanded", move || expanded.get().then_some("true"))
                .attr("data-disabled", move || disabled.get().then_some("true"))
                .class(move || accordion_style().item().class(self.class.get()).classes())
                .child(children())
        })
    }
}

pub struct AccordionTriggerBuilder {
    class: Signal<String>,
}
pub fn accordion_trigger() -> AccordionTriggerBuilder {
    AccordionTriggerBuilder {
        class: Signal::default(),
    }
}
impl AccordionTriggerBuilder {
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.class = value.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        scoped(move || {
            let item = expect_context::<Item>();
            let button = html::button()
                .r#type("button")
                .attr("slot", "trigger")
                .attr("data-slot", "accordion-trigger")
                .id(item.trigger_id)
                .attr("aria-controls", item.panel_id)
                .attr("aria-expanded", move || item.expanded.get().to_string())
                .disabled(move || item.disabled.get())
                .class(move || {
                    accordion_style()
                        .trigger()
                        .class(self.class.get())
                        .classes()
                })
                .on(leptos::ev::click, move |_| item.toggle.run(()))
                .child((
                    children(),
                    icon_with_slot(
                        ACCORDION_EXPAND,
                        accordion_style().expand_icon().classes(),
                        "accordion-trigger-icon",
                    ),
                    icon_with_slot(
                        ACCORDION_COLLAPSE,
                        accordion_style().collapse_icon().classes(),
                        "accordion-trigger-icon",
                    ),
                ));
            html::h3()
                .class(accordion_style().header().classes())
                .child(button)
        })
    }
}

pub struct AccordionContentBuilder {
    class: Signal<String>,
}
pub fn accordion_content() -> AccordionContentBuilder {
    AccordionContentBuilder {
        class: Signal::default(),
    }
}
impl AccordionContentBuilder {
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.class = value.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        scoped(move || {
            let item = expect_context::<Item>();
            html::div()
                .attr("data-slot", "accordion-content")
                .id(item.panel_id)
                .attr("role", "group")
                .attr("aria-labelledby", item.trigger_id)
                .attr("aria-hidden", move || (!item.expanded.get()).to_string())
                .attr("hidden", move || {
                    (!item.expanded.get()).then_some("until-found")
                })
                .on(
                    leptos::ev::Custom::<leptos::web_sys::Event>::new("beforematch"),
                    move |_| {
                        if !item.expanded.get_untracked() {
                            item.toggle.run(());
                        }
                    },
                )
                .style(("--disclosure-panel-height", move || {
                    if item.expanded.get() { "auto" } else { "0px" }
                }))
                .class(accordion_style().content().classes())
                .child(
                    html::div()
                        .class(move || accordion_style().body().class(self.class.get()).classes())
                        .child(children()),
                )
        })
    }
}

#[leptos::component]
pub fn Accordion(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] open: Option<Signal<Vec<String>>>,
    #[prop(optional)] on_change: Option<Callback<Vec<String>>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional)] collapsible: Option<bool>,
    #[prop(optional, into)] mode: Option<Signal<AccordionMode>>,
    #[prop(optional, into)] default_open: Option<Vec<String>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = accordion();
    if let Some(open) = open {
        builder = builder.open(open);
    }
    if let Some(on_change) = on_change {
        builder = builder.on_change(move |a| on_change.run(a));
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(collapsible) = collapsible {
        builder = builder.collapsible(collapsible);
    }
    if let Some(mode) = mode {
        builder = builder.mode(mode);
    }
    if let Some(default_open) = default_open {
        builder = builder.default_open(default_open);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn AccordionItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = accordion_item(key);
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn AccordionTrigger(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = accordion_trigger();
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn AccordionContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = accordion_content();
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}
