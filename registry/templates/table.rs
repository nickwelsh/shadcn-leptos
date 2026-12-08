use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub table_style {
        slots: {
            base: "{{table.Table.TablePrimitive1}}",
            header: "{{table.TableHeader.TableHeaderPrimitive1}}",
            body: "{{table.TableBody.TableBodyPrimitive1}} empty:h-24 empty:text-center",
            footer: "{{table.TableFooter.TableFooterPrimitive1}}",
            row: "{{table.TableRow.RowPrimitive1}}",
            head: "{{table.TableHead.ColumnPrimitive1}}",
            cell: "{{table.TableCell.CellPrimitive1}}",
            caption: "{{table.TableCaption.figcaption1}}",
            container: "{{table.Table.div1}}",
        },
    }
}

pub fn table() -> html::HtmlElement<html::Table, impl leptos::attr::Attribute, ()> {
    html::table()
        .attr("data-slot", "table")
        .class(table_style().base().classes())
}

pub fn table_header() -> html::HtmlElement<html::Thead, impl leptos::attr::Attribute, ()> {
    html::thead()
        .attr("data-slot", "table-header")
        .class(table_style().header().classes())
}

pub fn table_body() -> html::HtmlElement<html::Tbody, impl leptos::attr::Attribute, ()> {
    html::tbody()
        .attr("data-slot", "table-body")
        .class(table_style().body().classes())
}

pub fn table_footer() -> html::HtmlElement<html::Tfoot, impl leptos::attr::Attribute, ()> {
    html::tfoot()
        .attr("data-slot", "table-footer")
        .class(table_style().footer().classes())
}

pub fn table_row() -> html::HtmlElement<html::Tr, impl leptos::attr::Attribute, ()> {
    html::tr()
        .attr("data-slot", "table-row")
        .class(table_style().row().classes())
}

pub fn table_head() -> html::HtmlElement<html::Th, impl leptos::attr::Attribute, ()> {
    html::th()
        .attr("data-slot", "table-head")
        .class(table_style().head().classes())
}

pub fn table_cell() -> html::HtmlElement<html::Td, impl leptos::attr::Attribute, ()> {
    html::td()
        .attr("data-slot", "table-cell")
        .class(table_style().cell().classes())
}

pub fn table_caption() -> html::HtmlElement<html::Caption, impl leptos::attr::Attribute, ()> {
    html::caption()
        .attr("data-slot", "table-caption")
        .class(table_style().caption().classes())
}

/// Caption a figure containing the table container, instead of the native table itself.
pub fn table_figure_caption()
-> html::HtmlElement<html::Figcaption, impl leptos::attr::Attribute, ()> {
    html::figcaption()
        .attr("data-slot", "table-caption")
        .class(table_style().caption().classes())
}

pub fn table_container() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "table-container")
        .class(table_style().container().classes())
}
