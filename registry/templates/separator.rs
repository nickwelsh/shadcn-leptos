use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub separator_style {
        slots: {
            base: "{{separator.Separator.SeparatorPrimitive1}}",
        },
    }
}

pub struct SeparatorBuilder {
    props: leptos_aria_primitives::SeparatorProps,
}
pub fn separator() -> SeparatorBuilder {
    SeparatorBuilder {
        props: leptos_aria_primitives::SeparatorProps::builder()
            .orientation("horizontal")
            .build(),
    }
}
impl SeparatorBuilder {
    pub fn orientation(mut self, value: impl Into<Signal<&'static str>>) -> Self {
        self.props.orientation = value.into();
        self
    }
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.props.label = Some(value.into());
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.props.class = value.into();
        self
    }
    pub fn render(mut self) -> impl IntoView {
        let styles = separator_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        leptos_aria_primitives::Separator(self.props).add_any_attr(
            leptos::attr::custom::custom_attribute("data-slot", "separator"),
        )
    }
}
