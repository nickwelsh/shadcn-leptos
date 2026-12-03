use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub skeleton_style {
        slots: {
            base: "{{skeleton.Skeleton.div1}}",
        },
    }
}

pub fn skeleton() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "skeleton")
        .class(skeleton_style().base().classes())
}
