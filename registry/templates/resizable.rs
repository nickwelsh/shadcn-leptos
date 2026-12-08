use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub resizable_style {
        slots: {
            base: "{{resizable.ResizablePanelGroup.ResizablePrimitive_Group1}}",
            panel: "{{resizable.ResizablePanel.ResizablePrimitive_Panel1}} min-w-0 min-h-0 overflow-auto",
            handle: "{{resizable.ResizableHandle.ResizablePrimitive_Separator1}} touch-none shrink-0 cursor-col-resize aria-[orientation=horizontal]:cursor-row-resize",
            grip: "{{resizable.ResizableHandle.div1}}",
        },
    }
}

pub struct ResizableBuilder {
    label: String,
    vertical: bool,
    initial: f64,
    with_handle: bool,
}
pub fn resizable(label: impl Into<String>) -> ResizableBuilder {
    ResizableBuilder {
        label: label.into(),
        vertical: false,
        initial: 50.0,
        with_handle: false,
    }
}
impl ResizableBuilder {
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }
    pub fn with_handle(mut self, value: bool) -> Self {
        self.with_handle = value;
        self
    }
    pub fn initial_percent(mut self, value: f64) -> Self {
        if value.is_finite() {
            self.initial = value.clamp(0., 100.);
        }
        self
    }
    pub fn panels(
        self,
        first: impl IntoView + 'static,
        second: impl IntoView + 'static,
    ) -> impl IntoView {
        let root = NodeRef::<html::Div>::new();
        let drag = RwSignal::new(None::<i32>);
        let share = RwSignal::new(self.initial);
        let vertical = self.vertical;
        let handle = html::div()
            .attr("role", "separator")
            .attr("tabindex", "0")
            .attr("aria-label", self.label)
            .attr(
                "aria-orientation",
                if vertical { "horizontal" } else { "vertical" },
            )
            .attr("aria-valuemin", "0")
            .attr("aria-valuemax", "100")
            .attr("aria-valuenow", move || share.get().round().to_string())
            .attr("data-slot", "resizable-handle")
            .class(resizable_style().handle().classes())
            .on(leptos::ev::pointerdown, move |e| {
                e.prevent_default();
                use leptos::wasm_bindgen::JsCast;
                if let Some(el) = e
                    .current_target()
                    .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
                {
                    let _ = el.set_pointer_capture(e.pointer_id());
                    drag.set(Some(e.pointer_id()));
                }
            })
            .on(leptos::ev::pointermove, move |e| {
                if drag.get_untracked() != Some(e.pointer_id()) {
                    return;
                }
                if let Some(el) = root.get_untracked() {
                    let r = el.get_bounding_client_rect();
                    let (pos, size) = if vertical {
                        (f64::from(e.client_y()) - r.top(), r.height())
                    } else {
                        (f64::from(e.client_x()) - r.left(), r.width())
                    };
                    if size > 0. {
                        share.set((100. * pos / size).clamp(0., 100.));
                    }
                }
            })
            .on(leptos::ev::pointerup, move |_| drag.set(None))
            .on(leptos::ev::lostpointercapture, move |_| drag.set(None))
            .on(leptos::ev::keydown, move |e| {
                let v = share.get_untracked();
                let next = match e.key().as_str() {
                    "Home" => 0.,
                    "End" => 100.,
                    "ArrowUp" if vertical => v - 5.,
                    "ArrowDown" if vertical => v + 5.,
                    "ArrowLeft" if !vertical => v - 5.,
                    "ArrowRight" if !vertical => v + 5.,
                    _ => return,
                };
                e.prevent_default();
                share.set(next.clamp(0., 100.));
            })
            .child(self.with_handle.then(|| {
                html::div()
                    .attr("aria-hidden", "true")
                    .class(resizable_style().grip().classes())
            }));
        let panel = || {
            html::div()
                .attr("data-slot", "resizable-panel")
                .class(resizable_style().panel().classes())
        };
        html::div()
            .node_ref(root)
            .attr("data-slot", "resizable-panel-group")
            .attr(
                "aria-orientation",
                if vertical { "vertical" } else { "horizontal" },
            )
            .class(resizable_style().base().classes())
            .child((
                panel()
                    .style(move || format!("flex: {} 1 0px", share.get()))
                    .child(first),
                handle,
                panel()
                    .style(move || format!("flex: {} 1 0px", 100. - share.get()))
                    .child(second),
            ))
    }
}
