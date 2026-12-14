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
    decorative: Signal<bool>,
}
pub fn separator() -> SeparatorBuilder {
    SeparatorBuilder {
        orientation: "horizontal".into(),
        label: None,
        class: Signal::default(),
        decorative: false.into(),
    }
}
impl SeparatorBuilder {
    /// Remove separator semantics and labeling for a purely visual divider.
    pub fn decorative(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.decorative = value.into();
        self
    }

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
        let class = move || {
            let axis = if self.decorative.get() && self.orientation.get() == "vertical" {
                " w-px self-stretch"
            } else {
                ""
            };
            separator_style()
                .base()
                .class(format!("{}{axis}", self.class.get()))
                .classes()
        };
        move || {
            if self.orientation.get() == "vertical" {
                Either::Left(
                    html::div()
                        .attr(
                            "role",
                            if self.decorative.get() {
                                "none"
                            } else {
                                "separator"
                            },
                        )
                        .attr(
                            "aria-orientation",
                            (!self.decorative.get()).then_some("vertical"),
                        )
                        .attr(
                            "aria-label",
                            (!self.decorative.get())
                                .then(|| self.label.clone())
                                .flatten(),
                        )
                        .attr("data-slot", "separator")
                        .class(class),
                )
            } else {
                Either::Right(
                    html::hr()
                        .attr(
                            "role",
                            if self.decorative.get() {
                                "none"
                            } else {
                                "separator"
                            },
                        )
                        .attr(
                            "aria-label",
                            (!self.decorative.get())
                                .then(|| self.label.clone())
                                .flatten(),
                        )
                        .attr("data-slot", "separator")
                        .class(class),
                )
            }
        }
    }
}
