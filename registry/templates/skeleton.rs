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
    skeleton_with_class(None)
}

fn skeleton_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = skeleton_style().base().classes();
    html::div()
        .attr("data-slot", "skeleton")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Skeleton(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    skeleton_with_class(class).child(children.map(|children| children()))
}
