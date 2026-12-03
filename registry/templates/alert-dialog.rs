use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub alert_dialog_style {
        slots: {
            base: "{{alert-dialog.AlertDialog.ModalPrimitive1}} m-0 not-open:hidden backdrop:bg-black/30",
            header: "{{alert-dialog.AlertDialogHeader.div1}}",
            footer: "{{alert-dialog.AlertDialogFooter.div1}}",
            title: "{{alert-dialog.AlertDialogTitle.Heading1}}",
            description: "{{alert-dialog.AlertDialogDescription.div1}}",
            media: "{{alert-dialog.AlertDialogMedia.div1}}",
        },
        variants: {
            size: {
                Default => { base: "" },
                Sm => { base: "" },
            },
        },
        defaults: { size: Default },
    }
}

pub use alert_dialog_style::Size as AlertDialogSize;

pub fn alert_dialog_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "alert-dialog-header")
        .class(alert_dialog_style().header().classes())
}

pub fn alert_dialog_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "alert-dialog-footer")
        .class(alert_dialog_style().footer().classes())
}

pub fn alert_dialog_title() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    html::h2()
        .attr("data-slot", "alert-dialog-title")
        .class(alert_dialog_style().title().classes())
}

pub fn alert_dialog_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    html::p()
        .attr("data-slot", "alert-dialog-description")
        .class(alert_dialog_style().description().classes())
}

pub use super::dialog::{
    dialog_close as alert_dialog_close, dialog_trigger as alert_dialog_trigger,
};

pub use super::dialog::dialog_close as alert_dialog_cancel;

pub struct AlertDialogBuilder {
    open: RwSignal<bool>,
    label: String,
    size: AlertDialogSize,
}
pub fn alert_dialog(open: RwSignal<bool>, label: impl Into<String>) -> AlertDialogBuilder {
    AlertDialogBuilder {
        open,
        label: label.into(),
        size: AlertDialogSize::Default,
    }
}
impl AlertDialogBuilder {
    pub fn size(mut self, size: AlertDialogSize) -> Self {
        self.size = size;
        self
    }

    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let open = self.open;
        super::dialog::modal_surface(
            open,
            self.label,
            "alertdialog",
            "alert-dialog-content",
            alert_dialog_style().base().classes(),
        )
        .attr("data-size", self.size.as_str())
        .child(child)
    }
}

pub fn alert_dialog_media() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "alert-dialog-media")
        .class(alert_dialog_style().media().classes())
}

pub fn alert_dialog_action(
    open: RwSignal<bool>,
    action: impl Fn() + 'static,
) -> super::button::ButtonProps {
    super::button::button().on_press(move |_| {
        action();
        open.set(false);
    })
}
