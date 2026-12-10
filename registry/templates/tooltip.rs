use leptos::{ev, html, prelude::*, wasm_bindgen::JsCast};
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};
use tailwind_variants::tv;

tv! {
    pub tooltip_style {
        slots: {
            base: "{{tooltip.Tooltip.TooltipPrimitive1}} group/tooltip absolute w-max max-w-[min(var(--container-xs),100%_-_24px)] bottom-[round(down,anchor(top),1px)] left-[clamp(12px,anchor(center)_-_var(--preview-width)/2,100%_-_var(--preview-width)_-_12px)] [position-try-fallbacks:flip-block] data-[placement=bottom]:[--arrow-offset:2px] my-1",
            arrow: "{{tooltip.Tooltip.OverlayArrow1}} pointer-events-none absolute left-[clamp(--spacing(1.25),var(--preview-anchor-x),var(--preview-width)_-_--spacing(1.25))] top-full group-data-[placement=bottom]/tooltip:top-0",
        },
    }
}

pub struct TooltipBuilder {
    label: String,
    class: Signal<String>,
}
pub fn tooltip(label: impl Into<String>) -> TooltipBuilder {
    TooltipBuilder {
        label: label.into(),
        class: Signal::default(),
    }
}
impl TooltipBuilder {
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
        static ID: AtomicUsize = AtomicUsize::new(0);
        let open = RwSignal::new(false);
        let focused = RwSignal::new(false);
        let pending = RwSignal::new(0u64);
        let root = NodeRef::<html::Div>::new();
        let tip = NodeRef::<html::Div>::new();
        let id = format!("tooltip-{}", ID.fetch_add(1, Ordering::Relaxed));
        let anchor = format!("--{id}");
        let cancel = move || pending.update(|token| *token += 1);
        let dismiss = move || {
            cancel();
            open.set(false);
        };
        super::preview_portal::preview_portal(root, tip, open, dismiss);
        let trigger = children()
            .into_any()
            .add_any_attr(leptos::tachys::html::style::style((
                "anchor-name",
                anchor.clone(),
            )))
            .add_any_attr(leptos::attr::aria_describedby(move || {
                open.get().then(|| tip.get().map(|el| el.id())).flatten()
            }))
            .add_any_attr(ev::on(ev::pointerenter, move |e| {
                if e.pointer_type() != "touch" {
                    cancel();
                    open.set(true);
                }
            }))
            .add_any_attr(ev::on(ev::pointerleave, move |_| {
                cancel();
                let token = pending.get_untracked();
                set_timeout(
                    move || {
                        if pending.try_get_untracked() == Some(token) && !focused.get_untracked() {
                            open.set(false);
                        }
                    },
                    Duration::from_millis(500),
                );
            }))
            .add_any_attr(ev::on(ev::focus, move |e| {
                if e.target()
                    .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
                    .is_some_and(|el| el.matches(":focus-visible").unwrap_or(false))
                {
                    cancel();
                    focused.set(true);
                    open.set(true);
                }
            }))
            .add_any_attr(ev::on(ev::blur, move |_| {
                focused.set(false);
                dismiss();
            }))
            .add_any_attr(ev::on(ev::pointerdown, move |_| dismiss()));
        let bubble = html::div()
            .node_ref(tip)
            .id(id)
            .style(("position-anchor", anchor))
            .role("tooltip")
            .hidden(move || !open.get())
            .attr("data-slot", "tooltip-content")
            .attr("data-placement", "top")
            .class(move || tooltip_style().base().class(self.class.get()).classes())
            .child((
                self.label,
                html::div()
                    .aria_hidden("true")
                    .class(tooltip_style().arrow().classes())
                    .style(
                        "rotate:0deg;translate:0 0;transform:translate(-50%,calc(-50% + var(--arrow-offset,-2px))) rotate(45deg)",
                    ),
            ));
        html::div()
            .node_ref(root)
            .class("contents")
            .child((trigger, bubble))
    }
}
