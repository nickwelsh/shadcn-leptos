use leptos::{html, prelude::*};
use leptos_aria_progress::{ProgressBaseProps, progress_percentage, use_progress_bar};
use tailwind_variants::tv;

tv! {
    pub progress_style {
        slots: {
            base: "{{progress.Progress.ProgressPrimitive1}}",
            track: "{{progress.ProgressTrack.span1}}",
            indicator: "{{progress.ProgressIndicator.span1}}",
            label: "{{progress.ProgressLabel.LabelPrimitive1}}",
            value: "{{progress.ProgressValue.span1}}",
        },
    }
}

pub struct ProgressBuilder {
    props: ProgressBaseProps,
    indeterminate: Signal<bool>,
    class: Signal<String>,
    show_value: bool,
}
pub fn progress() -> ProgressBuilder {
    ProgressBuilder {
        props: ProgressBaseProps::default(),
        indeterminate: false.into(),
        class: Signal::default(),
        show_value: false,
    }
}
impl ProgressBuilder {
    pub fn value(mut self, value: impl Into<Signal<f64>>) -> Self {
        self.props.value = Some(value.into());
        self
    }
    pub fn min_value(mut self, value: f64) -> Self {
        self.props.min_value = Some(value);
        self
    }
    pub fn max_value(mut self, value: f64) -> Self {
        self.props.max_value = Some(value);
        self
    }
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.props.label = Some(value.into());
        self
    }
    pub fn value_label(mut self, value: impl Into<String>) -> Self {
        self.props.value_label = Some(value.into());
        self
    }
    pub fn show_value(mut self, value: bool) -> Self {
        self.show_value = value;
        self
    }
    pub fn indeterminate(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.indeterminate = value.into();
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.class = value.into();
        self
    }
    pub fn render(self) -> impl IntoView {
        let show_value = self.show_value;
        let label = self.props.label.clone();
        self.child(move |parts| {
            (
                label.map(|label| parts.label().child(label)),
                show_value.then(|| parts.value()),
                progress_track().child(parts.indicator()),
            )
        })
    }

    /// Compose the actual root contents. No automatic track or duplicate label is
    /// inserted; the supplied parts share this root's reactive value and range.
    pub fn child<V: IntoView + 'static>(
        self,
        children: impl FnOnce(ProgressParts) -> V,
    ) -> impl IntoView {
        let props = self.props;
        let aria = use_progress_bar(&props, self.indeterminate.get_untracked());
        let min = aria.aria_value_min;
        let max = aria.aria_value_max;
        let value = props.value;
        let custom_text = props.value_label.clone();
        let percentage = Signal::derive(move || {
            if let Some(value) = props.value {
                value.track();
            }
            progress_percentage(&props) * 100.0
        });
        let text = Signal::derive(move || {
            (!self.indeterminate.get()).then(|| {
                custom_text
                    .clone()
                    .unwrap_or_else(|| format!("{}%", percentage.get().round()))
            })
        });
        let content = children(ProgressParts {
            percentage,
            indeterminate: self.indeterminate,
            text,
            label_id: aria.aria_labelledby.clone(),
        });
        html::div()
            .id(aria.id)
            .attr("data-slot", "progress")
            .attr("role", "progressbar")
            .attr("aria-labelledby", aria.aria_labelledby)
            .attr("aria-valuemin", min.to_string())
            .attr("aria-valuemax", max.to_string())
            .attr("aria-valuenow", move || {
                (!self.indeterminate.get())
                    .then(|| value.map_or(0.0, |v| v.get()).clamp(min, max).to_string())
            })
            .attr("aria-valuetext", move || text.get())
            .class(move || progress_style().base().class(self.class.get()).classes())
            .child(content)
    }
}

/// Value state passed explicitly so nested progress roots cannot steal context.
#[derive(Clone)]
pub struct ProgressParts {
    pub percentage: Signal<f64>,
    pub indeterminate: Signal<bool>,
    pub text: Signal<Option<String>>,
    label_id: Option<String>,
}
impl ProgressParts {
    pub fn label(&self) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute + use<>, ()> {
        html::span()
            .id(self.label_id.clone())
            .attr("data-slot", "progress-label")
            .class(progress_style().label().classes())
    }
    pub fn indicator(
        &self,
    ) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute + use<>, ()> {
        let percentage = self.percentage;
        let indeterminate = self.indeterminate;
        html::span()
            .attr("data-slot", "progress-indicator")
            .class(progress_style().indicator().classes())
            .style(("width", move || {
                format!(
                    "{}%",
                    if indeterminate.get() {
                        100.0
                    } else {
                        percentage.get()
                    }
                )
            }))
    }
    pub fn value(&self) -> impl IntoView + use<> {
        self.value_with(|text| text)
    }
    /// Render rich value content without changing the accessible value text.
    /// The renderer is not called when the root is indeterminate.
    pub fn value_with<V: IntoView + 'static, F: Fn(String) -> V + Send + Sync + 'static>(
        &self,
        renderer: F,
    ) -> impl IntoView + use<V, F> {
        let text = self.text;
        html::span()
            .attr("data-slot", "progress-value")
            .class(progress_style().value().classes())
            .child(move || text.get().map(&renderer))
    }
}

pub fn progress_track() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    progress_track_with_class(None)
}

fn progress_track_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = progress_style().track().classes();
    html::span()
        .attr("data-slot", "progress-track")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Progress(
    #[prop(optional, into)] value: Option<Signal<f64>>,
    #[prop(optional)] min_value: Option<f64>,
    #[prop(optional)] max_value: Option<f64>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] value_label: Option<String>,
    #[prop(optional)] show_value: Option<bool>,
    #[prop(optional, into)] indeterminate: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = progress();
    if let Some(value) = value {
        builder = builder.value(value);
    }
    if let Some(min_value) = min_value {
        builder = builder.min_value(min_value);
    }
    if let Some(max_value) = max_value {
        builder = builder.max_value(max_value);
    }
    if let Some(label) = label {
        builder = builder.label(label);
    }
    if let Some(value_label) = value_label {
        builder = builder.value_label(value_label);
    }
    if let Some(show_value) = show_value {
        builder = builder.show_value(show_value);
    }
    if let Some(indeterminate) = indeterminate {
        builder = builder.indeterminate(indeterminate);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.render()
}

#[leptos::component]
pub fn ProgressTrack(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    progress_track_with_class(class).child(children.map(|children| children()))
}
