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
    on_commit: Option<Callback<Vec<f64>>>,
    names: Vec<String>,
    name: Option<String>,
    min_steps_between_thumbs: usize,
    inverted: bool,
}
pub fn slider() -> SliderBuilder {
    SliderBuilder {
        props: leptos_aria_slider::SliderProps::builder().build(),
        vertical: false,
        initial: None,
        values: None,
        on_values_change: None,
        on_commit: None,
        names: Vec::new(),
        name: None,
        min_steps_between_thumbs: 0,
        inverted: false,
    }
}
impl SliderBuilder {
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn names(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.names = names.into_iter().map(Into::into).collect();
        self
    }
    pub fn on_value_commit(mut self, commit: impl Fn(Vec<f64>) + Send + Sync + 'static) -> Self {
        self.on_commit = Some(Callback::new(commit));
        self
    }
    pub fn min_steps_between_thumbs(mut self, steps: usize) -> Self {
        self.min_steps_between_thumbs = steps;
        self
    }
    pub fn inverted(mut self, inverted: bool) -> Self {
        self.inverted = inverted;
        self
    }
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
        let separation = move |count: usize| {
            if count > 1 {
                let capacity = (max - min) / (count - 1) as f64 / step;
                let capacity = (capacity + f64::EPSILON * capacity.abs().max(1.) * 4.).floor();
                (self.min_steps_between_thumbs as f64 * step).min(capacity * step)
            } else {
                0.
            }
        };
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
            let gap = separation(v.len());
            for i in 1..v.len() {
                v[i] = v[i].max(v[i - 1] + gap);
            }
            if let Some(last) = v.last_mut() {
                *last = last.min(max);
            }
            for i in (0..v.len().saturating_sub(1)).rev() {
                v[i] = v[i].min(v[i + 1] - gap).max(min);
            }
            v
        });
        let change = StoredValue::new((self.props.on_change, self.on_values_change));
        let dirty = RwSignal::new(false);
        let pending = RwSignal::new(Vec::<f64>::new());
        let commit = move || {
            if dirty.get_untracked() {
                dirty.set(false);
                if let Some(commit) = self.on_commit {
                    commit.run(pending.get_untracked());
                }
            }
        };
        let disabled = self.props.is_disabled;
        let set = move |index: usize, raw: f64| {
            if disabled.get_untracked() {
                return;
            }
            let mut v = values.get_untracked();
            let gap = separation(v.len());
            let low = index
                .checked_sub(1)
                .map_or(min, |prev| v[prev] + gap)
                .clamp(min, max);
            let high = v
                .get(index + 1)
                .map_or(max, |next| next - gap)
                .clamp(min, max);
            // Decimal step arithmetic can invert equal bounds by an ulp when
            // both neighbors are exactly the minimum separation away.
            let next = snap(raw).clamp(low.min(high), high);
            if v[index] != next {
                v[index] = next;
                dirty.set(true);
                pending.set(v.clone());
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
        let inverted = self.inverted;
        let orientation = if vertical { "vertical" } else { "horizontal" };
        let disabled = self.props.is_disabled;
        let root = NodeRef::<html::Div>::new();
        let rpos = move |e: &leptos::web_sys::PointerEvent| {
            let el = root.get_untracked()?;
            let rect = el.get_bounding_client_rect();
            let fraction = if vertical {
                (rect.bottom() - f64::from(e.client_y())) / rect.height()
            } else if el.matches(":dir(rtl)").unwrap_or(false) {
                (rect.right() - f64::from(e.client_x())) / rect.width()
            } else {
                (f64::from(e.client_x()) - rect.left()) / rect.width()
            };
            let fraction = if inverted { 1. - fraction } else { fraction };
            fraction.is_finite().then_some(min + fraction * (max - min))
        };
        let drag = RwSignal::new(None::<(i32, usize)>);
        // Track outside the slider without capturing the pointer. Capture
        // changes which thumb is hovered when a neighbor clamps the value.
        Effect::new(move |_| {
            let pointer_move = window_event_listener(leptos::ev::pointermove, move |e| {
                if let Some((id, i)) = drag.get_untracked()
                    && id == e.pointer_id()
                    && let Some(raw) = rpos(&e)
                {
                    set(i, raw);
                }
            });
            let finish_drag = move |e: leptos::web_sys::PointerEvent| {
                if drag.get_untracked().is_some_and(|(id, _)| id == e.pointer_id()) {
                    drag.set(None);
                    commit();
                }
            };
            let pointer_up = window_event_listener(leptos::ev::pointerup, finish_drag);
            let pointer_cancel = window_event_listener(leptos::ev::pointercancel, finish_drag);
            on_cleanup(move || {
                pointer_move.remove();
                pointer_up.remove();
                pointer_cancel.remove();
            });
        });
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
                        let start = if inverted { 100. - start - size } else { start };
                        if vertical {
                            format!("bottom:{start}%;height:{size}%;width:100%")
                        } else {
                            format!("inset-inline-start:{start}%;width:{size}%;height:100%")
                        }
                    }),
            );
        let label = self.props.label.unwrap_or_default();
        let thumb_label = label.clone();
        let names = StoredValue::new(self.names);
        let name = StoredValue::new(self.name);
        let thumbs = view! { <For each=move || 0..values.with(Vec::len) key=|i| *i children=move |i| {
            let low = move || values.with(|v| i.checked_sub(1).map_or(min, |p| v[p] + separation(v.len())));
            let high = move || values.with(|v| v.get(i + 1).map_or(max, |next| next - separation(v.len())));
            let value = move || values.with(|v| v[i]);
            let thumb_name = if values.with_untracked(Vec::len) == 1 { thumb_label.clone() } else { format!("{} {}", thumb_label, i + 1) };
            html::div().attr("data-slot", "slider-thumb").class(slider_style().thumb().classes())
                .style(move || {
                    let p = percent(value());
                    let p = if inverted { 100. - p } else { p };
                    let pos = if vertical { format!("left:50%;top:{}%", 100. - p) } else { format!("inset-inline-start:{p}%;top:50%") };
                    format!("position:absolute;transform:translate(-50%,-50%);{pos}")
                }).child(html::input().attr("type", "range").class("sr-only")
                    .name(names.with_value(|names| names.get(i).cloned()).or_else(|| name.get_value()))
                    .attr("aria-label", thumb_name).attr("aria-orientation", orientation)
                    .attr("min", low).attr("max", high).attr("step", step)
                    .attr("value", value()).prop("value", move || value().to_string())
                    .disabled(move || disabled.get())
                    .on(leptos::ev::input, move |e| {
                        let input = event_target::<leptos::web_sys::HtmlInputElement>(&e);
                        set(i, input.value_as_number());
                        input.set_value_as_number(value());
                    })
                    .on(leptos::ev::keydown, move |e| {
                        let input = event_target::<leptos::web_sys::HtmlInputElement>(&e);
                        let rtl = input.matches(":dir(rtl)").unwrap_or(false);
                        let delta = match e.key().as_str() {
                            "ArrowRight" => if rtl { -step } else { step },
                            "ArrowLeft" => if rtl { step } else { -step },
                            "ArrowUp" => step, "ArrowDown" => -step,
                            "PageUp" => step * 10., "PageDown" => -step * 10.,
                            "Home" => { e.prevent_default(); set(i, low()); return; },
                            "End" => { e.prevent_default(); set(i, high()); return; },
                            _ => return,
                        };
                        e.prevent_default(); set(i, value() + if inverted { -delta } else { delta });
                    })
                    .on(leptos::ev::keyup, move |e| { if matches!(e.key().as_str(), "ArrowRight" | "ArrowLeft" | "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" | "Home" | "End") { commit(); } })
                    .on(leptos::ev::blur, move |_| commit()))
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
                if disabled.get_untracked() || e.button() != 0 || drag.get_untracked().is_some() {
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
            .child((track, thumbs))
    }
}

#[leptos::component]
pub fn Slider(
    #[prop(optional, into)] name: Option<String>,
    #[prop(optional)] names: Option<Vec<String>>,
    #[prop(optional)] on_value_commit: Option<Callback<Vec<f64>>>,
    #[prop(optional)] min_steps_between_thumbs: Option<usize>,
    #[prop(optional)] inverted: Option<bool>,
    #[prop(optional)] min: Option<f64>,
    #[prop(optional)] max: Option<f64>,
    #[prop(optional)] step: Option<f64>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional)] default_value: Option<f64>,
    #[prop(optional)] vertical: Option<bool>,
    #[prop(optional, into)] default_values: Option<Vec<f64>>,
    #[prop(optional, into)] values: Option<Signal<Vec<f64>>>,
    #[prop(optional)] on_values_change: Option<Callback<Vec<f64>>>,
    #[prop(optional, into)] value: Option<Signal<f64>>,
    #[prop(optional)] on_change: Option<Callback<f64>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = slider();
    if let Some(name) = name {
        builder = builder.name(name);
    }
    if let Some(names) = names {
        builder = builder.names(names);
    }
    if let Some(on_value_commit) = on_value_commit {
        builder = builder.on_value_commit(move |a| on_value_commit.run(a));
    }
    if let Some(min_steps_between_thumbs) = min_steps_between_thumbs {
        builder = builder.min_steps_between_thumbs(min_steps_between_thumbs);
    }
    if let Some(inverted) = inverted {
        builder = builder.inverted(inverted);
    }
    if let Some(min) = min {
        builder = builder.min(min);
    }
    if let Some(max) = max {
        builder = builder.max(max);
    }
    if let Some(step) = step {
        builder = builder.step(step);
    }
    if let Some(label) = label {
        builder = builder.label(label);
    }
    if let Some(default_value) = default_value {
        builder = builder.default_value(default_value);
    }
    if let Some(vertical) = vertical {
        builder = builder.vertical(vertical);
    }
    if let Some(default_values) = default_values {
        builder = builder.default_values(default_values);
    }
    if let Some(values) = values {
        builder = builder.values(values);
    }
    if let Some(on_values_change) = on_values_change {
        builder = builder.on_values_change(move |a| on_values_change.run(a));
    }
    if let Some(value) = value {
        builder = builder.value(value);
    }
    if let Some(on_change) = on_change {
        builder = builder.on_change(move |a| on_change.run(a));
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.render()
}
