use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub kbd_style {
        slots: {
            base: "{{kbd.Kbd.KbdPrimitive1}}",
            group: "{{kbd.KbdGroup.KbdPrimitive1}}",
        },
    }
}

pub fn kbd() -> html::HtmlElement<html::Kbd, impl leptos::attr::Attribute, ()> {
    kbd_with_class(None)
}

fn kbd_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Kbd, impl leptos::attr::Attribute, ()> {
    let base = kbd_style().base().classes();
    html::kbd()
        .attr("data-slot", "kbd")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn kbd_group() -> html::HtmlElement<html::Kbd, impl leptos::attr::Attribute, ()> {
    kbd_group_with_class(None)
}

fn kbd_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Kbd, impl leptos::attr::Attribute, ()> {
    let base = kbd_style().group().classes();
    html::kbd()
        .attr("data-slot", "kbd-group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Kbd(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    kbd_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn KbdGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    kbd_group_with_class(class).child(children.map(|children| children()))
}
