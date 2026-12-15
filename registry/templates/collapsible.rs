use leptos::{html, prelude::*};
use std::sync::atomic::{AtomicUsize, Ordering};
use tailwind_variants::tv;

tv! {
    pub collapsible_style {
        slots: {
            base: "{{collapsible.Collapsible.CollapsiblePrimitive1}}",
            trigger: "{{collapsible.CollapsibleTrigger.CollapsibleTriggerPrimitive1}}",
            content: "{{collapsible.CollapsibleContent.CollapsibleContentPrimitive1}}",
        },
    }
}

pub fn collapsible(label: impl Into<String>, content: impl IntoView + 'static) -> impl IntoView {
    auto_disclosure().parts(label.into(), content)
}

pub(super) fn auto_disclosure() -> DisclosureBuilder {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    disclosure(format!("collapsible-{id}"))
}

/// A disclosure with stable trigger/panel IDs for server rendering and hydration.
pub fn disclosure(id: impl Into<String>) -> DisclosureBuilder {
    DisclosureBuilder {
        id: id.into(),
        expanded: false,
        disabled: false.into(),
        controlled: None,
        on_change: None,
        keep_mounted: true,
    }
}

pub struct DisclosureBuilder {
    id: String,
    expanded: bool,
    disabled: Signal<bool>,
    controlled: Option<Signal<bool>>,
    on_change: Option<Callback<bool>>,
    keep_mounted: bool,
}

impl DisclosureBuilder {
    pub fn expanded(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.controlled = Some(value.into());
        self
    }
    pub fn on_expanded_change(mut self, change: impl Fn(bool) + Send + Sync + 'static) -> Self {
        self.on_change = Some(Callback::new(change));
        self
    }
    /// Mounting policy for factory-based content built with `.children(...)`
    /// or `.parts_with(...)`. Defaults to true. The one-shot `.parts(...)`
    /// shortcut always retains its content and rejects `keep_mounted(false)`.
    pub fn keep_mounted(mut self, value: bool) -> Self {
        self.keep_mounted = value;
        self
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        disclosure_scope(move || {
            let state = self.state();
            provide_context(state);
            html::div()
                .attr("data-slot", "collapsible")
                .attr("data-expanded", move || {
                    state.expanded.get().then_some("true")
                })
                .attr("data-disabled", move || {
                    state.disabled.get().then_some("true")
                })
                .class(collapsible_style().base().classes())
                .child(children())
        })
    }
    fn state(self) -> DisclosureContext {
        let local = RwSignal::new(self.expanded);
        let expanded = self.controlled.unwrap_or_else(|| local.into());
        DisclosureContext {
            id: StoredValue::new(self.id),
            expanded,
            disabled: self.disabled,
            keep_mounted: self.keep_mounted,
            change: Callback::new(move |next| {
                if self.disabled.get_untracked() || next == expanded.get_untracked() {
                    return;
                }
                if self.controlled.is_none() {
                    local.set(next);
                }
                if let Some(change) = self.on_change {
                    change.run(next);
                }
            }),
        }
    }
    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.disabled = value.into();
        self
    }
    /// Builds a one-shot trigger and panel, retaining the panel while hidden.
    ///
    /// # Panics
    /// Panics if `keep_mounted(false)` was requested. Use `parts_with` or
    /// composable factory-based content when the panel should unmount.
    pub fn parts(self, trigger: impl IntoView, content: impl IntoView) -> impl IntoView {
        assert!(
            self.keep_mounted,
            "one-shot disclosure parts always keep content; use parts_with or composable children to unmount"
        );
        let styles = collapsible_style();
        self.styled_parts(
            trigger,
            content,
            [
                ("collapsible", styles.base().classes()),
                ("collapsible-trigger", styles.trigger().classes()),
                ("collapsible-content", styles.content().classes()),
            ],
        )
    }
    /// Factory-based shortcut that can recreate content after unmounting.
    pub fn parts_with<V: IntoView + 'static>(
        self,
        trigger: impl IntoView + 'static,
        content: impl Fn() -> V + Send + 'static,
    ) -> impl IntoView {
        self.children(move || {
            (
                disclosure_trigger().child(trigger),
                disclosure_content().children(content),
            )
        })
    }
    pub(super) fn styled_parts(
        self,
        trigger: impl IntoView,
        content: impl IntoView,
        [
            (root_slot, root_class),
            (trigger_slot, trigger_class),
            (panel_slot, panel_class),
        ]: [(&'static str, String); 3],
    ) -> impl IntoView {
        let state = self.state();
        let expanded = state.expanded;
        let trigger_id = state.id.with_value(|id| format!("{id}-trigger"));
        let panel_id = state.id.with_value(|id| format!("{id}-panel"));
        html::div()
            .attr("data-slot", root_slot)
            .attr("data-expanded", move || expanded.get().then_some("true"))
            .attr("data-disabled", move || {
                state.disabled.get().then_some("true")
            })
            .class(root_class)
            .child((
                html::button()
                    .attr("data-slot", trigger_slot)
                    .attr("slot", "trigger")
                    .r#type("button")
                    .id(trigger_id.clone())
                    .attr("aria-controls", panel_id.clone())
                    .attr("aria-expanded", move || expanded.get().to_string())
                    .disabled(move || state.disabled.get())
                    .class(trigger_class)
                    .on(leptos::ev::click, move |_| {
                        state.change.run(!expanded.get_untracked());
                    })
                    .child(trigger),
                html::div()
                    .attr("data-slot", panel_slot)
                    .id(panel_id)
                    .attr("role", "group")
                    .attr("aria-labelledby", trigger_id)
                    .attr("aria-hidden", move || (!expanded.get()).to_string())
                    .attr("hidden", move || (!expanded.get()).then_some("until-found"))
                    .on(
                        leptos::ev::Custom::<leptos::web_sys::Event>::new("beforematch"),
                        move |_| state.change.run(true),
                    )
                    .style(("--disclosure-panel-height", move || {
                        if expanded.get() { "auto" } else { "0px" }
                    }))
                    .style(("--disclosure-panel-width", move || {
                        if expanded.get() { "auto" } else { "0px" }
                    }))
                    .class(panel_class)
                    .child(content),
            ))
    }
}

#[derive(Clone, Copy)]
struct DisclosureContext {
    id: StoredValue<String>,
    expanded: Signal<bool>,
    disabled: Signal<bool>,
    keep_mounted: bool,
    change: Callback<bool>,
}

fn disclosure_scope<V: IntoView + 'static>(
    render: impl FnOnce() -> V + Send + 'static,
) -> impl IntoView {
    Unsuspend::new(move || {
        let owner = Owner::new();
        let view = owner.with(render);
        leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
    })
}

