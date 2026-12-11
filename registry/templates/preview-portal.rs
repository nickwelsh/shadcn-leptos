use leptos::{
    ev, html,
    prelude::*,
    wasm_bindgen::{JsCast, closure::Closure},
    web_sys,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopupSide {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopupAlign {
    Start,
    #[default]
    Center,
    End,
}
#[derive(Clone, Copy, Debug)]
pub struct PopupPlacement {
    pub side: PopupSide,
    pub align: PopupAlign,
    pub side_offset: f64,
    pub align_offset: f64,
    pub collision_padding: f64,
}
impl Default for PopupPlacement {
    fn default() -> Self {
        Self {
            side: PopupSide::Bottom,
            align: PopupAlign::Center,
            side_offset: 4.0,
            align_offset: 0.0,
            collision_padding: 12.0,
        }
    }
}

pub fn portal_target(root: &web_sys::Element, target: Option<&str>) -> web_sys::Element {
    target
        .and_then(|selector| document().query_selector(selector).ok().flatten())
        .or_else(|| root.closest("dialog:modal, :popover-open").ok().flatten())
        .unwrap_or_else(|| document().body().expect("document body").into())
}

/// Fixed viewport coordinates work in all browsers, including those without
/// CSS anchor positioning. Flip first, then shift along the viewport edges.
pub fn position_popup(
    trigger: &web_sys::Element,
    panel: &web_sys::HtmlElement,
    placement: PopupPlacement,
) {
    position_popup_with_rounding(trigger, panel, placement, false);
}

/// Base UI rounds both final coordinates to the nearest physical pixel.
pub fn position_popup_device_pixels(
    trigger: &web_sys::Element,
    panel: &web_sys::HtmlElement,
    placement: PopupPlacement,
) {
    position_popup_with_rounding(trigger, panel, placement, true);
}

fn position_popup_with_rounding(
    trigger: &web_sys::Element,
    panel: &web_sys::HtmlElement,
    placement: PopupPlacement,
    device_pixels: bool,
) {
    let a = trigger.get_bounding_client_rect();
    let b = panel.get_bounding_client_rect();
    let popup_width = f64::from(panel.offset_width());
    let popup_height = f64::from(panel.offset_height());
    let vw = f64::from(
        document()
            .document_element()
            .expect("document element")
            .client_width(),
    );
    let vh = f64::from(
        document()
            .document_element()
            .expect("document element")
            .client_height(),
    );
    let p = placement.collision_padding.max(0.0);
    let gap = placement.side_offset;
    let mut side = placement.side;
    let room = |side| match side {
        PopupSide::Top => a.top() - p,
        PopupSide::Bottom => vh - a.bottom() - p,
        PopupSide::Left => a.left() - p,
        PopupSide::Right => vw - a.right() - p,
    };
    let opposite = match side {
        PopupSide::Top => PopupSide::Bottom,
        PopupSide::Bottom => PopupSide::Top,
        PopupSide::Left => PopupSide::Right,
        PopupSide::Right => PopupSide::Left,
    };
    let vertical = matches!(side, PopupSide::Top | PopupSide::Bottom);
    if room(side) < (if vertical { popup_height } else { popup_width }) + gap
        && room(opposite) > room(side)
    {
        side = opposite;
    }
    // Scrollable collections opt into this constraint instead of shifting an
    // oversized popup away from its trigger and outside the viewport.
    let available_height = if vertical {
        room(side) - gap
    } else {
        vh - 2.0 * p
    }
    .max(0.0);
    let _ = panel.style().set_property(
        "--preview-available-height",
        &format!("{available_height}px"),
    );
    let popup_height = f64::from(panel.offset_height());
    let aligned = |start: f64, size: f64, popup: f64| match placement.align {
        PopupAlign::Start => start,
        PopupAlign::Center => start + (size - popup) / 2.0,
        PopupAlign::End => start + size - popup,
    } + placement.align_offset;
    let (x, y) = match side {
        PopupSide::Top => (
            aligned(a.left(), a.width(), popup_width),
            a.top() - popup_height - gap,
        ),
        PopupSide::Bottom => (aligned(a.left(), a.width(), popup_width), a.bottom() + gap),
        PopupSide::Left => (
            a.left() - popup_width - gap,
            aligned(a.top(), a.height(), popup_height),
        ),
        PopupSide::Right => (a.right() + gap, aligned(a.top(), a.height(), popup_height)),
    };
    // React Aria floors the facing inset, while preserving cross-axis fractions.
    // Top/left use the opposite inset, so their viewport coordinate rounds up.
    let (x, y) = match side {
        _ if device_pixels => (x, y),
        PopupSide::Top => (x, y.ceil()),
        PopupSide::Bottom => (x, y.floor()),
        PopupSide::Left => (x.ceil(), y),
        PopupSide::Right => (x.floor(), y),
    };
    let x = x.clamp(p, (vw - popup_width - p).max(p));
    let y = y.clamp(p, (vh - popup_height - p).max(p));
    let (x, y) = if device_pixels {
        let dpr = window().device_pixel_ratio();
        ((x * dpr).round() / dpr, (y * dpr).round() / dpr)
    } else {
        (x, y)
    };
    let style = panel.style();
    for (key, value) in [
        ("position", "fixed".to_owned()),
        ("inset", "auto".to_owned()),
        ("margin", "0".to_owned()),
        // Keep scale-independent integer dimensions for collision/cross-axis
        // calculations, as React Aria does. Anchor the facing edge in CSS so
        // fractional layout sizes do not move top/left popups half a pixel.
        (
            "left",
            if side == PopupSide::Left {
                "auto".to_owned()
            } else {
                format!("{x}px")
            },
        ),
        (
            "right",
            if side == PopupSide::Left {
                format!("{}px", vw - x - popup_width)
            } else {
                "auto".to_owned()
            },
        ),
        (
            "top",
            if side == PopupSide::Top {
                "auto".to_owned()
            } else {
                format!("{y}px")
            },
        ),
        (
            "bottom",
            if side == PopupSide::Top {
                format!("{}px", vh - y - popup_height)
            } else {
                "auto".to_owned()
            },
        ),
        ("justify-self", "auto".to_owned()),
        ("position-anchor", "none".to_owned()),
        (
            "--preview-anchor-x",
            format!("{}px", a.left() + a.width() / 2.0 - x),
        ),
        (
            "--popup-arrow-left",
            if vertical {
                format!(
                    "{}px",
                    // The shared Tooltip arrow is 10px in all eight styles.
                    (a.left() + a.width() / 2.0 - x).clamp(5.0, (b.width() - 5.0).max(5.0))
                )
            } else if side == PopupSide::Left {
                "100%".to_owned()
            } else {
                "0px".to_owned()
            },
        ),
        (
            "--popup-arrow-top",
            if !vertical {
                format!(
                    "{}px",
                    (a.top() + a.height() / 2.0 - y).clamp(5.0, (b.height() - 5.0).max(5.0))
                )
            } else if side == PopupSide::Top {
                "100%".to_owned()
            } else {
                "0px".to_owned()
            },
        ),
        (
            "--popup-arrow-transform",
            match side {
                PopupSide::Top => "translate(-50%,calc(-50% - 2px)) rotate(45deg)",
                PopupSide::Bottom => "translate(-50%,calc(-50% + 2px)) rotate(45deg)",
                PopupSide::Left => "translate(calc(-50% - 2px),-50%) rotate(45deg)",
                PopupSide::Right => "translate(calc(-50% + 2px),-50%) rotate(45deg)",
            }
            .to_owned(),
        ),
    ] {
        let _ = style.set_property(key, &value);
    }
    let _ = panel.set_attribute(
        "data-placement",
        match side {
            PopupSide::Top => "top",
            PopupSide::Bottom => "bottom",
            PopupSide::Left => "left",
            PopupSide::Right => "right",
        },
    );
    let _ = panel.set_attribute(
        "data-align",
        match placement.align {
            PopupAlign::Start => "start",
            PopupAlign::Center => "center",
            PopupAlign::End => "end",
        },
    );
}

fn top_popup() -> Option<web_sys::Node> {
    let nodes = document()
        .query_selector_all("[data-popup-layer]:not([hidden])")
        .ok()?;
    (0..nodes.length())
        .rev()
        .filter_map(|index| nodes.item(index))
        .find(|node| {
            node.dyn_ref::<web_sys::Element>()
                .is_some_and(|element| element.client_width() > 0 || element.client_height() > 0)
        })
}

/// Paint non-modal previews outside of clipping ancestors. Keep a preview
/// inside the active dialog's top layer when its trigger is in that dialog.
pub fn preview_portal_with(
    root: NodeRef<html::Div>,
    panel: NodeRef<html::Div>,
    open: RwSignal<bool>,
    dismiss: impl Fn() + Copy + 'static,
    placement: Option<PopupPlacement>,
    target: Option<String>,
) {
    preview_portal_with_anchor(root, panel, open, dismiss, placement, target, None);
}

pub fn preview_portal_with_anchor(
    root: NodeRef<html::Div>,
    panel: NodeRef<html::Div>,
    open: RwSignal<bool>,
    dismiss: impl Fn() + Copy + 'static,
    placement: Option<PopupPlacement>,
    target: Option<String>,
    anchor: Option<String>,
) {
    let target = StoredValue::new(target);
    let anchor = StoredValue::new(anchor);
    // Remember the capability decision, not our own positioning writes. Fixed
    // positioning sets position-anchor:none and must still run on later measures.
    let fixed_fallback = StoredValue::new(None::<bool>);
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let (Some(root), Some(panel)) = (root.get(), panel.get()) else {
            return;
        };
        let Some(trigger) = anchor
            .with_value(|anchor| {
                anchor
                    .as_ref()
                    .and_then(|s| document().query_selector(s).ok().flatten())
            })
            .or_else(|| root.first_element_child())
        else {
            return;
        };
        let mount = target.with_value(|target| portal_target(&root, target.as_deref()));
        let _ = mount.append_child(&panel);
        let _ = panel.set_attribute("data-popup-layer", "");
        // Stay in the modal's focus subtree, but paint above its isolated,
        // backdrop-filtered layer rather than compositing the popup through it.
        let top_layer = mount.closest("dialog:modal").ok().flatten().is_some();
        if top_layer {
            let _ = panel.set_attribute("popover", "manual");
            if panel.show_popover().is_err() {
                let _ = panel.remove_attribute("popover");
            }
        }
        if panel.get_attribute("data-slot").as_deref() == Some("popover-content") {
            let _ = panel.focus();
        }
        let use_fixed = fixed_fallback.get_value().unwrap_or_else(|| {
            let use_fixed = web_sys::HtmlElement::style(&panel)
                .get_property_value("position-anchor")
                .unwrap_or_default()
                .is_empty();
            fixed_fallback.set_value(Some(use_fixed));
            use_fixed
        });
        // React Aria centers the untransformed offsetWidth, not the fractional
        // border-box width. Re-measure if content or font metrics change.
        let measure = {
            let panel = panel.clone();
            let trigger = trigger.clone();
            move || {
                let width = panel.offset_width();
                let style = web_sys::HtmlElement::style(&panel);
                let _ = style.set_property("--preview-width", &format!("{width}px"));
                if let Some(placement) = placement {
                    position_popup(&trigger, &panel, placement);
                    return;
                }
                if use_fixed {
                    position_popup(
                        &trigger,
                        &panel,
                        PopupPlacement {
                            side: if panel.get_attribute("role").as_deref() == Some("tooltip") {
                                PopupSide::Top
                            } else {
                                PopupSide::Bottom
                            },
                            ..Default::default()
                        },
                    );
                    return;
                }
                let anchor = trigger.get_bounding_client_rect();
                let bounds = panel.get_bounding_client_rect();
                // The panel may have slid away from the viewport edge. Keep the
                // arrow aimed at the trigger rather than the panel's midpoint.
                let origin = anchor.left() + anchor.width() / 2.0 - bounds.left();
                let _ = style.set_property("--preview-anchor-x", &format!("{origin}px"));
                let side = if bounds.top() >= anchor.bottom() {
                    "bottom"
                } else {
                    "top"
                };
                let _ = panel.set_attribute("data-placement", side);
            }
        };
        measure();
        let callback = Closure::wrap(Box::new(measure) as Box<dyn FnMut()>);
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&trigger);
            observer.observe(&panel);
            let listener = callback.as_ref().unchecked_ref();
            let _ = window().add_event_listener_with_callback_and_bool("scroll", listener, true);
            let _ = window().add_event_listener_with_callback("resize", listener);
            let observer = StoredValue::new_local((observer, callback));
            on_cleanup(move || {
                observer.with_value(|(o, cb)| {
                    o.disconnect();
                    let listener = cb.as_ref().unchecked_ref();
                    let _ = window()
                        .remove_event_listener_with_callback_and_bool("scroll", listener, true);
                    let _ = window().remove_event_listener_with_callback("resize", listener);
                })
            });
        }
        let outside = window_event_listener(ev::pointerdown, {
            let root = root.clone();
            let panel = panel.clone();
            move |event| {
                let node = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Node>().ok());
                let top = top_popup();
                if top.as_ref() == Some(panel.as_ref())
                    && !panel.contains(node.as_ref())
                    && !root.contains(node.as_ref())
                {
                    dismiss();
                }
            }
        });
        let escape_panel = panel.clone();
        let escape_trigger = root
            .first_element_child()
            .unwrap_or_else(|| trigger.clone());
        let escape = Closure::wrap(Box::new(move |event: web_sys::KeyboardEvent| {
            let top = top_popup();
            if event.key() == "Escape"
                && !event.default_prevented()
                && top.as_ref() == Some(escape_panel.as_ref())
            {
                event.prevent_default();
                event.stop_immediate_propagation();
                if document()
                    .active_element()
                    .is_some_and(|active| escape_panel.contains(Some(&active)))
                {
                    if let Some(trigger) = escape_trigger.dyn_ref::<web_sys::HtmlElement>() {
                        if escape_panel.get_attribute("data-slot").as_deref()
                            == Some("popover-content")
                        {
                            let _ = trigger.remove_attribute("inert");
                        }
                        let _ = trigger.focus();
                    }
                }
                dismiss();
            }
        }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);
        let _ = window().add_event_listener_with_callback_and_bool(
            "keydown",
            escape.as_ref().unchecked_ref(),
            true,
        );
        let escape = StoredValue::new_local(escape);
        let nodes = StoredValue::new_local((root, panel));
        on_cleanup(move || {
            outside.remove();
            escape.with_value(|escape| {
                let _ = window().remove_event_listener_with_callback_and_bool(
                    "keydown",
                    escape.as_ref().unchecked_ref(),
                    true,
                );
            });
            // Return the node before the owner unmounts its DOM subtree.
            nodes.with_value(|(root, panel)| {
                if panel.get_attribute("data-slot").as_deref() == Some("popover-content")
                    && document().active_element().is_none_or(|active| {
                        panel.contains(Some(&active)) || active.tag_name() == "BODY"
                    })
                {
                    if let Some(trigger) = root
                        .first_element_child()
                        .and_then(|trigger| trigger.dyn_into::<web_sys::HtmlElement>().ok())
                    {
                        let _ = trigger.remove_attribute("inert");
                        let _ = trigger.focus();
                    }
                }
                if top_layer {
                    let _ = panel.hide_popover();
                    let _ = panel.remove_attribute("popover");
                }
                let _ = panel.remove_attribute("data-popup-layer");
                let _ = root.append_child(panel);
            });
        });
    });
}
