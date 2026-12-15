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
    drawer_header_with_class(None)
}

fn drawer_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = drawer_style().header().classes();
    html::div()
        .attr("data-slot", "drawer-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn drawer_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    drawer_footer_with_class(None)
}

fn drawer_footer_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = drawer_style().footer().classes();
    html::div()
        .attr("data-slot", "drawer-footer")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn drawer_title() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    drawer_title_with_class(None)
}

fn drawer_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    let base = drawer_style().title().classes();
    html::h2()
        .attr("data-slot", "drawer-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn drawer_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    drawer_description_with_class(None)
}

fn drawer_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    let base = drawer_style().description().classes();
    html::p()
        .attr("data-slot", "drawer-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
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
    delta: f64,
    cross: f64,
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
                if cross.abs() >= 6.0 && cross.abs() > delta.abs() + 2.0 {
                    return true;
                }
            } else if d * sign <= 0.0
                || (if d > 0.0 {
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
    modal: bool,
    snap_points: Vec<f64>,
    active_snap: Option<RwSignal<f64>>,
    overlay: Option<Children>,
    wrap_content: bool,
}
pub fn drawer(open: RwSignal<bool>, label: impl Into<String>) -> DrawerBuilder {
    DrawerBuilder {
        open,
        label: label.into(),
        direction: DrawerDirection::Down,
        show_swipe_handle: false,
        modal: true,
        snap_points: Vec::new(),
        active_snap: None,
        overlay: None,
        wrap_content: true,
    }
}
impl DrawerBuilder {
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }
    /// Visible viewport fractions (0 < point <= 1), or pixels (> 1).
    /// Heights are capped at the panel size. Dragging to zero dismisses.
    pub fn snap_points(mut self, points: impl IntoIterator<Item = f64>) -> Self {
        self.snap_points = points
            .into_iter()
            .filter(|v| v.is_finite() && *v > 0.0)
            .collect();
        self.snap_points.sort_by(f64::total_cmp);
        self.snap_points.dedup();
        self
    }
    pub fn active_snap(mut self, snap: RwSignal<f64>) -> Self {
        self.active_snap = Some(snap);
        self
    }
    pub fn overlay(mut self, overlay: impl IntoView + 'static) -> Self {
        self.overlay = Some(Children::to_children(move || overlay));
        self
    }
    /// Supply `drawer_content()` or your own panel instead of the default wrapper.
    pub fn wrap_content(mut self, wrap: bool) -> Self {
        self.wrap_content = wrap;
        self
    }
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
        let modal = self.modal;
        let has_snaps = !self.snap_points.is_empty();
        let snap = self
            .active_snap
            .unwrap_or_else(|| RwSignal::new(self.snap_points.first().copied().unwrap_or(1.0)));
        let points = StoredValue::new(self.snap_points);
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
        let start = RwSignal::new(None::<(i32, f64, f64, f64)>);
        let moved = RwSignal::new(false);
        let movement = RwSignal::new(0.0_f64);
        let progress = RwSignal::new(0.0_f64);
        let strength = RwSignal::new(1.0_f64);
        let outside = RwSignal::new(false);
        let epoch = StoredValue::new(0u64);
        let return_focus = StoredValue::new_local(None::<web_sys::HtmlElement>);
        let pointer_close = StoredValue::new(false);
        let parent_popup = StoredValue::new_local(None::<web_sys::Element>);
        let nested = RwSignal::new(false);
        Effect::new(move |_| {
            let Some(dialog) = surface.get() else { return };
            let Some(parent) = dialog
                .parent_element()
                .and_then(|el| el.closest("[data-slot=drawer-popup]").ok().flatten())
            else {
                return;
            };
            // Stay within an active native modal for nonmodal nested drawers,
            // but outside the parent's filtered/transformed popup subtree.
            let mount = parent
                .closest("dialog")
                .ok()
                .flatten()
                .or_else(|| document().body().map(Into::into));
            parent_popup.set_value(Some(parent));
            nested.set(true);
            // Base portals nested surfaces outside their parent's content.
            // Otherwise ancestor opacity/group selectors hide child content,
            // and the parent's filter/transform affects the child's viewport.
            let previous = dialog.parent_node();
            let next = dialog.next_sibling();
            if let Some(mount) = mount {
                let _ = mount.append_child(&dialog);
                on_cleanup(move || {
                    if let Some(previous) = previous {
                        let _ = previous.insert_before(&dialog, next.as_ref());
                    }
                });
            }
        });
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
        let viewport_extent = RwSignal::new(0.0_f64);
        let panel_extent = RwSignal::new(0.0_f64);
        let measure_snap = move || {
            if let (Some(panel), Some(document)) =
                (node.get_untracked(), document().document_element())
            {
                panel_extent.set(extent(&panel));
                viewport_extent.set(f64::from(if horizontal {
                    document.client_width()
                } else {
                    document.client_height()
                }));
            }
        };
        let snap_height = move |point: f64, size: f64| {
            (if point <= 1.0 {
                point * viewport_extent.get_untracked()
            } else {
                point
            })
            .clamp(0.0, size)
        };
        Effect::new(move |_| {
            if has_snaps && open.get() {
                let listener = window_event_listener(ev::resize, move |_| measure_snap());
                on_cleanup(move || listener.remove());
            }
        });
        leptos_aria_overlay::use_prevent_scroll(Signal::derive(move || modal && open.get()));
        Effect::new(move |_| {
            if modal || !open.get() {
                return;
            }
            let listener = window_event_listener(ev::keydown, move |event| {
                if event.key() == "Escape" && !event.default_prevented() {
                    let top = document()
                        .query_selector_all("dialog[open]")
                        .ok()
                        .and_then(|nodes| nodes.item(nodes.length().saturating_sub(1)));
                    if surface
                        .get_untracked()
                        .is_some_and(|el| top.as_ref() == Some(el.as_ref()))
                    {
                        event.prevent_default();
                        open.set(false);
                    }
                }
            });
            let outside = window_event_listener(ev::pointerdown, move |event| {
                let target = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Node>().ok());
                if surface
                    .get_untracked()
                    .is_some_and(|surface| !surface.contains(target.as_ref()))
                {
                    open.set(false);
                }
            });
            on_cleanup(move || {
                listener.remove();
                outside.remove();
            });
        });
        // Native nested dialogs coordinate focus and Escape. Reflect their open
        // state on the nearest parent panel for the nested-drawer styling.
        Effect::new(move |_| {
            if !open.get() {
                return;
            }
            let _ = surface.get();
            let parent = parent_popup.get_value();
            if let Some(parent) = parent {
                let count = parent
                    .get_attribute("data-nested-drawers")
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0)
                    + 1;
                let _ = parent.set_attribute("data-nested-drawers", &count.to_string());
                let _ = parent.set_attribute("data-nested-drawer-open", "");
                if let Some(el) = parent.dyn_ref::<web_sys::HtmlElement>() {
                    let _ = el
                        .style()
                        .set_property("--nested-drawers", &count.to_string());
                }
                on_cleanup(move || {
                    let count = parent
                        .get_attribute("data-nested-drawers")
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(1)
                        .saturating_sub(1);
                    let _ = parent.set_attribute("data-nested-drawers", &count.to_string());
                    if count == 0 {
                        let _ = parent.remove_attribute("data-nested-drawer-open");
                        let _ = parent.remove_attribute("data-nested-drawer-swiping");
                    }
                    if let Some(el) = parent.dyn_ref::<web_sys::HtmlElement>() {
                        let _ = el
                            .style()
                            .set_property("--nested-drawers", &count.to_string());
                        if count == 0 {
                            let _ = el.style().set_property("--drawer-swipe-progress", "0");
                            let _ = el.style().set_property(
                                "--drawer-frontmost-height",
                                &format!("{}px", el.offset_height()),
                            );
                        }
                    }
                });
            }
        });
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
                    return_focus.set_value(
                        document()
                            .active_element()
                            .and_then(|active| active.dyn_into::<web_sys::HtmlElement>().ok()),
                    );
                    pointer_close.set_value(false);
                    if modal {
                        let _ = dialog.show_modal();
                    } else {
                        let _ = dialog.show();
                    }
                }
                if has_snaps {
                    measure_snap();
                }
                let _ = web_sys::HtmlElement::style(&panel).set_property(
                    "--drawer-frontmost-height",
                    &format!("{}px", panel.offset_height()),
                );
                if let Some(parent) = parent_popup.get_value() {
                    if let Some(parent) = parent.dyn_ref::<web_sys::HtmlElement>() {
                        let _ = parent.style().set_property(
                            "--drawer-frontmost-height",
                            &format!("{}px", panel.offset_height()),
                        );
                    }
                }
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
        let coords = move |event: &JsValue| {
            // PointerEvent coordinates can contain fractional CSS pixels, but
            // web-sys's inherited MouseEvent getters convert them to i32. Keep
            // that precision for nested-stack transforms and swipe progress.
            let coordinate = |key| {
                js_sys::Reflect::get(event, &JsValue::from_str(key))
                    .ok()
                    .and_then(|value| value.as_f64())
                    .unwrap_or_default()
            };
            let (x, y) = (coordinate("clientX"), coordinate("clientY"));
            if horizontal { (x, y) } else { (y, x) }
        };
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
            let distance = sign * (pos - origin);
            movement.set(
                sign * if distance < 0.0 && !has_snaps {
                    -(-distance).sqrt()
                } else {
                    distance
                },
            );
            progress.set((distance / extent(&panel)).clamp(0.0, 1.0));
            if let Some(parent) = parent_popup.get_value() {
                let size = extent(&panel);
                let nested_progress = if has_snaps && !horizontal {
                    points.with_value(|points| {
                        let mut offsets = points
                            .iter()
                            .map(|point| size - snap_height(*point, size))
                            .collect::<Vec<_>>();
                        offsets.sort_by(f64::total_cmp);
                        offsets.dedup_by(|a, b| (*a - *b).abs() <= 1.0);
                        if offsets.len() >= 2 && offsets[1] > offsets[0] {
                            ((size - snap_height(snap.get_untracked(), size) + distance
                                - offsets[0])
                                / (offsets[1] - offsets[0]))
                                .clamp(0.0, 1.0)
                        } else {
                            (distance / size).clamp(0.0, 1.0)
                        }
                    })
                } else {
                    (distance / size).clamp(0.0, 1.0)
                };
                if distance.abs() >= 10.0 && nested_progress > 0.0 {
                    let _ = parent.set_attribute("data-nested-drawer-swiping", "");
                } else if nested_progress <= 0.0 {
                    let _ = parent.remove_attribute("data-nested-drawer-swiping");
                }
                if let Some(parent) = parent.dyn_ref::<web_sys::HtmlElement>() {
                    let _ = parent
                        .style()
                        .set_property("--drawer-swipe-progress", &nested_progress.to_string());
                }
            }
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
            if has_snaps {
                let visible = snap_height(snap.get_untracked(), size) - distance;
                let nearest = points.with_value(|points| {
                    std::iter::once(0.0)
                        .chain(points.iter().copied())
                        .min_by(|a, b| {
                            (visible - snap_height(*a, size))
                                .abs()
                                .total_cmp(&(visible - snap_height(*b, size)).abs())
                        })
                        .unwrap_or(1.0)
                });
                if nearest == 0.0 {
                    open.set(false);
                } else {
                    snap.set(nearest);
                }
            } else if distance > (size * 0.5).max(10.0) || velocity >= 0.5 {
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
            if target
                .closest("[data-slot=drawer-popup]")
                .ok()
                .flatten()
                .as_ref()
                != node.get_untracked().as_ref().map(|n| n.as_ref())
            {
                return;
            }
            // A nested handle has its parent's drawer-content among its
            // ancestors. Only exclusions inside this popup own this gesture.
            if target.closest("[data-slot=drawer-content], button, a, input, textarea, select, [contenteditable=true], [data-base-ui-swipe-ignore]").ok().flatten().is_some_and(|excluded| {
                node.get_untracked().is_some_and(|panel| panel.contains(Some(&excluded)))
            }) { return; }
            if let Some(panel) = node.get_untracked() {
                let _ = panel.set_pointer_capture(e.pointer_id());
            }
            begin(e.pointer_id(), coords(e.as_ref()), e.time_stamp());
        };
        let on_touch_start = move |e: web_sys::TouchEvent| {
            if !open.get_untracked() || e.touches().length() != 1 {
                reset();
                return;
            }
            let Some(t) = e.touches().get(0) else { return };
            let target = event_target::<web_sys::Element>(&e);
            if target
                .closest("[data-slot=drawer-popup]")
                .ok()
                .flatten()
                .as_ref()
                != node.get_untracked().as_ref().map(|n| n.as_ref())
            {
                return;
            }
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
            begin(t.identifier(), coords(t.as_ref()), e.time_stamp());
        };
        let on_touch_move = move |e: web_sys::TouchEvent| {
            let Some((id, origin, initial_cross, _)) = start.get_untracked() else {
                return;
            };
            let Some(t) = e.touches().get(0) else { return };
            let (pos, cross) = coords(t.as_ref());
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
            .attr("data-snap-points", has_snaps.then_some(""))
            .attr("data-snap-point", move || {
                has_snaps.then(|| snap.get().to_string())
            })
            .style(("--drawer-snap-point-offset", move || {
                has_snaps.then(|| {
                    let size = panel_extent.get();
                    let point = snap.get();
                    let visible = (if point <= 1.0 {
                        point * viewport_extent.get()
                    } else {
                        point
                    })
                    .clamp(0.0, size);
                    let offset = sign * (size - visible);
                    format!("{offset}px")
                })
            }))
            .style(("--translate-x", move || {
                (has_snaps && horizontal).then(|| {
                    "calc(var(--drawer-snap-point-offset) + var(--drawer-swipe-movement-x))"
                        .to_owned()
                })
            }))
            .style((movement_var, move || format!("{}px", movement.get())))
            .style(("--drawer-swipe-strength", move || {
                strength.get().to_string()
            }))
            .on(ev::pointerdown, on_pointer_down)
            .on(ev::pointermove, move |e| {
                if e.pointer_type() != "touch" {
                    drag_to(e.pointer_id(), coords(e.as_ref()), e.time_stamp());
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
                if self.wrap_content {
                    html::div()
                        .attr("data-slot", "drawer-content")
                        .class(drawer_style().content().classes())
                        .child(child)
                        .into_any()
                } else {
                    child.into_any()
                },
            ));
        let overlay = html::div()
            .attr("data-slot", "drawer-overlay")
            .attr("role", "presentation")
            .attr("data-snap-points", has_snaps.then_some(""))
            .hidden(move || !modal || nested.get())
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
        let overlay = if let Some(custom) = self.overlay {
            custom()
                .add_any_attr(custom_attribute("data-slot", "drawer-overlay"))
                .add_any_attr(custom_attribute("hidden", move || {
                    (!modal || nested.get()).then_some("")
                }))
                .add_any_attr(custom_attribute(
                    "data-snap-points",
                    has_snaps.then_some(""),
                ))
                .add_any_attr(custom_attribute("data-starting-style", move || {
                    entering.get().then_some("")
                }))
                .add_any_attr(custom_attribute("data-ending-style", move || {
                    ending.get().then_some("")
                }))
                .add_any_attr(custom_attribute("data-swiping", move || {
                    moved.get().then_some("")
                }))
                .add_any_attr(leptos::tachys::html::style::style((
                    "--drawer-swipe-progress",
                    move || progress.get().to_string(),
                )))
                .add_any_attr(leptos::tachys::html::style::style((
                    "--drawer-swipe-strength",
                    move || strength.get().to_string(),
                )))
                .into_any()
        } else {
            overlay.into_any()
        };
        let viewport = html::div()
            .attr("data-slot", "drawer-viewport")
            .attr("data-modal", if modal { "true" } else { "false" })
            .class("fixed inset-0 z-50 select-none")
            .style(("pointer-events", if modal { "auto" } else { "none" }))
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
            .child(popup.style(("pointer-events", "auto")));
        // The native top layer handles modality, Escape and return focus. The
        // actual painted layers are siblings, just like the Base UI portal.
        html::dialog().node_ref(surface).attr("data-slot", "drawer-portal").attr("aria-label", self.label)
            .style(("pointer-events", if modal { "auto" } else { "none" }))
            .class("fixed inset-0 m-0 size-full max-h-none max-w-none overflow-visible bg-transparent p-0 text-inherit outline-none not-open:hidden backdrop:bg-transparent")
            .on(leptos::ev::capture(ev::pointerdown), move |_| pointer_close.set_value(true))
            .on(leptos::ev::capture(ev::keydown), move |_| pointer_close.set_value(false))
            .on(ev::Custom::<web_sys::Event>::new("cancel"), move |e| {e.prevent_default();e.stop_propagation();open.set(false);})
            .on(ev::close, move |e| {
                e.stop_propagation();
                if surface.get_untracked().is_some_and(|el| !el.open()) {
                    open.set(false);
                    // Native dialog restoration in WebKit can add a keyboard
                    // ring after a pointer dismissal. Do not change the native
                    // keyboard heuristic or steal focus from another element.
                    if pointer_close.get_value() {
                        return_focus.with_value(|target| {
                            if let Some(target) = target {
                                if document().active_element().is_some_and(|active| active == **target)
                                    && target.matches(":focus-visible").unwrap_or(false) {
                                    let options = web_sys::FocusOptions::new();
                                    options.set_prevent_scroll(true);
                                    options.set_focus_visible(false);
                                    let _ = target.blur();
                                    let _ = target.focus_with_options(&options);
                                }
                            }
                        });
                    }
                }
            })
            .child((overlay, viewport))
    }
}

