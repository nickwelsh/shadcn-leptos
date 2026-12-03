use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub drawer_style {
        slots: {
            base: "{{drawer.DrawerContent.DrawerPrimitive_Popup1}} m-0 not-open:hidden backdrop:bg-black/30 inset-x-0 top-auto bottom-0 w-full",
            header: "{{drawer.DrawerHeader.div1}}",
            footer: "{{drawer.DrawerFooter.div1}}",
            title: "{{drawer.DrawerTitle.DrawerPrimitive_Title1}}",
            description: "{{drawer.DrawerDescription.DrawerPrimitive_Description1}}",
        },
    }
}

pub fn drawer_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "drawer-header")
        .class(drawer_style().header().classes())
}

pub fn drawer_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "drawer-footer")
        .class(drawer_style().footer().classes())
}

pub fn drawer_title() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    html::h2()
        .attr("data-slot", "drawer-title")
        .class(drawer_style().title().classes())
}

pub fn drawer_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    html::p()
        .attr("data-slot", "drawer-description")
        .class(drawer_style().description().classes())
}

pub use super::dialog::{dialog_close as drawer_close, dialog_trigger as drawer_trigger};

pub struct DrawerBuilder {
    open: RwSignal<bool>,
    label: String,
}
pub fn drawer(open: RwSignal<bool>, label: impl Into<String>) -> DrawerBuilder {
    DrawerBuilder {
        open,
        label: label.into(),
    }
}
impl DrawerBuilder {
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let open = self.open;
        let start = RwSignal::new(None::<i32>);
        super::dialog::modal_surface(
            open,
            self.label,
            "dialog",
            "drawer-content",
            drawer_style().base().classes(),
        )
        .attr("data-swipe-direction", "down")
        .on(leptos::ev::pointerdown, move |e| {
            start.set(Some(e.client_y()))
        })
        .on(leptos::ev::pointerup, move |e| {
            if start.get_untracked().is_some_and(|y| e.client_y() - y > 80) {
                open.set(false);
            }
            start.set(None);
        })
        .on(leptos::ev::pointercancel, move |_| start.set(None))
        .child(child)
    }
}
