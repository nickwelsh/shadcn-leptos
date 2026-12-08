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
    }
}

pub struct DisclosureBuilder {
    id: String,
    expanded: bool,
    disabled: Signal<bool>,
}

impl DisclosureBuilder {
    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.disabled = value.into();
        self
    }
    pub fn parts(self, trigger: impl IntoView, content: impl IntoView) -> impl IntoView {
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
        let expanded = RwSignal::new(self.expanded);
        let trigger_id = format!("{}-trigger", self.id);
        let panel_id = format!("{}-panel", self.id);
        html::div()
            .attr("data-slot", root_slot)
            .attr("data-expanded", move || expanded.get().then_some("true"))
            .attr("data-disabled", move || {
                self.disabled.get().then_some("true")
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
                    .disabled(move || self.disabled.get())
                    .class(trigger_class)
                    .on(leptos::ev::click, move |_| {
                        if !self.disabled.get_untracked() {
                            expanded.update(|open| *open = !*open);
                        }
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
                        move |_| expanded.set(true),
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
