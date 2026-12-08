use super::icons::DIALOG_CLOSE;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub dialog_style {
        slots: {
            base: "{{dialog.Dialog.ModalPrimitive1}}",
            overlay: "{{dialog.DialogOverlay.ModalOverlayPrimitive1}}",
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
    super::button::button()
        .variant(super::button::ButtonVariant::Outline)
        .on_press(move |_| open.set(false))
}

pub(super) fn icon_close(open: RwSignal<bool>, slot: &'static str, class: String) -> impl IntoView {
    use super::button::{ButtonSize, ButtonVariant, button_style};
    html::button()
        .attr("type", "button")
        .attr("data-slot", slot)
        .attr("data-variant", "ghost")
        .attr("data-size", "icon-sm")
        .class(
            button_style()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .base()
                .class(class)
                .classes(),
        )
        .on(leptos::ev::click, move |_| open.set(false))
        .child((
            icon(DIALOG_CLOSE, String::new()),
            html::span().class("sr-only").child("Close"),
        ))
}

pub struct DialogBuilder {
    open: RwSignal<bool>,
    label: String,
    dismissable: bool,
    show_close_button: bool,
}
pub fn dialog(open: RwSignal<bool>, label: impl Into<String>) -> DialogBuilder {
    DialogBuilder {
        open,
        label: label.into(),
        dismissable: true,
        show_close_button: true,
    }
}
impl DialogBuilder {
    pub fn dismissable(mut self, dismissable: bool) -> Self {
        self.dismissable = dismissable;
        self
    }

    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let open = self.open;
        let close = self
            .show_close_button
            .then(|| icon_close(open, "dialog-close", dialog_style().close().classes()));
        modal_surface(
            open,
            self.label,
            "dialog",
            "dialog-overlay",
            dialog_style().overlay().classes(),
            self.dismissable,
        )
        .child(
            html::div()
                .attr("data-slot", "dialog-content")
                .class(dialog_style().base().classes())
                .child(
                    html::section()
                        .attr("data-slot", "dialog")
                        .attr("tabindex", "-1")
                        .class("[display:inherit] [gap:inherit] outline-none")
                        .child((child, close)),
                ),
        )
    }
}
pub(super) fn modal_surface(
    open: RwSignal<bool>,
    label: String,
    role: &'static str,
    slot: &'static str,
    class: String,
    dismissable: bool,
) -> html::HtmlElement<html::Dialog, impl leptos::attr::Attribute, ()> {
    let node = NodeRef::<html::Dialog>::new();
    let started_on_overlay = RwSignal::new(false);
    let on_overlay = move |e: &leptos::web_sys::Event| {
        node.get_untracked()
            .is_some_and(|el| e.target().as_ref() == Some(el.as_ref()))
    };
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
        // Use the native top layer for focus/keyboard behavior, but composite the
        // panel and its shadow inside the same styled overlay as the reference.
        .class(tailwind_variants::cn!("fixed inset-0 m-0 size-full max-h-none max-w-none overflow-visible bg-transparent p-0 text-inherit outline-none not-open:hidden backdrop:bg-transparent", class))
        .on(leptos::ev::pointerdown, move |e| {
            started_on_overlay.set(dismissable && e.is_primary() && e.button() == 0 && on_overlay(&e));
        })
        .on(leptos::ev::click, move |e| {
            if started_on_overlay.get_untracked() && on_overlay(&e) {
                open.set(false);
            }
            started_on_overlay.set(false);
        })
        .on(leptos::ev::close, move |_| {
            if node.get_untracked().is_some_and(|n| !n.open()) {
                open.set(false);
            }
        })
}
