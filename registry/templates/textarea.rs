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
    textarea_with_class(None)
}

fn textarea_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Textarea, impl leptos::attr::Attribute, ()> {
    let base = textarea_style().base().classes();
    html::textarea()
        .attr("data-slot", "textarea")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Textarea(#[prop(optional, into)] class: Option<Signal<String>>) -> impl IntoView {
    textarea_with_class(class)
}
