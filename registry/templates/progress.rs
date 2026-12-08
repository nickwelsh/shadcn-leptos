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
        let styles = progress_style();
        let props = self.props;
        let aria = use_progress_bar(&props, self.indeterminate.get_untracked());
        let label = props.label.clone().map(|label| {
            html::span()
                .id(aria.aria_labelledby.clone())
                .attr("data-slot", "progress-label")
                .class(styles.label().classes())
                .child(label)
        });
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
            .child((
                label,
                self.show_value.then(|| {
                    html::span()
                        .attr("data-slot", "progress-value")
                        .class(styles.value().classes())
                        .child(move || text.get())
                }),
                html::span()
                    .attr("data-slot", "progress-track")
                    .class(styles.track().classes())
                    .child(
                        html::span()
                            .attr("data-slot", "progress-indicator")
                            .class(styles.indicator().classes())
                            .style(("width", move || {
                                format!(
                                    "{}%",
                                    if self.indeterminate.get() {
                                        100.0
                                    } else {
                                        percentage.get()
                                    }
                                )
                            })),
                    ),
            ))
    }
}
