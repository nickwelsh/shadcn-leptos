use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub sheet_style {
        slots: {
            base: "{{sheet.Sheet.ModalPrimitive1}} m-0 not-open:hidden backdrop:bg-black/30",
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
    html::div()
        .attr("data-slot", "sheet-header")
        .class(sheet_style().header().classes())
}

pub fn sheet_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "sheet-footer")
        .class(sheet_style().footer().classes())
}

pub fn sheet_title() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    html::h2()
        .attr("data-slot", "sheet-title")
        .class(sheet_style().title().classes())
}

pub fn sheet_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    html::p()
        .attr("data-slot", "sheet-description")
        .class(sheet_style().description().classes())
}

pub use super::dialog::{dialog_close as sheet_close, dialog_trigger as sheet_trigger};

pub use sheet_style::Side as SheetSide;

pub struct SheetBuilder {
    open: RwSignal<bool>,
    label: String,
    side: SheetSide,
}
pub fn sheet(open: RwSignal<bool>, label: impl Into<String>) -> SheetBuilder {
    SheetBuilder {
        open,
        label: label.into(),
        side: SheetSide::Right,
    }
}
impl SheetBuilder {
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let open = self.open;
        super::dialog::modal_surface(
            open,
            self.label,
            "dialog",
            "sheet-content",
            sheet_style().base().classes(),
        )
        .attr("data-side", self.side.as_str())
        .child(child)
    }
}
