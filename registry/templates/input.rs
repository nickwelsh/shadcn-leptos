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
    input_with_class(None)
}

fn input_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Input, impl leptos::attr::Attribute, ()> {
    let base = input_style().base().classes();
    html::input()
        .attr("data-slot", "input")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Input(#[prop(optional, into)] class: Option<Signal<String>>) -> impl IntoView {
    input_with_class(class)
}
