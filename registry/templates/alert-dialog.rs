use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub alert_dialog_style {
        slots: {
            base: "{{alert-dialog.AlertDialog.ModalPrimitive1}}",
            overlay: "{{alert-dialog.AlertDialogOverlay.ModalOverlayPrimitive1}}",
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
    alert_dialog_header_with_class(None)
}

fn alert_dialog_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = alert_dialog_style().header().classes();
    html::div()
        .attr("data-slot", "alert-dialog-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn alert_dialog_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    alert_dialog_footer_with_class(None)
}

fn alert_dialog_footer_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = alert_dialog_style().footer().classes();
    html::div()
        .attr("data-slot", "alert-dialog-footer")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn alert_dialog_title() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    alert_dialog_title_with_class(None)
}

fn alert_dialog_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    let base = alert_dialog_style().title().classes();
    html::h2()
        .attr("data-slot", "alert-dialog-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn alert_dialog_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    alert_dialog_description_with_class(None)
}

fn alert_dialog_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    let base = alert_dialog_style().description().classes();
    html::p()
        .attr("data-slot", "alert-dialog-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub use super::dialog::{
    dialog_close as alert_dialog_close, dialog_trigger as alert_dialog_trigger,
};

pub use super::dialog::dialog_close as alert_dialog_cancel;

pub struct AlertDialogBuilder {
    open: RwSignal<bool>,
    label: String,
    size: AlertDialogSize,
    dismissable: bool,
    portal_target: Option<String>,
}
pub fn alert_dialog(open: RwSignal<bool>, label: impl Into<String>) -> AlertDialogBuilder {
    AlertDialogBuilder {
        open,
        label: label.into(),
        size: AlertDialogSize::Default,
        dismissable: false,
        portal_target: None,
    }
}
impl AlertDialogBuilder {
    pub fn portal_target(mut self, selector: impl Into<String>) -> Self {
        self.portal_target = Some(selector.into());
        self
    }
    pub fn size(mut self, size: AlertDialogSize) -> Self {
        self.size = size;
        self
    }

    pub fn dismissable(mut self, dismissable: bool) -> Self {
        self.dismissable = dismissable;
        self
    }

    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let open = self.open;
        super::dialog::modal_surface_with(
            open,
            self.label,
            "alertdialog",
            "alert-dialog-overlay",
            alert_dialog_style().overlay().classes(),
            self.dismissable,
            self.portal_target,
            false,
        )
        .child(
            html::div()
                .attr("data-slot", "alert-dialog-content")
                .attr("data-size", self.size.as_str())
                .class(alert_dialog_style().base().classes())
                .child(
                    html::section()
                        .attr("data-slot", "alert-dialog")
                        .attr("tabindex", "-1")
                        .class("[display:inherit] [gap:inherit] outline-none")
                        .child(child),
                ),
        )
    }
}

pub fn alert_dialog_media() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    alert_dialog_media_with_class(None)
}

fn alert_dialog_media_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = alert_dialog_style().media().classes();
    html::div()
        .attr("data-slot", "alert-dialog-media")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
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

/// Base-style action: application code decides whether/when to close.
pub fn alert_dialog_action_stay_open(action: impl Fn() + 'static) -> super::button::ButtonProps {
    super::button::button().on_press(move |_| action())
}

pub fn alert_dialog_overlay(
    open: RwSignal<bool>,
    label: impl Into<String>,
) -> html::HtmlElement<html::Dialog, impl leptos::attr::Attribute, ()> {
    super::dialog::modal_surface(
        open,
        label.into(),
        "alertdialog",
        "alert-dialog-overlay",
        alert_dialog_style().overlay().classes(),
        false,
    )
}
pub fn alert_dialog_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    alert_dialog_content_with_class(None)
}

fn alert_dialog_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = alert_dialog_style().base().classes();
    html::div()
        .attr("data-slot", "alert-dialog-content")
        .attr("data-size", "default")
        .attr("tabindex", "-1")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn AlertDialogHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    alert_dialog_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertDialogFooter(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    alert_dialog_footer_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertDialogTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    alert_dialog_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertDialogDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    alert_dialog_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertDialog(
    #[prop(optional)] children: Option<Children>,
    open: RwSignal<bool>,
    #[prop(into)] label: String,
    #[prop(optional, into)] portal_target: Option<String>,
    #[prop(optional)] size: Option<AlertDialogSize>,
    #[prop(optional)] dismissable: Option<bool>,
) -> impl IntoView {
    let mut builder = alert_dialog(open, label);
    if let Some(portal_target) = portal_target {
        builder = builder.portal_target(portal_target);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(dismissable) = dismissable {
        builder = builder.dismissable(dismissable);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertDialogMedia(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    alert_dialog_media_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertDialogAction(
    #[prop(optional)] children: Option<Children>,
    open: RwSignal<bool>,
    action: Callback<()>,
    #[prop(optional)] variant: Option<super::button::ButtonVariant>,
    #[prop(optional)] size: Option<super::button::ButtonSize>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
    #[prop(optional)] kind: Option<super::button::ButtonType>,
) -> impl IntoView {
    let mut builder = alert_dialog_action(open, move || action.run(()));
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    if let Some(kind) = kind {
        builder = builder.kind(kind);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertDialogActionStayOpen(
    #[prop(optional)] children: Option<Children>,
    action: Callback<()>,
    #[prop(optional)] variant: Option<super::button::ButtonVariant>,
    #[prop(optional)] size: Option<super::button::ButtonSize>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
    #[prop(optional)] kind: Option<super::button::ButtonType>,
) -> impl IntoView {
    let mut builder = alert_dialog_action_stay_open(move || action.run(()));
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    if let Some(kind) = kind {
        builder = builder.kind(kind);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertDialogOverlay(
    #[prop(optional)] children: Option<Children>,
    open: RwSignal<bool>,
    #[prop(into)] label: String,
) -> impl IntoView {
    alert_dialog_overlay(open, label).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertDialogContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    alert_dialog_content_with_class(class).child(children.map(|children| children()))
}
