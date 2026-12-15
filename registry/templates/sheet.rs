use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub sheet_style {
        slots: {
            base: "{{sheet.Sheet.ModalPrimitive1}}",
            overlay: "{{sheet.SheetOverlay.ModalOverlayPrimitive1}}",
            close: "{{sheet.Sheet.SheetClose1}}",
            header: "{{sheet.SheetHeader.div1}}",
            footer: "{{sheet.SheetFooter.div1}}",
            title: "{{sheet.SheetTitle.Heading1}}",
            description: "{{sheet.SheetDescription.div1}}",
        },
        variants: {
            side: {
                Left => { base: "" },
                Right => { base: "" },
                Top => { base: "" },
                Bottom => { base: "" },
            },
        },
        defaults: { side: Right },
    }
}

pub fn sheet_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sheet_header_with_class(None)
}

fn sheet_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sheet_style().header().classes();
    html::div()
        .attr("data-slot", "sheet-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sheet_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sheet_footer_with_class(None)
}

fn sheet_footer_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sheet_style().footer().classes();
    html::div()
        .attr("data-slot", "sheet-footer")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sheet_title() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    sheet_title_with_class(None)
}

fn sheet_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    let base = sheet_style().title().classes();
    html::h2()
        .attr("data-slot", "sheet-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sheet_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    sheet_description_with_class(None)
}

fn sheet_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    let base = sheet_style().description().classes();
    html::p()
        .attr("data-slot", "sheet-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub use super::dialog::{dialog_close as sheet_close, dialog_trigger as sheet_trigger};

pub use sheet_style::Side as SheetSide;

pub struct SheetBuilder {
    open: RwSignal<bool>,
    label: String,
    side: SheetSide,
    dismissable: bool,
    show_close_button: bool,
}
pub fn sheet(open: RwSignal<bool>, label: impl Into<String>) -> SheetBuilder {
    SheetBuilder {
        open,
        label: label.into(),
        side: SheetSide::Right,
        dismissable: true,
        show_close_button: true,
    }
}
impl SheetBuilder {
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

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
        let close = self.show_close_button.then(|| {
            super::dialog::icon_close(open, "sheet-close", sheet_style().close().classes())
        });
        super::dialog::modal_surface_with(
            open,
            self.label,
            "dialog",
            "sheet-overlay",
            sheet_style().overlay().classes(),
            self.dismissable,
            None,
            true,
        )
        .child(html::div().attr("data-slot", "sheet-content").attr("data-side", self.side.as_str()).attr("data-state", move || if open.get() { "open" } else { "closed" }).attr("data-exiting", move || (!open.get()).then_some("")).class(sheet_style().base().classes())
            .child(html::section().attr("data-slot", "sheet").attr("tabindex", "-1").attr("autofocus", "")
                .class("[display:inherit] h-full max-h-[inherit] [flex-direction:inherit] [gap:inherit] outline-none")
                .child((child, close))))
    }
}

#[leptos::component]
pub fn SheetHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sheet_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SheetFooter(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sheet_footer_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SheetTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sheet_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SheetDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sheet_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Sheet(
    #[prop(optional)] children: Option<Children>,
    open: RwSignal<bool>,
    #[prop(into)] label: String,
    #[prop(optional)] side: Option<SheetSide>,
    #[prop(optional)] dismissable: Option<bool>,
    #[prop(optional)] show_close_button: Option<bool>,
) -> impl IntoView {
    let mut builder = sheet(open, label);
    if let Some(side) = side {
        builder = builder.side(side);
    }
    if let Some(dismissable) = dismissable {
        builder = builder.dismissable(dismissable);
    }
    if let Some(show_close_button) = show_close_button {
        builder = builder.show_close_button(show_close_button);
    }
    builder.child(children.map(|children| children()))
}
