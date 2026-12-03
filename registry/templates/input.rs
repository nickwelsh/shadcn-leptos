use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub input_style {
        slots: {
            base: "{{input.Input.InputPrimitive1}}",
        },
    }
}

pub fn input() -> html::HtmlElement<html::Input, impl leptos::attr::Attribute, ()> {
    html::input()
        .attr("data-slot", "input")
        .class(input_style().base().classes())
}
