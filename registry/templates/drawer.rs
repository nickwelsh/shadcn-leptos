use super::button::{ButtonSize, ButtonType, ButtonVariant, PressEvent, button_style};
use leptos::{
    attr::custom::custom_attribute,
    ev, html,
    prelude::*,
    wasm_bindgen::{JsCast, JsValue},
    web_sys::{self, js_sys},
};
use leptos_aria_button::{Button as AriaButton, ButtonProps as AriaButtonProps};
use std::time::Duration;
use tailwind_variants::tv;

tv! {
    pub drawer_style {
        slots: {
            base: "{{drawer.DrawerContent.DrawerPrimitive_Popup1}} [--drawer-swipe-movement-x:0px] [--drawer-swipe-movement-y:0px] [--drawer-swipe-progress:0] [--nested-drawers:0]",
            overlay: "{{drawer.DrawerOverlay.DrawerPrimitive_Backdrop1}}",
            content: "{{drawer.DrawerContent.DrawerPrimitive_Content1}}",
            handle: "{{drawer.DrawerSwipeHandle.div1}}",
            header: "{{drawer.DrawerHeader.div1}}",
            footer: "{{drawer.DrawerFooter.div1}}",
            title: "{{drawer.DrawerTitle.DrawerPrimitive_Title1}}",
            description: "{{drawer.DrawerDescription.DrawerPrimitive_Description1}}",
        },
        variants: {
            direction: {
                Down => { base: "" },
                Up => { base: "" },
                Left => { base: "" },
                Right => { base: "" },
            },
        },
        defaults: { direction: Down },
    }
}

pub fn drawer_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "drawer-header")
        .class(drawer_style().header().classes())
}

pub fn drawer_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "drawer-footer")
        .class(drawer_style().footer().classes())
}

pub fn drawer_title() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    html::h2()
        .attr("data-slot", "drawer-title")
        .class(drawer_style().title().classes())
}

pub fn drawer_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    html::p()
        .attr("data-slot", "drawer-description")
        .class(drawer_style().description().classes())
}

pub fn drawer_trigger(open: RwSignal<bool>) -> DrawerButton {
    DrawerButton::new(open, true)
}

pub fn drawer_close(open: RwSignal<bool>) -> DrawerButton {
    DrawerButton::new(open, false)
}

/// Drawer primitives are unstyled unless the caller requests a Button variant or size.
pub struct DrawerButton {
    props: AriaButtonProps,
    trigger: bool,
    variant: Option<ButtonVariant>,
    size: Option<ButtonSize>,
}

