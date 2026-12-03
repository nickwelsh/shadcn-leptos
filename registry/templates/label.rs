use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub label_style {
        slots: {
            base: "{{label.Label.LabelPrimitive1}}",
        },
    }
}

pub fn label() -> html::HtmlElement<html::Label, impl leptos::attr::Attribute, ()> {
    html::label()
        .attr("data-slot", "label")
        .class(label_style().base().classes())
}
