use leptos::{ev, html, prelude::*, wasm_bindgen::JsCast};
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};
use tailwind_variants::tv;

tv! {
    pub hover_card_style {
        slots: {
            base: "{{hover-card.HoverCard.PopoverPrimitive1}} absolute top-[round(down,anchor(bottom),1px)] left-[clamp(12px,calc(anchor(left)_+_var(--preview-offset)),calc(100%_-_var(--preview-width)_-_12px))] [position-try-fallbacks:flip-block] my-1",
        },
    }
}

pub struct HoverCardBuilder {
    label: String,
    trigger: Children,
}
pub fn hover_card(label: impl Into<String>, trigger: impl IntoView + 'static) -> HoverCardBuilder {
    HoverCardBuilder {
        label: label.into(),
        trigger: Children::to_children(move || trigger),
    }
}
impl HoverCardBuilder {
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let id = format!("preview-{}", ID.fetch_add(1, Ordering::Relaxed));
        let anchor = format!("--{id}");
        let root = NodeRef::<html::Div>::new();
        let panel = NodeRef::<html::Div>::new();
        let open = RwSignal::new(false);
        let pending = RwSignal::new(0u64);
        let cancel = move || pending.update(|token| *token += 1);
        let dismiss = move || {
            cancel();
            open.set(false);
        };
        super::preview_portal::preview_portal(root, panel, open, dismiss);
        Effect::new(move |_| {
            use leptos::{wasm_bindgen::closure::Closure, web_sys::ResizeObserver};
            if !open.get() {
                return;
            }
            let Some(trigger) = root.get().and_then(|el| el.first_element_child()) else {
                return;
            };
            let Some(panel) = panel.get() else { return };
            // React Aria centers the trigger's fractional DOM width over the
            // panel's untransformed offsetWidth. CSS anchors track movement;
            // these two lengths only change when the boxes resize.
            let measure = {
                let trigger = trigger.clone();
                let panel = panel.clone();
                move || {
                    let width = panel.offset_width();
                    let offset =
                        (trigger.get_bounding_client_rect().width() - f64::from(width)) / 2.0;
                    let style = leptos::web_sys::HtmlElement::style(&panel);
                    let _ = style.set_property("--preview-offset", &format!("{offset}px"));
                    let _ = style.set_property("--preview-width", &format!("{width}px"));
                }
            };
            measure();
            let callback = Closure::wrap(Box::new(measure) as Box<dyn FnMut()>);
            if let Ok(observer) = ResizeObserver::new(callback.as_ref().unchecked_ref()) {
                observer.observe(&trigger);
                observer.observe(&panel);
                let observer = StoredValue::new_local((observer, callback));
                on_cleanup(move || observer.with_value(|(o, _)| o.disconnect()));
            }
        });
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
                Duration::from_millis(if show { 600 } else { 200 }),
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
