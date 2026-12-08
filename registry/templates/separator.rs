use leptos::{either::Either, html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub separator_style {
        slots: {
            base: "{{separator.Separator.SeparatorPrimitive1}}",
        },
    }
}

pub struct SeparatorBuilder {
    orientation: Signal<&'static str>,
    label: Option<String>,
    class: Signal<String>,
}
pub fn separator() -> SeparatorBuilder {
    SeparatorBuilder {
        orientation: "horizontal".into(),
        label: None,
        class: Signal::default(),
    }
}
impl SeparatorBuilder {
    pub fn orientation(mut self, value: impl Into<Signal<&'static str>>) -> Self {
        self.orientation = value.into();
        self
    }
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.class = value.into();
        self
    }
    pub fn render(self) -> impl IntoView {
        let class = move || separator_style().base().class(self.class.get()).classes();
        move || {
            if self.orientation.get() == "vertical" {
                Either::Left(
                    html::div()
                        .attr("role", "separator")
                        .attr("aria-orientation", "vertical")
                        .attr("aria-label", self.label.clone())
                        .attr("data-slot", "separator")
                        .class(class),
                )
            } else {
                Either::Right(
                    html::hr()
                        .attr("role", "separator")
                        .attr("aria-label", self.label.clone())
                        .attr("data-slot", "separator")
                        .class(class),
                )
            }
        }
    }
}
