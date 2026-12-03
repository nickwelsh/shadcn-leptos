use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub progress_style {
        slots: {
            base: "{{progress.Progress.ProgressPrimitive1}}",
            track: "{{progress.ProgressTrack.span1|[&_.leptos-aria-progress-bar__track]:}}",
            indicator: "{{progress.ProgressIndicator.span1|[&_.leptos-aria-progress-bar__fill]:}}",
            label: "{{progress.ProgressLabel.LabelPrimitive1|[&_.leptos-aria-progress__label]:}}",
        },
    }
}

pub struct ProgressBuilder {
    props: leptos_aria_progress::ProgressBarProps,
}
pub fn progress() -> ProgressBuilder {
    ProgressBuilder {
        props: leptos_aria_progress::ProgressBarProps::builder().build(),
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
    pub fn indeterminate(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.is_indeterminate = value.into();
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.props.class = value.into();
        self
    }
    pub fn render(mut self) -> impl IntoView {
        let styles = progress_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || {
            [
                styles.base().classes(),
                styles.track().classes(),
                styles.indicator().classes(),
                styles.label().classes(),
                class.get(),
            ]
            .join(" ")
        });
        leptos_aria_progress::ProgressBar(self.props).add_any_attr(
            leptos::attr::custom::custom_attribute("data-slot", "progress"),
        )
    }
}
