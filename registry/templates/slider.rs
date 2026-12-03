use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub slider_style {
        slots: {
            base: "{{slider.Slider.SliderPrimitive1}} [&>.leptos-aria-slider__input]:absolute [&>.leptos-aria-slider__input]:inset-0 [&>.leptos-aria-slider__input]:z-10 [&>.leptos-aria-slider__input]:size-full [&>.leptos-aria-slider__input]:cursor-pointer [&>.leptos-aria-slider__input]:opacity-0 min-h-5 has-focus-visible:ring-2 [&_.leptos-aria-slider__thumb]:absolute [&_.leptos-aria-slider__thumb]:top-1/2 [&_.leptos-aria-slider__thumb]:-translate-1/2 [&_.leptos-aria-slider__track]:overflow-visible",
            track: "{{slider.Slider.SliderTrack1|[&_.leptos-aria-slider__track]:}}",
            range: "{{slider.Slider.SliderFill1|[&_.leptos-aria-slider__fill]:}}",
            thumb: "{{slider.Slider.SliderThumb1|[&_.leptos-aria-slider__thumb]:}}",
        },
    }
}

pub struct SliderBuilder {
    props: leptos_aria_slider::SliderProps,
}
pub fn slider() -> SliderBuilder {
    SliderBuilder {
        props: leptos_aria_slider::SliderProps::builder().build(),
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
    pub fn render(mut self) -> impl IntoView {
        let styles = slider_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || {
            [
                styles.base().classes(),
                styles.track().classes(),
                styles.range().classes(),
                styles.thumb().classes(),
                class.get(),
            ]
            .join(" ")
        });
        leptos_aria_slider::Slider(self.props).add_any_attr(leptos::attr::custom::custom_attribute(
            "data-slot",
            "slider",
        ))
    }
}
