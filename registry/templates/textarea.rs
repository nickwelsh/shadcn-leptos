use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub textarea_style {
        slots: {
            base: "{{textarea.Textarea.TextareaPrimitive1}}",
        },
    }
}

pub fn textarea() -> html::HtmlElement<html::Textarea, impl leptos::attr::Attribute, ()> {
    html::textarea()
        .attr("data-slot", "textarea")
        .class(textarea_style().base().classes())
}
