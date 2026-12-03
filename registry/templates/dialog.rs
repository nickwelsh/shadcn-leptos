use super::icons::DIALOG_CLOSE;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub dialog_style {
        slots: {
            base: "{{dialog.Dialog.ModalPrimitive1}} m-0 text-foreground not-open:hidden backdrop:bg-black/30",
            close: "{{dialog.Dialog.DialogClose1}}",
            header: "{{dialog.DialogHeader.div1}}",
            footer: "{{dialog.DialogFooter.div1}}",
            title: "{{dialog.DialogTitle.Heading1}}",
            description: "{{dialog.DialogDescription.div1}}",
        },
    }
}

pub fn dialog_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "dialog-header")
        .class(dialog_style().header().classes())
}

pub fn dialog_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "dialog-footer")
        .class(dialog_style().footer().classes())
}

pub fn dialog_title() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    html::h2()
        .attr("data-slot", "dialog-title")
        .class(dialog_style().title().classes())
}

pub fn dialog_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    html::p()
        .attr("data-slot", "dialog-description")
        .class(dialog_style().description().classes())
}

pub fn dialog_trigger(open: RwSignal<bool>) -> super::button::ButtonProps {
    super::button::button().on_press(move |_| open.set(true))
}
pub fn dialog_close(open: RwSignal<bool>) -> super::button::ButtonProps {
    super::button::button().on_press(move |_| open.set(false))
}
pub struct DialogBuilder {
    open: RwSignal<bool>,
    label: String,
}
pub fn dialog(open: RwSignal<bool>, label: impl Into<String>) -> DialogBuilder {
    DialogBuilder {
        open,
        label: label.into(),
    }
}
impl DialogBuilder {
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let open = self.open;
        let close = html::button()
            .attr("type", "button")
            .attr("aria-label", "Close")
            .class(dialog_style().close().classes())
            .on(leptos::ev::click, move |_| open.set(false))
            .child(icon(DIALOG_CLOSE, String::new()));
        modal_surface(
            open,
            self.label,
            "dialog",
            "dialog-content",
            dialog_style().base().classes(),
        )
        .child((child, close))
    }
}
pub(super) fn modal_surface(
    open: RwSignal<bool>,
    label: String,
    role: &'static str,
    slot: &'static str,
    class: String,
) -> html::HtmlElement<html::Dialog, impl leptos::attr::Attribute, ()> {
    let node = NodeRef::<html::Dialog>::new();
    leptos_aria_overlay::use_prevent_scroll(open.into());
    Effect::new(move |_| {
        let showing = open.get();
        if let Some(el) = node.get() {
            if showing && !el.open() {
                let _ = el.show_modal();
            } else if !showing && el.open() {
                el.close();
            }
        }
    });
    html::dialog()
        .node_ref(node)
        .attr("aria-label", label)
        .attr("role", role)
        .attr("data-slot", slot)
        .class(class)
        .on(
            leptos::ev::Custom::<leptos::web_sys::Event>::new("cancel"),
            move |event| {
                event.prevent_default();
                open.set(false);
            },
        )
        .on(leptos::ev::close, move |_| {
            if node.get_untracked().is_some_and(|n| !n.open()) {
                open.set(false);
            }
        })
        .on(leptos::ev::click, move |event| {
            if let Some(el) = node.get_untracked() {
                let r = el.get_bounding_client_rect();
                let (x, y) = (f64::from(event.client_x()), f64::from(event.client_y()));
                if role != "alertdialog"
                    && (x < r.left() || x > r.right() || y < r.top() || y > r.bottom())
                {
                    open.set(false);
                }
            }
        })
}