pub fn drawer_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    drawer_content_with_class(None)
}

fn drawer_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = drawer_style().content().classes();
    html::div()
        .attr("data-slot", "drawer-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn drawer_overlay() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    drawer_overlay_with_class(None)
}

fn drawer_overlay_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = drawer_style().overlay().classes();
    html::div()
        .attr("data-slot", "drawer-custom-overlay")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn DrawerHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    drawer_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DrawerFooter(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    drawer_footer_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DrawerTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    drawer_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DrawerDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    drawer_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DrawerTrigger(
    #[prop(optional)] children: Option<Children>,
    open: RwSignal<bool>,
    #[prop(optional)] variant: Option<ButtonVariant>,
    #[prop(optional)] size: Option<ButtonSize>,
    #[prop(optional, into)] class: Option<Signal<String>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional)] kind: Option<ButtonType>,
) -> impl IntoView {
    let mut builder = drawer_trigger(open);
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(kind) = kind {
        builder = builder.kind(kind);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn DrawerClose(
    #[prop(optional)] children: Option<Children>,
    open: RwSignal<bool>,
    #[prop(optional)] variant: Option<ButtonVariant>,
    #[prop(optional)] size: Option<ButtonSize>,
    #[prop(optional, into)] class: Option<Signal<String>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional)] kind: Option<ButtonType>,
) -> impl IntoView {
    let mut builder = drawer_close(open);
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(kind) = kind {
        builder = builder.kind(kind);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn Drawer(
    #[prop(optional)] children: Option<Children>,
    open: RwSignal<bool>,
    #[prop(into)] label: String,
    #[prop(optional)] modal: Option<bool>,
    #[prop(optional)] snap_points: Option<Vec<f64>>,
    #[prop(optional)] active_snap: Option<RwSignal<f64>>,
    #[prop(optional)] overlay: Option<AnyView>,
    #[prop(optional)] wrap_content: Option<bool>,
    #[prop(optional)] swipe_direction: Option<DrawerDirection>,
    #[prop(optional)] show_swipe_handle: Option<bool>,
) -> impl IntoView {
    let mut builder = drawer(open, label);
    if let Some(modal) = modal {
        builder = builder.modal(modal);
    }
    if let Some(snap_points) = snap_points {
        builder = builder.snap_points(snap_points);
    }
    if let Some(active_snap) = active_snap {
        builder = builder.active_snap(active_snap);
    }
    if let Some(overlay) = overlay {
        builder = builder.overlay(overlay);
    }
    if let Some(wrap_content) = wrap_content {
        builder = builder.wrap_content(wrap_content);
    }
    if let Some(swipe_direction) = swipe_direction {
        builder = builder.swipe_direction(swipe_direction);
    }
    if let Some(show_swipe_handle) = show_swipe_handle {
        builder = builder.show_swipe_handle(show_swipe_handle);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn DrawerContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    drawer_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DrawerOverlay(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    drawer_overlay_with_class(class).child(children.map(|children| children()))
}
