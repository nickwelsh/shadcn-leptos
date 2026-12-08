use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub slider_style {
        slots: {
            base: "{{slider.Slider.SliderPrimitive1}}",
            track: "{{slider.Slider.SliderTrack1}}",
            range: "{{slider.Slider.SliderFill1}}",
            thumb: "{{slider.Slider.SliderThumb1}}",
        },
    }
}

pub struct SliderBuilder {
    props: leptos_aria_slider::SliderProps,
    vertical: bool,
    initial: Option<Vec<f64>>,
    values: Option<Signal<Vec<f64>>>,
    on_values_change: Option<Box<dyn Fn(Vec<f64>) + Send + Sync>>,
}
pub fn slider() -> SliderBuilder {
    SliderBuilder {
        props: leptos_aria_slider::SliderProps::builder().build(),
        vertical: false,
        initial: None,
        values: None,
        on_values_change: None,
    }
}
impl SliderBuilder {
    pub fn min(mut self, value: f64) -> Self {
        self.props.min = Some(value);
        self
    }
    pub fn max(mut self, value: f64) -> Self {
        self.props.max = Some(value);
        self
    }
    pub fn step(mut self, value: f64) -> Self {
        self.props.step = Some(value);
        self
    }
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.props.label = Some(value.into());
        self
    }
    pub fn default_value(mut self, value: f64) -> Self {
        self.props.default_value = Some(value);
        self
    }
    pub fn vertical(mut self, value: bool) -> Self {
        self.vertical = value;
        self
    }
    pub fn default_values(mut self, values: impl Into<Vec<f64>>) -> Self {
        self.initial = Some(values.into());
        self
    }
    pub fn values(mut self, values: impl Into<Signal<Vec<f64>>>) -> Self {
        self.values = Some(values.into());
        self
    }
    pub fn on_values_change(mut self, f: impl Fn(Vec<f64>) + Send + Sync + 'static) -> Self {
        self.on_values_change = Some(Box::new(f));
        self
    }
    pub fn value(mut self, value: impl Into<Signal<f64>>) -> Self {
        self.props.value = Some(value.into());
        self
    }
    pub fn on_change(mut self, value: impl Fn(f64) + Send + Sync + 'static) -> Self {
        self.props.on_change = Some(Box::new(value));
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.is_disabled = value.into();
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.props.class = value.into();
        self
    }
    pub fn render(self) -> impl IntoView {
        let min = self.props.min.unwrap_or(0.);
        let max = self.props.max.unwrap_or(100.).max(min);
        let step = self.props.step.filter(|s| *s > 0.).unwrap_or(1.);
        let snap = move |v: f64| (min + ((v - min) / step).round() * step).clamp(min, max);
        let local = RwSignal::new(
            self.initial
                .unwrap_or_else(|| vec![self.props.default_value.unwrap_or(min)]),
        );
        let values = Memo::new(move |_| {
            let mut v = if let Some(values) = self.values {
                values.get()
            } else if let Some(value) = self.props.value {
                vec![value.get()]
            } else {
                local.get()
            };
            v.iter_mut().for_each(|n| *n = snap(*n));
            v.sort_by(f64::total_cmp);
            v
        });
        let change = StoredValue::new((self.props.on_change, self.on_values_change));
        let set = move |index: usize, raw: f64| {
            let mut v = values.get_untracked();
            let low = index.checked_sub(1).map_or(min, |prev| v[prev]);
            let high = v.get(index + 1).copied().unwrap_or(max);
            let next = snap(raw).clamp(low, high);
            if v[index] != next {
                v[index] = next;
                if self.values.is_none() && self.props.value.is_none() {
                    local.set(v.clone());
                }
                change.with_value(|(one, many)| {
                    if v.len() == 1
                        && let Some(f) = one
                    {
                        f(next);
                    }
                    if let Some(f) = many {
                        f(v);
                    }
                });
            }
        };
        let percent = move |v: f64| {
            if max == min {
                0.
            } else {
                (v - min) * 100. / (max - min)
            }
        };
        let vertical = self.vertical;
        let orientation = if vertical { "vertical" } else { "horizontal" };
        let disabled = self.props.is_disabled;
        let root = NodeRef::<html::Div>::new();
        let rpos = move |e: &leptos::web_sys::PointerEvent| {
            let el = root.get_untracked()?;
            let rect = el.get_bounding_client_rect();
            let fraction = if vertical {
                (rect.bottom() - f64::from(e.client_y())) / rect.height()
            } else if el.closest("[dir=rtl]").ok().flatten().is_some() {
                (rect.right() - f64::from(e.client_x())) / rect.width()
            } else {
                (f64::from(e.client_x()) - rect.left()) / rect.width()
            };
            fraction.is_finite().then_some(min + fraction * (max - min))
        };
        let drag = RwSignal::new(None::<(i32, usize)>);
        let track = html::div()
            .attr("data-slot", "slider-track")
            .attr("data-orientation", orientation)
            .class(slider_style().track().classes())
            .child(
                html::div()
                    .attr("data-slot", "slider-range")
                    .attr("data-orientation", orientation)
                    .class(slider_style().range().classes())
                    .style(move || {
                        let v = values.get();
                        let start = if v.len() > 1 { percent(v[0]) } else { 0. };
                        let size = v.last().map_or(0., |&n| percent(n) - start);
                        if vertical {
                            format!("bottom:{start}%;height:{size}%;width:100%")
                        } else {
                            format!("inset-inline-start:{start}%;width:{size}%;height:100%")
                        }
                    }),
            );
        let label = self.props.label.unwrap_or_default();
        let thumb_label = label.clone();
        let thumbs = view! { <For each=move || 0..values.with(Vec::len) key=|i| *i children=move |i| {
            let low = move || values.with(|v| i.checked_sub(1).map_or(min, |p| v[p]));
            let high = move || values.with(|v| v.get(i + 1).copied().unwrap_or(max));
            let value = move || values.with(|v| v[i]);
            let thumb_name = if values.with_untracked(Vec::len) == 1 { thumb_label.clone() } else { format!("{} {}", thumb_label, i + 1) };
            html::div().attr("data-slot", "slider-thumb").class(slider_style().thumb().classes())
                .style(move || {
                    let p = percent(value());
                    let pos = if vertical { format!("left:50%;top:{}%", 100. - p) } else { format!("inset-inline-start:{p}%;top:50%") };
                    format!("position:absolute;transform:translate(-50%,-50%);{pos}")
                }).child(html::input().attr("type", "range").class("sr-only")
                    .attr("aria-label", thumb_name).attr("aria-orientation", orientation)
                    .attr("min", low).attr("max", high).attr("step", step)
                    .attr("value", value()).prop("value", move || value().to_string())
                    .disabled(move || disabled.get())
                    .on(leptos::ev::input, move |e| {
                        let input = event_target::<leptos::web_sys::HtmlInputElement>(&e);
                        set(i, input.value_as_number());
                        input.set_value_as_number(value());
                    }))
        } /> };
        html::div()
            .node_ref(root)
            .attr("role", "group")
            .attr("aria-label", label)
            .attr("data-slot", "slider")
            .attr("data-orientation", orientation)
            .attr("data-disabled", move || disabled.get().then_some(""))
            .attr("aria-disabled", move || disabled.get().then_some("true"))
            .class(move || {
                slider_style()
                    .base()
                    .class(self.props.class.get())
                    .classes()
            })
            .on(leptos::ev::pointerdown, move |e| {
                if disabled.get_untracked() || e.button() != 0 {
                    return;
                }
                let Some(raw) = rpos(&e) else {
                    return;
                };
                let v = values.get_untracked();
                if let Some((i, _)) = v
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| (raw - **a).abs().total_cmp(&(raw - **b).abs()))
                {
                    e.prevent_default();
                    if let Some(el) = root.get_untracked() {
                        use leptos::wasm_bindgen::JsCast;
                        let _ = el.set_pointer_capture(e.pointer_id());
                        if let Some(input) = el
                            .query_selector_all("input")
                            .ok()
                            .and_then(|nodes| nodes.item(i as u32))
                            .and_then(|n| n.dyn_into::<leptos::web_sys::HtmlInputElement>().ok())
                        {
                            let _ = input.focus();
                        }
                    }
                    drag.set(Some((e.pointer_id(), i)));
                    set(i, raw);
                }
            })
            .on(leptos::ev::pointermove, move |e| {
                if let Some((id, i)) = drag.get_untracked()
                    && id == e.pointer_id()
                    && let Some(raw) = rpos(&e)
                {
                    set(i, raw);
                }
            })
            .on(leptos::ev::lostpointercapture, move |_| drag.set(None))
            .child((track, thumbs))
    }
}
