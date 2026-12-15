use leptos::{ev, html, prelude::*, wasm_bindgen::JsCast};
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};
use tailwind_variants::tv;

tv! {
    pub tooltip_style {
        slots: {
            base: "{{tooltip.Tooltip.TooltipPrimitive1}} group/tooltip absolute w-max max-w-[min(var(--container-xs),100%_-_24px)] bottom-[round(down,anchor(top),1px)] left-[clamp(12px,anchor(center)_-_var(--preview-width)/2,100%_-_var(--preview-width)_-_12px)] [position-try-fallbacks:flip-block] data-[placement=bottom]:[--arrow-offset:2px] data-[placement=bottom]:[--tooltip-arrow-top:0px] my-1",
            arrow: "{{tooltip.Tooltip.OverlayArrow1}} pointer-events-none absolute left-[clamp(--spacing(1.25),var(--preview-anchor-x),var(--preview-width)_-_--spacing(1.25))] top-full group-data-[placement=bottom]/tooltip:top-0",
        },
    }
}

pub struct TooltipBuilder {
    label: String,
    class: Signal<String>,
    open: Option<RwSignal<bool>>,
    open_delay: u64,
    close_delay: u64,
    timing: Option<TooltipTiming>,
    content: Option<Children>,
    placement: Option<super::preview_portal::PopupPlacement>,
    portal_target: Option<String>,
    anchor: Option<String>,
}

