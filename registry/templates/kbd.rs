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
    html::kbd()
        .attr("data-slot", "kbd")
        .class(kbd_style().base().classes())
}

pub fn kbd_group() -> html::HtmlElement<html::Kbd, impl leptos::attr::Attribute, ()> {
    html::kbd()
        .attr("data-slot", "kbd-group")
        .class(kbd_style().group().classes())
}
