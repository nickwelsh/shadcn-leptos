use leptos::{ev, html, prelude::*, wasm_bindgen::JsCast, web_sys};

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
        let mount = root
            .closest("dialog:modal, :popover-open")
            .ok()
            .flatten()
            .unwrap_or_else(|| document().body().expect("document body").into());
        let _ = mount.append_child(&panel);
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
