use leptos::{
    ev, html,
    prelude::*,
    wasm_bindgen::{JsCast, closure::Closure},
    web_sys,
};

/// Paint non-modal previews outside of clipping ancestors. Keep a preview
/// inside the active dialog's top layer when its trigger is in that dialog.
pub(super) fn preview_portal(
    root: NodeRef<html::Div>,
    panel: NodeRef<html::Div>,
    open: RwSignal<bool>,
    dismiss: impl Fn() + Copy + 'static,
) {
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let (Some(root), Some(panel)) = (root.get(), panel.get()) else {
            return;
        };
        let Some(trigger) = root.first_element_child() else {
            return;
        };
        let mount = root
            .closest("dialog:modal, :popover-open")
            .ok()
            .flatten()
            .unwrap_or_else(|| document().body().expect("document body").into());
        let _ = mount.append_child(&panel);
        // React Aria centers the untransformed offsetWidth, not the fractional
        // border-box width. Re-measure if content or font metrics change.
        let measure = {
            let panel = panel.clone();
            let trigger = trigger.clone();
            move || {
                let width = panel.offset_width();
                let style = web_sys::HtmlElement::style(&panel);
                let _ = style.set_property("--preview-width", &format!("{width}px"));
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
                if !panel.contains(node.as_ref()) && !root.contains(node.as_ref()) {
                    dismiss();
                }
            }
        });
        let escape = window_event_listener(ev::keydown, move |event| {
            if event.key() == "Escape" {
                dismiss();
            }
        });
        let nodes = StoredValue::new_local((root, panel));
        on_cleanup(move || {
            outside.remove();
            escape.remove();
            // Return the node before the owner unmounts its DOM subtree.
            nodes.with_value(|(root, panel)| {
                let _ = root.append_child(panel);
            });
        });
    });
}