pub struct DisclosureTrigger;
pub fn disclosure_trigger() -> DisclosureTrigger {
    DisclosureTrigger
}
impl DisclosureTrigger {
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        disclosure_scope(move || {
            let state = expect_context::<DisclosureContext>();
            html::button()
                .r#type("button")
                .attr("data-slot", "collapsible-trigger")
                .attr("slot", "trigger")
                .id(state.id.with_value(|id| format!("{id}-trigger")))
                .attr(
                    "aria-controls",
                    state.id.with_value(|id| format!("{id}-panel")),
                )
                .attr("aria-expanded", move || state.expanded.get().to_string())
                .disabled(move || state.disabled.get())
                .class(collapsible_style().trigger().classes())
                .on(leptos::ev::click, move |_| {
                    state.change.run(!state.expanded.get_untracked())
                })
                .child(child)
        })
    }
}

pub struct DisclosureContent;
pub fn disclosure_content() -> DisclosureContent {
    DisclosureContent
}
impl DisclosureContent {
    pub fn child(self, child: impl IntoView + Clone + 'static) -> impl IntoView {
        self.children(move || child.clone())
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl Fn() -> V + Send + 'static,
    ) -> impl IntoView {
        disclosure_scope(move || {
            let state = expect_context::<DisclosureContext>();
            html::div()
                .attr("data-slot", "collapsible-content")
                .id(state.id.with_value(|id| format!("{id}-panel")))
                .attr("role", "group")
                .attr(
                    "aria-labelledby",
                    state.id.with_value(|id| format!("{id}-trigger")),
                )
                .attr("aria-hidden", move || (!state.expanded.get()).to_string())
                .attr("hidden", move || {
                    (!state.expanded.get()).then_some("until-found")
                })
                .style(("--disclosure-panel-height", move || {
                    if state.expanded.get() { "auto" } else { "0px" }
                }))
                .style(("--disclosure-panel-width", move || {
                    if state.expanded.get() { "auto" } else { "0px" }
                }))
                .on(
                    leptos::ev::Custom::<leptos::web_sys::Event>::new("beforematch"),
                    move |_| state.change.run(true),
                )
                .class(collapsible_style().content().classes())
                .child(move || (state.keep_mounted || state.expanded.get()).then(&children))
        })
    }
}

#[leptos::component]
pub fn CollapsibleWithLabel(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] label: String,
) -> impl IntoView {
    collapsible(label, children.map(|children| children()))
}

#[leptos::component]
pub fn Collapsible(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] id: String,
    #[prop(optional, into)] expanded: Option<Signal<bool>>,
    #[prop(optional)] on_expanded_change: Option<Callback<bool>>,
    #[prop(optional)] keep_mounted: Option<bool>,
    #[prop(optional)] default_expanded: Option<bool>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
) -> impl IntoView {
    let mut builder = disclosure(id);
    if let Some(expanded) = expanded {
        builder = builder.expanded(expanded);
    }
    if let Some(on_expanded_change) = on_expanded_change {
        builder = builder.on_expanded_change(move |a| on_expanded_change.run(a));
    }
    if let Some(keep_mounted) = keep_mounted {
        builder = builder.keep_mounted(keep_mounted);
    }
    if let Some(default_expanded) = default_expanded {
        builder = builder.default_expanded(default_expanded);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn CollapsibleTrigger(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    disclosure_trigger().child(children.map(|children| children()))
}

#[leptos::component]
pub fn CollapsibleContent(#[prop(optional)] children: Option<ChildrenFn>) -> impl IntoView {
    disclosure_content().children(move || children.as_ref().map(|children| children()))
}
