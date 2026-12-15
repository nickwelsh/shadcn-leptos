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
    on_layout: Option<Callback<Vec<f64>>>,
    on_resize: Option<Callback<(usize, f64)>>,
}
pub fn resizable(label: impl Into<String>) -> ResizableBuilder {
    ResizableBuilder {
        label: label.into(),
        vertical: false,
        initial: 50.0,
        with_handle: false,
        on_layout: None,
        on_resize: None,
    }
}
pub struct ResizablePanel {
    content: AnyView,
    initial: f64,
    min: f64,
    max: f64,
    collapsed: Option<f64>,
}
pub fn resizable_panel(content: impl IntoView + 'static) -> ResizablePanel {
    ResizablePanel {
        content: content.into_any(),
        initial: 1.,
        min: 0.,
        max: 100.,
        collapsed: None,
    }
}
impl ResizablePanel {
    pub fn initial_percent(mut self, value: f64) -> Self {
        if value.is_finite() {
            self.initial = value.max(0.);
        }
        self
    }
    pub fn min_percent(mut self, value: f64) -> Self {
        if value.is_finite() {
            self.min = value.clamp(0., self.max);
        }
        self
    }
    pub fn max_percent(mut self, value: f64) -> Self {
        if value.is_finite() {
            self.max = value.clamp(self.min, 100.);
        }
        self
    }
    /// Enter toggles this panel between its previous expanded and collapsed size.
    pub fn collapsible(mut self, size: f64) -> Self {
        if size.is_finite() {
            self.collapsed = Some(size.clamp(0., self.min));
        }
        self
    }
}
impl ResizableBuilder {
    pub fn on_layout_change(mut self, f: impl Fn(Vec<f64>) + Send + Sync + 'static) -> Self {
        self.on_layout = Some(Callback::new(f));
        self
    }
    pub fn on_resize(mut self, f: impl Fn((usize, f64)) + Send + Sync + 'static) -> Self {
        self.on_resize = Some(Callback::new(f));
        self
    }
    pub fn panel_list(self, panels: impl IntoIterator<Item = ResizablePanel>) -> impl IntoView {
        let panels = panels.into_iter().collect::<Vec<_>>();
        let total = panels.iter().map(|p| p.initial).sum::<f64>();
        let count = panels.len();
        let constraints = StoredValue::new(
            panels
                .iter()
                .map(|p| (p.min, p.max, p.collapsed))
                .collect::<Vec<_>>(),
        );
        let mut initial = panels
            .iter()
            .map(|p| {
                if total > 0. {
                    p.initial / total * 100.
                } else {
                    100. / count.max(1) as f64
                }
            })
            .collect::<Vec<_>>();
        // Project onto the feasible bounded simplex, retaining a 100% layout.
        let feasible = panels.iter().map(|p| p.min).sum::<f64>() <= 100.
            && panels.iter().map(|p| p.max).sum::<f64>() >= 100.;
        if feasible {
            for _ in 0..count.saturating_mul(2).max(1) {
                for (v, p) in initial.iter_mut().zip(&panels) {
                    *v = v.clamp(p.min, p.max);
                }
                let remaining = 100. - initial.iter().sum::<f64>();
                if remaining.abs() < 0.001 {
                    break;
                }
                let available = initial
                    .iter()
                    .zip(&panels)
                    .filter(|(v, p)| {
                        if remaining > 0. {
                            **v < p.max
                        } else {
                            **v > p.min
                        }
                    })
                    .count();
                if available == 0 {
                    break;
                }
                for (v, p) in initial.iter_mut().zip(&panels) {
                    if if remaining > 0. {
                        *v < p.max
                    } else {
                        *v > p.min
                    } {
                        *v += remaining / available as f64;
                    }
                }
            }
        }
        let expanded = RwSignal::new(initial.clone());
        let sizes = RwSignal::new(initial);
        Effect::new(move |_| {
            if let Some(f) = self.on_layout {
                f.run(sizes.get_untracked());
            }
        });
        let root = NodeRef::<html::Div>::new();
        let vertical = self.vertical;
        let resize = move |i: usize, requested: f64| {
            let mut next = sizes.get_untracked();
            let sum = next[i] + next[i + 1];
            let ((min, max, collapsed), (other_min, other_max, other_collapsed)) =
                constraints.with_value(|c| (c[i], c[i + 1]));
            let lower = min.max(sum - other_max);
            let upper = max.min(sum - other_min);
            let value = if collapsed.is_some_and(|c| {
                requested < (min + c) / 2. && sum - c <= other_max && sum - c >= other_min
            }) {
                collapsed.unwrap()
            } else if other_collapsed.is_some_and(|c| {
                sum - requested < (other_min + c) / 2. && sum - c >= min && sum - c <= max
            }) {
                sum - other_collapsed.unwrap()
            } else {
                if lower > upper {
                    return;
                }
                requested.clamp(lower, upper)
            };
            if (next[i] - value).abs() < 0.001 {
                return;
            }
            next[i] = value;
            next[i + 1] = sum - value;
            expanded.update(|v| {
                if value >= min {
                    v[i] = value;
                }
                if sum - value >= other_min {
                    v[i + 1] = sum - value;
                }
            });
            sizes.set(next.clone());
            if let Some(f) = self.on_resize {
                f.run((i, value));
                f.run((i + 1, sum - value));
            }
            if let Some(f) = self.on_layout {
                f.run(next);
            }
        };
        let mut views = Vec::new();
        for (i, panel) in panels.into_iter().enumerate() {
            views.push(
                html::div()
                    .attr("data-slot", "resizable-panel")
                    .attr("data-collapsed", move || {
                        constraints
                            .with_value(|c| {
                                c[i].2.is_some_and(|v| (v - sizes.get()[i]).abs() < 0.001)
                            })
                            .to_string()
                    })
                    .class(resizable_style().panel().classes())
                    .style(move || format!("flex: {} 1 0px; overflow:hidden", sizes.get()[i]))
                    .child(panel.content)
                    .into_any(),
            );
            if i + 1 == count {
                continue;
            }
            let drag = RwSignal::new(None::<(i32, f64, f64)>);
            views.push(
                html::div()
                    .attr("data-slot", "resizable-handle")
                    .attr("role", "separator")
                    .attr("tabindex", "0")
                    .attr("aria-label", format!("{} {}", self.label, i + 1))
                    .attr(
                        "aria-orientation",
                        if vertical { "horizontal" } else { "vertical" },
                    )
                    .attr("aria-valuemin", move || {
                        constraints
                            .with_value(|c| c[i].2.unwrap_or(c[i].0))
                            .to_string()
                    })
                    .attr("aria-valuemax", move || {
                        constraints.with_value(|c| c[i].1).to_string()
                    })
                    .attr("aria-valuenow", move || sizes.get()[i].round().to_string())
                    .class(resizable_style().handle().classes())
                    .on(leptos::ev::pointerdown, move |e| {
                        use leptos::wasm_bindgen::JsCast;
                        e.prevent_default();
                        if let Some(el) = e
                            .current_target()
                            .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
                        {
                            let _ = el.set_pointer_capture(e.pointer_id());
                        }
                        drag.set(Some((
                            e.pointer_id(),
                            if vertical { e.client_y() } else { e.client_x() } as f64,
                            sizes.get_untracked()[i],
                        )));
                    })
                    .on(leptos::ev::pointermove, move |e| {
                        if let (Some((id, at, before)), Some(el)) =
                            (drag.get_untracked(), root.get_untracked())
                        {
                            if id != e.pointer_id() {
                                return;
                            }
                            let rect = el.get_bounding_client_rect();
                            let extent = if vertical {
                                rect.height()
                            } else {
                                rect.width()
                            };
                            if extent > 0. {
                                resize(
                                    i,
                                    before
                                        + 100.
                                            * (if vertical { e.client_y() } else { e.client_x() }
                                                as f64
                                                - at)
                                            / extent,
                                );
                            }
                        }
                    })
                    .on(leptos::ev::pointerup, move |_| drag.set(None))
                    .on(leptos::ev::lostpointercapture, move |_| drag.set(None))
                    .on(leptos::ev::keydown, move |e| {
                        let v = sizes.get_untracked()[i];
                        let next = match e.key().as_str() {
                            "Home" => 0.,
                            "End" => 100.,
                            "Enter" => constraints.with_value(|c| {
                                if c[i].2.is_some_and(|n| (n - v).abs() < 0.001) {
                                    expanded.get_untracked()[i].max(c[i].0)
                                } else {
                                    c[i].2.unwrap_or(v)
                                }
                            }),
                            "ArrowUp" if vertical => v - 5.,
                            "ArrowDown" if vertical => v + 5.,
                            "ArrowLeft" if !vertical => v - 5.,
                            "ArrowRight" if !vertical => v + 5.,
                            _ => return,
                        };
                        e.prevent_default();
                        resize(i, next);
                    })
                    .child(self.with_handle.then(|| {
                        html::div()
                            .attr("aria-hidden", "true")
                            .class(resizable_style().grip().classes())
                    }))
                    .into_any(),
            );
        }
        html::div()
            .node_ref(root)
            .attr("data-slot", "resizable-panel-group")
            .attr(
                "aria-orientation",
                if vertical { "vertical" } else { "horizontal" },
            )
            .class(resizable_style().base().classes())
            .style("overflow:hidden")
            .child(views)
    }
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
        Effect::new(move |previous: Option<f64>| {
            let next = share.get();
            if previous != Some(next) {
                if let Some(f) = self.on_layout {
                    f.run(vec![next, 100. - next]);
                }
                if let Some(f) = self.on_resize {
                    f.run((0, next));
                    f.run((1, 100. - next));
                }
            }
            next
        });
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
            .style("overflow:hidden")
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

#[leptos::component]
pub fn Resizable(
    #[prop(into)] label: String,
    #[prop(optional)] on_layout_change: Option<Callback<Vec<f64>>>,
    #[prop(optional)] on_resize: Option<Callback<(usize, f64)>>,
    #[prop(optional)] vertical: Option<bool>,
    #[prop(optional)] with_handle: Option<bool>,
    #[prop(optional)] initial_percent: Option<f64>,
    panels: Vec<ResizablePanel>,
) -> impl IntoView {
    let mut builder = resizable(label);
    if let Some(on_layout_change) = on_layout_change {
        builder = builder.on_layout_change(move |a| on_layout_change.run(a));
    }
    if let Some(on_resize) = on_resize {
        builder = builder.on_resize(move |a| on_resize.run(a));
    }
    if let Some(vertical) = vertical {
        builder = builder.vertical(vertical);
    }
    if let Some(with_handle) = with_handle {
        builder = builder.with_handle(with_handle);
    }
    if let Some(initial_percent) = initial_percent {
        builder = builder.initial_percent(initial_percent);
    }
    builder.panel_list(panels)
}