/// Share this value between sibling tooltips to skip the initial delay while
/// moving through a toolbar. Scope it per application/toolbar, not globally.
#[derive(Clone, Copy)]
pub struct TooltipTiming {
    until: RwSignal<f64>,
    skip_delay: u64,
    active: RwSignal<Option<RwSignal<bool>>>,
}
pub fn tooltip_timing(skip_delay: u64) -> TooltipTiming {
    TooltipTiming {
        until: RwSignal::new(0.0),
        skip_delay,
        active: RwSignal::new(None),
    }
}
pub fn tooltip(label: impl Into<String>) -> TooltipBuilder {
    TooltipBuilder {
        label: label.into(),
        class: Signal::default(),
        open: None,
        open_delay: 0,
        close_delay: 500,
        timing: None,
        content: None,
        placement: None,
        portal_target: None,
        anchor: None,
    }
}
impl TooltipBuilder {
    pub fn anchor(mut self, selector: impl Into<String>) -> Self {
        self.anchor = Some(selector.into());
        self.placement
            .get_or_insert(super::preview_portal::PopupPlacement {
                side: super::preview_portal::PopupSide::Top,
                ..Default::default()
            });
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
    pub fn timing(mut self, timing: TooltipTiming) -> Self {
        self.timing = Some(timing);
        self
    }
    pub fn content(mut self, content: impl IntoView + 'static) -> Self {
        self.content = Some(Children::to_children(move || content));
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
        let open = self.open.unwrap_or_else(|| RwSignal::new(false));
        let focused = RwSignal::new(false);
        let pending = RwSignal::new(0u64);
        let pointer_modality = StoredValue::new(false);
        Effect::new(move |_| {
            use leptos::wasm_bindgen::closure::Closure;
            let pointer = Closure::<dyn Fn(ev::PointerEvent)>::new(move |_| {
                pointer_modality.set_value(true);
            });
            let keyboard = Closure::<dyn Fn(ev::KeyboardEvent)>::new(move |event: ev::KeyboardEvent| {
                if !event.ctrl_key()
                    && !event.meta_key()
                    && !event.alt_key()
                    && !matches!(event.key().as_str(), "Control" | "Shift" | "Meta")
                {
                    pointer_modality.set_value(false);
                }
            });
            let document = document();
            for event in ["pointermove", "pointerdown", "pointerup"] {
                let _ = document.add_event_listener_with_callback_and_bool(
                    event,
                    pointer.as_ref().unchecked_ref(),
                    true,
                );
            }
            let _ = document.add_event_listener_with_callback_and_bool(
                "keydown",
                keyboard.as_ref().unchecked_ref(),
                true,
            );
            let listeners = StoredValue::new_local((document, pointer, keyboard));
            on_cleanup(move || {
                listeners.with_value(|(document, pointer, keyboard)| {
                    for event in ["pointermove", "pointerdown", "pointerup"] {
                        let _ = document.remove_event_listener_with_callback_and_bool(
                            event,
                            pointer.as_ref().unchecked_ref(),
                            true,
                        );
                    }
                    let _ = document.remove_event_listener_with_callback_and_bool(
                        "keydown",
                        keyboard.as_ref().unchecked_ref(),
                        true,
                    );
                });
            });
        });
        let root = NodeRef::<html::Div>::new();
        let tip = NodeRef::<html::Div>::new();
        let id = format!("tooltip-{}", ID.fetch_add(1, Ordering::Relaxed));
        let anchor = format!("--{id}");
        let cancel = move || pending.update(|token| *token += 1);
        Effect::new(move |_| {
            let _ = open.get();
            cancel();
        });
        let timing = self.timing;
        Effect::new(move |_| {
            if open.get() {
                if let Some(timing) = timing {
                    if let Some(previous) = timing
                        .active
                        .get_untracked()
                        .filter(|previous| *previous != open)
                    {
                        previous.try_set(false);
                    }
                    timing.active.set(Some(open));
                    timing.until.set(f64::INFINITY);
                }
            } else if let Some(timing) = timing {
                if timing.active.get_untracked() == Some(open) {
                    timing.active.set(None);
                    timing
                        .until
                        .set(leptos::web_sys::js_sys::Date::now() + timing.skip_delay as f64);
                }
            }
        });
        let dismiss = move || {
            cancel();
            open.set(false);
        };
        super::preview_portal::preview_portal_with_anchor(
            root,
            tip,
            open,
            dismiss,
            self.placement,
            self.portal_target,
            self.anchor,
        );
        let show = move || {
            cancel();
            let token = pending.get_untracked();
            let delay = if timing.is_some_and(|timing| {
                timing.until.get_untracked() > leptos::web_sys::js_sys::Date::now()
            }) {
                0
            } else {
                self.open_delay
            };
            if delay == 0 {
                open.set(true);
            } else {
                set_timeout(
                    move || {
                        if pending.try_get_untracked() == Some(token) {
                            open.set(true);
                        }
                    },
                    Duration::from_millis(delay),
                );
            }
        };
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
                // Layout can uncover the trigger after keyboard dismissal.
                // Only real pointer input should reopen a hover tooltip.
                if e.pointer_type() != "touch" && pointer_modality.get_value() {
                    show();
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
                    Duration::from_millis(self.close_delay),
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
                self.content.map(|content| content()).unwrap_or_else(|| self.label.into_any()),
                html::div()
                    .aria_hidden("true")
                    .class(tooltip_style().arrow().classes())
                    .style(
                        "rotate:0deg;translate:0 0;left:var(--popup-arrow-left,clamp(calc(var(--spacing)*1.25),var(--preview-anchor-x),calc(var(--preview-width) - var(--spacing)*1.25)));top:var(--popup-arrow-top,var(--tooltip-arrow-top,100%));transform:var(--popup-arrow-transform,translate(-50%,calc(-50% + var(--arrow-offset,-2px))) rotate(45deg))",
                    ),
            ));
        html::div()
            .node_ref(root)
            .class("contents")
            .child((trigger, bubble))
    }
}

#[leptos::component]
pub fn Tooltip(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] label: String,
    #[prop(optional, into)] anchor: Option<String>,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(optional)] open_delay: Option<u64>,
    #[prop(optional)] close_delay: Option<u64>,
    #[prop(optional)] timing: Option<TooltipTiming>,
    #[prop(optional)] content: Option<AnyView>,
    #[prop(optional)] placement: Option<super::preview_portal::PopupPlacement>,
    #[prop(optional, into)] portal_target: Option<String>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = tooltip(label);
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
    if let Some(timing) = timing {
        builder = builder.timing(timing);
    }
    if let Some(content) = content {
        builder = builder.content(content);
    }
    if let Some(placement) = placement {
        builder = builder.placement(placement);
    }
    if let Some(portal_target) = portal_target {
        builder = builder.portal_target(portal_target);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}
