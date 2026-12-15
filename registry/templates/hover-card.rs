use leptos::{ev, html, prelude::*, wasm_bindgen::JsCast};
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};
use tailwind_variants::tv;

tv! {
    pub hover_card_style {
        slots: {
            base: "{{hover-card.HoverCard.PopoverPrimitive1}} absolute top-[round(down,anchor(bottom),1px)] left-[clamp(12px,anchor(center)_-_var(--preview-width)/2,100%_-_var(--preview-width)_-_12px)] [position-try-fallbacks:flip-block] my-1",
        },
    }
}

pub struct HoverCardBuilder {
    label: String,
    trigger: Children,
    open: Option<RwSignal<bool>>,
    open_delay: u64,
    close_delay: u64,
    placement: Option<super::preview_portal::PopupPlacement>,
    portal_target: Option<String>,
    anchor: Option<String>,
}
pub fn hover_card(label: impl Into<String>, trigger: impl IntoView + 'static) -> HoverCardBuilder {
    HoverCardBuilder {
        label: label.into(),
        trigger: Children::to_children(move || trigger),
        open: None,
        open_delay: 600,
        close_delay: 200,
        placement: None,
        portal_target: None,
        anchor: None,
    }
}
impl HoverCardBuilder {
    pub fn anchor(mut self, selector: impl Into<String>) -> Self {
        self.anchor = Some(selector.into());
        self.placement.get_or_insert_with(Default::default);
        self
    }
    pub fn open(mut self, open: RwSignal<bool>) -> Self {
        self.open = Some(open);
        self
    }
    pub fn open_delay(mut self, milliseconds: u64) -> Self {
        self.open_delay = milliseconds;
        self
    }
    pub fn close_delay(mut self, milliseconds: u64) -> Self {
        self.close_delay = milliseconds;
        self
    }
    pub fn placement(mut self, placement: super::preview_portal::PopupPlacement) -> Self {
        self.placement = Some(placement);
        self
    }
    pub fn portal_target(mut self, selector: impl Into<String>) -> Self {
        self.portal_target = Some(selector.into());
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let id = format!("preview-{}", ID.fetch_add(1, Ordering::Relaxed));
        let anchor = format!("--{id}");
        let root = NodeRef::<html::Div>::new();
        let panel = NodeRef::<html::Div>::new();
        let open = self.open.unwrap_or_else(|| RwSignal::new(false));
        let pending = RwSignal::new(0u64);
        let cancel = move || pending.update(|token| *token += 1);
        Effect::new(move |_| {
            let _ = open.get();
            cancel();
        });
        let dismiss = move || {
            cancel();
            open.set(false);
        };
        super::preview_portal::preview_portal_with_anchor(
            root,
            panel,
            open,
            dismiss,
            self.placement,
            self.portal_target,
            self.anchor,
        );
        let schedule = move |show: bool| {
            cancel();
            let token = pending.get_untracked();
            set_timeout(
                move || {
                    if pending.try_get_untracked() == Some(token) {
                        let focused = [root, panel].iter().any(|node| {
                            node.get_untracked().is_some_and(|el| {
                                el.matches(":focus-visible,:has(:focus-visible)")
                                    .unwrap_or(false)
                            })
                        });
                        if show || !focused {
                            open.set(show);
                        }
                    }
                },
                Duration::from_millis(if show {
                    self.open_delay
                } else {
                    self.close_delay
                }),
            );
        };
        let panel_id = move || open.get().then(|| panel.get().map(|el| el.id())).flatten();
        let trigger = (self.trigger)()
            .add_any_attr(leptos::tachys::html::style::style((
                "anchor-name",
                anchor.clone(),
            )))
            .add_any_attr(leptos::attr::aria_haspopup("dialog"))
            .add_any_attr(leptos::attr::aria_expanded(move || open.get().to_string()))
            .add_any_attr(leptos::attr::aria_controls(panel_id))
            .add_any_attr(leptos::attr::aria_describedby(panel_id))
            .add_any_attr(ev::on(ev::pointerenter, move |e| {
                if e.pointer_type() != "touch" {
                    schedule(true);
                }
            }))
            .add_any_attr(ev::on(ev::pointerleave, move |_| schedule(false)))
            .add_any_attr(ev::on(ev::focus, move |e| {
                if e.target()
                    .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
                    .is_some_and(|el| el.matches(":focus-visible").unwrap_or(false))
                {
                    schedule(true);
                }
            }));
        let card = html::div()
            .node_ref(panel)
            .role("dialog")
            .tabindex("-1")
            .id(id)
            .style(("position-anchor", anchor))
            .aria_label(self.label)
            .attr("data-slot", "hover-card-content")
            .attr("data-placement", "bottom")
            .class(hover_card_style().base().classes())
            .hidden(move || !open.get())
            .on(ev::pointerenter, move |_| cancel())
            .on(ev::pointerleave, move |_| schedule(false))
            .on(ev::focusin, move |_| cancel())
            .on(ev::focusout, move |_| schedule(false))
            .child(child);
        html::div()
            .node_ref(root)
            .class("contents")
            .on(ev::focusout, move |_| schedule(false))
            .child((trigger, card))
    }
}

#[leptos::component]
pub fn HoverCard(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] label: String,
    trigger: AnyView,
    #[prop(optional, into)] anchor: Option<String>,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(optional)] open_delay: Option<u64>,
    #[prop(optional)] close_delay: Option<u64>,
    #[prop(optional)] placement: Option<super::preview_portal::PopupPlacement>,
    #[prop(optional, into)] portal_target: Option<String>,
) -> impl IntoView {
    let mut builder = hover_card(label, trigger);
    if let Some(anchor) = anchor {
        builder = builder.anchor(anchor);
    }
    if let Some(open) = open {
        builder = builder.open(open);
    }
    if let Some(open_delay) = open_delay {
        builder = builder.open_delay(open_delay);
    }
    if let Some(close_delay) = close_delay {
        builder = builder.close_delay(close_delay);
    }
    if let Some(placement) = placement {
        builder = builder.placement(placement);
    }
    if let Some(portal_target) = portal_target {
        builder = builder.portal_target(portal_target);
    }
    builder.child(children.map(|children| children()))
}