impl DrawerButton {
    fn new(open: RwSignal<bool>, trigger: bool) -> Self {
        let mut props = AriaButtonProps::builder()
            .children(Children::to_children(|| ()))
            .build();
        props.on_press = Some(Box::new(move |_| open.set(trigger)));
        if trigger {
            props.aria_haspopup = Some(Signal::from("dialog".to_owned()));
            props.aria_expanded = Some(open.into());
        }
        Self {
            props,
            trigger,
            variant: None,
            size: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn class(mut self, class: impl Into<Signal<String>>) -> Self {
        self.props.class = class.into();
        self
    }

    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.props.is_disabled = disabled.into();
        self
    }

    pub fn kind(mut self, kind: ButtonType) -> Self {
        self.props.r#type = kind.into();
        self
    }

    pub fn on_press(mut self, handler: impl Fn(&PressEvent) + 'static) -> Self {
        self.props.on_press = Some(Box::new(handler));
        self
    }

    pub fn child(mut self, child: impl IntoView + 'static) -> impl IntoView {
        let styled = self.variant.is_some() || self.size.is_some();
        let variant = self.variant.unwrap_or(ButtonVariant::Default);
        let size = self.size.unwrap_or(ButtonSize::Default);
        if styled {
            let styles = button_style().variant(variant).size(size);
            let class = self.props.class;
            self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        }
        self.props.children = Children::to_children(move || child);
        AriaButton(self.props)
            .add_any_attr(custom_attribute(
                "data-slot",
                if self.trigger {
                    "drawer-trigger"
                } else {
                    "drawer-close"
                },
            ))
            .add_any_attr(custom_attribute(
                "data-variant",
                styled.then(|| variant.as_str()),
            ))
            .add_any_attr(custom_attribute("data-size", styled.then(|| size.as_str())))
            .add_any_attr(ev::on(ev::focusin, move |e| {
                if styled {
                    let _ = event_target::<web_sys::Element>(&e).set_attribute("data-focused", "");
                }
            }))
            .add_any_attr(ev::on(ev::focusout, move |e| {
                if styled {
                    let _ = event_target::<web_sys::Element>(&e).remove_attribute("data-focused");
                }
            }))
    }
}

pub use drawer_style::Direction as DrawerDirection;

// getAnimations is still gated behind web_sys_unstable_apis. Use the DOM
// method rather than copying a duration from CSS: transitions can be absent,
// interrupted, delayed or running at a different playback rate.
fn call_dom(target: &JsValue, name: &str) -> Option<JsValue> {
    js_sys::Reflect::get(target, &name.into())
        .ok()?
        .dyn_into::<js_sys::Function>()
        .ok()?
        .call0(target)
        .ok()
}

async fn finish_animations(panel: &web_sys::HtmlDivElement) {
    if let Some(list) = call_dom(panel, "getAnimations") {
        let finished: js_sys::Array = js_sys::Array::from(&list)
            .iter()
            .filter_map(|a| js_sys::Reflect::get(&a, &"finished".into()).ok())
            .collect();
        let _ = js_sys::Promise::all_settled(&finished).await;
    }
}

fn has_panel_selection(panel: &web_sys::HtmlDivElement) -> bool {
    let Some(selection) = call_dom(&document(), "getSelection") else {
        return false;
    };
    js_sys::Reflect::get(&selection, &"isCollapsed".into())
        .ok()
        .and_then(|v| v.as_bool())
        == Some(false)
        && ["anchorNode", "focusNode"].iter().any(|&key| {
            js_sys::Reflect::get(&selection, &key.into())
                .ok()
                .and_then(|v| v.dyn_into::<web_sys::Node>().ok())
                .is_some_and(|n| panel.contains(Some(&n)))
        })
}

// Scrollable descendants retain their native gesture until the drawer-facing
// edge; horizontal scrollers inside a bottom drawer must keep working too.
fn scroll_owns_gesture(
    mut el: web_sys::Element,
    horizontal: bool,
    delta: i32,
    cross: i32,
    sign: f64,
) -> bool {
    while el.get_attribute("data-slot").as_deref() != Some("drawer-popup") {
        let css = window().get_computed_style(&el).ok().flatten();
        for (x, d) in [(horizontal, delta), (!horizontal, cross)] {
            let (size, client, offset, prop) = if x {
                (
                    el.scroll_width(),
                    el.client_width(),
                    el.scroll_left(),
                    "overflow-x",
                )
            } else {
                (
                    el.scroll_height(),
                    el.client_height(),
                    el.scroll_top(),
                    "overflow-y",
                )
            };
            if size <= client
                || !css
                    .as_ref()
                    .and_then(|s| s.get_property_value(prop).ok())
                    .is_some_and(|v| matches!(v.as_str(), "scroll" | "auto"))
            {
                continue;
            }
            if x != horizontal {
                if cross.abs() >= 6 && cross.abs() > delta.abs() + 2 {
                    return true;
                }
            } else if f64::from(d) * sign <= 0.0
                || (if d > 0 {
                    offset > 0
                } else {
                    offset < size - client
                })
            {
                return true;
            }
        }
        let Some(parent) = el.parent_element() else {
            break;
        };
        el = parent;
    }
    false
}

pub struct DrawerBuilder {
    open: RwSignal<bool>,
    label: String,
    direction: DrawerDirection,
    show_swipe_handle: bool,
}
pub fn drawer(open: RwSignal<bool>, label: impl Into<String>) -> DrawerBuilder {
    DrawerBuilder {
        open,
        label: label.into(),
        direction: DrawerDirection::Down,
        show_swipe_handle: false,
    }
}
impl DrawerBuilder {
    pub fn swipe_direction(mut self, direction: DrawerDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn show_swipe_handle(mut self, show: bool) -> Self {
        self.show_swipe_handle = show;
        self
    }

    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let open = self.open;
        let direction = self.direction;
        let horizontal = matches!(direction, DrawerDirection::Left | DrawerDirection::Right);
        let sign = if matches!(direction, DrawerDirection::Left | DrawerDirection::Up) {
            -1.0
        } else {
            1.0
        };
        let surface = NodeRef::<html::Dialog>::new();
        let node = NodeRef::<html::Div>::new();
        let entering = RwSignal::new(true);
        let ending = RwSignal::new(false);
        let start = RwSignal::new(None::<(i32, i32, i32, f64)>);
        let moved = RwSignal::new(false);
        let movement = RwSignal::new(0.0_f64);
        let progress = RwSignal::new(0.0_f64);
        let strength = RwSignal::new(1.0_f64);
        let outside = RwSignal::new(false);
        let epoch = StoredValue::new(0u64);
        let extent = move |panel: &web_sys::HtmlDivElement| {
            f64::from(if horizontal {
                panel.offset_width()
            } else {
                panel.offset_height()
            })
            .max(1.0)
        };
        let reset = move || {
            start.set(None);
            moved.set(false);
            movement.set(0.0);
            progress.set(0.0);
        };
        leptos_aria_overlay::use_prevent_scroll(open.into());
        Effect::new(move |_| {
            let show = open.get();
            let (Some(dialog), Some(panel)) = (surface.get(), node.get()) else {
                return;
            };
            let run = epoch.get_value().wrapping_add(1);
            epoch.set_value(run);
            if show {
                reset();
                strength.set(1.0);
                ending.set(false);
                entering.set(true);
                let _ = web_sys::HtmlElement::style(&panel).remove_property("--drawer-height");
                let focused = document()
                    .active_element()
                    .filter(|el| el.has_attribute("data-focused"));
                if !dialog.open() {
                    let _ = dialog.show_modal();
                }
                let _ = web_sys::HtmlElement::style(&panel).set_property(
                    "--drawer-frontmost-height",
                    &format!("{}px", panel.offset_height()),
                );
                // Base UI requests the open transform on the next frame. If focus
                // transfer also commits a managed button's blur state, that render
                // flushes before paint; otherwise React commits in its next task.
                let focus_committed = focused.is_some_and(|el| !el.has_attribute("data-focused"));
                let finish = move || {
                    if epoch.try_get_value() == Some(run) && open.try_get_untracked() == Some(true)
                    {
                        entering.try_set(false);
                    }
                };
                request_animation_frame(move || {
                    if focus_committed {
                        finish();
                    } else {
                        set_timeout(finish, Duration::ZERO);
                    }
                });
            } else if dialog.open() {
                // Size to content while open. Measure only the exit, so a swipe
                // always releases from the actual panel, not an assumed height.
                let _ = web_sys::HtmlElement::style(&panel)
                    .set_property("--drawer-height", &format!("{}px", panel.offset_height()));
                entering.set(false);
                ending.set(true);
                reset();
                request_animation_frame(move || {
                    leptos::task::spawn_local(async move {
                        finish_animations(&panel).await;
                        if epoch.try_get_value() == Some(run)
                            && open.try_get_untracked() == Some(false)
                        {
                            dialog.close();
                            entering.set(true);
                            ending.set(false);
                        }
                    });
                });
            }
        });
        let handle = self.show_swipe_handle.then(|| {
            html::div()
                .attr("data-slot", "drawer-swipe-handle")
                .attr("aria-hidden", "true")
                .class(drawer_style().handle().classes())
        });
        let coords = move |x, y| if horizontal { (x, y) } else { (y, x) };
        let begin = move |id, (pos, cross), at| start.set(Some((id, pos, cross, at)));
        let drag_to = move |id, (pos, cross), at| {
            let (Some((active, mut origin, _, _)), Some(panel)) =
                (start.get_untracked(), node.get_untracked())
            else {
                return;
            };
            if active != id {
                return;
            }
            // Base UI takes the first move, not the press, as the drag origin.
            if !moved.get_untracked() {
                origin = pos;
                begin(id, (origin, cross), at);
                moved.set(true);
            }
            let distance = sign * f64::from(pos - origin);
            movement.set(
                sign * if distance < 0.0 {
                    -(-distance).sqrt()
                } else {
                    distance
                },
            );
            progress.set((distance / extent(&panel)).clamp(0.0, 1.0));
        };
        let release = move |id, now: f64| {
            let (Some((active, _, _, at)), Some(panel)) =
                (start.get_untracked(), node.get_untracked())
            else {
                return;
            };
            if active != id {
                return;
            }
            let distance = movement.get_untracked() * sign;
            let size = extent(&panel);
            let velocity = distance / (now - at).max(50.0);
            if distance > (size * 0.5).max(10.0) || velocity >= 0.5 {
                if velocity > 0.2 && size > distance {
                    let ms = ((size - distance) / velocity.min(4.0)).clamp(80.0, 360.0);
                    strength.set(0.1 + (ms - 80.0) / 280.0 * 0.9);
                }
                open.set(false);
            }
            reset();
        };
        let on_pointer_down = move |e: web_sys::PointerEvent| {
            if !open.get_untracked()
                || e.pointer_type() == "touch"
                || !e.is_primary()
                || e.button() != 0
            {
                return;
            }
            let target = event_target::<web_sys::Element>(&e);
            if target.closest("[data-slot=drawer-content], button, a, input, textarea, select, [contenteditable=true], [data-base-ui-swipe-ignore]").ok().flatten().is_some() { return; }
            if let Some(panel) = node.get_untracked() {
                let _ = panel.set_pointer_capture(e.pointer_id());
            }
            begin(
                e.pointer_id(),
                coords(e.client_x(), e.client_y()),
                e.time_stamp(),
            );
        };
        let on_touch_start = move |e: web_sys::TouchEvent| {
            if !open.get_untracked() || e.touches().length() != 1 {
                reset();
                return;
            }
            let Some(t) = e.touches().get(0) else { return };
            let target = event_target::<web_sys::Element>(&e);
            if target
                .closest(
                    "input, textarea, select, [contenteditable=true], [data-base-ui-swipe-ignore]",
                )
                .ok()
                .flatten()
                .is_some()
                || node
                    .get_untracked()
                    .is_some_and(|p| has_panel_selection(&p))
            {
                return;
            }
            begin(
                t.identifier(),
                coords(t.client_x(), t.client_y()),
                e.time_stamp(),
            );
        };
        let on_touch_move = move |e: web_sys::TouchEvent| {
            let Some((id, origin, initial_cross, _)) = start.get_untracked() else {
                return;
            };
            let Some(t) = e.touches().get(0) else { return };
            let (pos, cross) = coords(t.client_x(), t.client_y());
            if e.touches().length() != 1
                || !e.cancelable()
                || scroll_owns_gesture(
                    event_target(&e),
                    horizontal,
                    pos - origin,
                    cross - initial_cross,
                    sign,
                )
            {
                reset();
                return;
            }
            e.prevent_default();
            drag_to(id, (pos, cross), e.time_stamp());
        };
        let movement_var = if horizontal {
            "--drawer-swipe-movement-x"
        } else {
            "--drawer-swipe-movement-y"
        };
        let popup = html::div()
            .node_ref(node)
            .attr("data-slot", "drawer-popup")
            .attr("tabindex", "-1")
            .attr("autofocus", "")
            .class(drawer_style().base().classes())
            .attr("data-starting-style", move || entering.get().then_some(""))
            .attr("data-ending-style", move || ending.get().then_some(""))
            .attr("data-open", move || open.get().then_some(""))
            .attr("data-swiping", move || moved.get().then_some(""))
            .attr("data-swipe-direction", direction.as_str())
            .attr("data-swipe-axis", if horizontal { "x" } else { "y" })
            .style((movement_var, move || format!("{}px", movement.get())))
            .style(("--drawer-swipe-strength", move || {
                strength.get().to_string()
            }))
            .on(ev::pointerdown, on_pointer_down)
            .on(ev::pointermove, move |e| {
                if e.pointer_type() != "touch" {
                    drag_to(
                        e.pointer_id(),
                        coords(e.client_x(), e.client_y()),
                        e.time_stamp(),
                    );
                }
            })
            .on(ev::pointerup, move |e| {
                if e.pointer_type() != "touch" {
                    release(e.pointer_id(), e.time_stamp());
                }
            })
            .on(ev::pointercancel, move |e| {
                if e.pointer_type() != "touch" {
                    reset();
                }
            })
            .on(ev::touchstart, on_touch_start)
            .on(
                ev::Custom::<web_sys::TouchEvent>::new("touchmove"),
                on_touch_move,
            )
            .on(ev::touchend, move |e| {
                if let Some(t) = e.changed_touches().get(0) {
                    release(t.identifier(), e.time_stamp());
                }
            })
            .on(ev::touchcancel, move |_| reset())
            .child((
                handle,
                html::div()
                    .attr("data-slot", "drawer-content")
                    .class(drawer_style().content().classes())
                    .child(child),
            ));
        let overlay = html::div()
            .attr("data-slot", "drawer-overlay")
            .attr("role", "presentation")
            .class(drawer_style().overlay().classes())
            .attr("data-starting-style", move || entering.get().then_some(""))
            .attr("data-ending-style", move || ending.get().then_some(""))
            .attr("data-swiping", move || moved.get().then_some(""))
            .style(("--drawer-swipe-progress", move || {
                progress.get().to_string()
            }))
            .style(("--drawer-swipe-strength", move || {
                strength.get().to_string()
            }));
        let viewport = html::div()
            .attr("data-slot", "drawer-viewport")
            .attr("data-modal", "true")
            .class("fixed inset-0 z-50 select-none")
            .on(ev::pointerdown, move |e| {
                outside.set(
                    e.is_primary()
                        && e.button() == 0
                        && event_target::<web_sys::Element>(&e)
                            .get_attribute("data-slot")
                            .as_deref()
                            == Some("drawer-viewport"),
                )
            })
            .on(ev::click, move |e| {
                if outside.get_untracked()
                    && event_target::<web_sys::Element>(&e)
                        .get_attribute("data-slot")
                        .as_deref()
                        == Some("drawer-viewport")
                {
                    open.set(false);
                }
                outside.set(false);
            })
            .child(popup);
        // The native top layer handles modality, Escape and return focus. The
        // actual painted layers are siblings, just like the Base UI portal.
        html::dialog().node_ref(surface).attr("data-slot", "drawer-portal").attr("aria-label", self.label)
            .class("fixed inset-0 m-0 size-full max-h-none max-w-none overflow-visible bg-transparent p-0 text-inherit outline-none not-open:hidden backdrop:bg-transparent")
            .on(ev::Custom::<web_sys::Event>::new("cancel"), move |e| {e.prevent_default();open.set(false);})
            .on(ev::close, move |_| if surface.get_untracked().is_some_and(|el| !el.open()) {open.set(false);})
            .child((overlay, viewport))
    }
}
