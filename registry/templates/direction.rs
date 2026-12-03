use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub direction_style {
        slots: {
            base: "",
        },
    }
}

pub fn direction(
    direction: &'static str,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("dir", direction)
        .class(direction_style().base().classes())
}
