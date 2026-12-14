use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub typography_style {
        slots: {
            h1: "scroll-m-20 text-center text-4xl font-extrabold tracking-tight text-balance",
            h2: "scroll-m-20 border-b pb-2 text-3xl font-semibold tracking-tight first:mt-0",
            h3: "scroll-m-20 text-2xl font-semibold tracking-tight",
            h4: "scroll-m-20 text-xl font-semibold tracking-tight",
            p: "leading-7 [&:not(:first-child)]:mt-6",
            blockquote: "mt-6 border-l-2 pl-6 italic",
            list: "my-6 ml-6 list-disc [&>li]:mt-2",
            inline_code: "relative rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm font-semibold",
            lead: "text-muted-foreground text-xl",
            large: "text-lg font-semibold",
            small: "text-sm leading-none font-medium",
            muted: "text-muted-foreground text-sm",
            table_container: "my-6 w-full overflow-y-auto",
            table: "w-full",
            table_row: "m-0 border-t p-0 even:bg-muted",
            table_head: "border px-4 py-2 text-left font-bold [&[align=center]]:text-center [&[align=right]]:text-right",
            table_cell: "border px-4 py-2 text-left [&[align=center]]:text-center [&[align=right]]:text-right",
        },
    }
}

pub fn h1() -> html::HtmlElement<html::H1, impl leptos::attr::Attribute, ()> {
    html::h1()
        .attr("data-slot", "h1")
        .class(typography_style().h1().classes())
}

pub fn h2() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    html::h2()
        .attr("data-slot", "h2")
        .class(typography_style().h2().classes())
}

pub fn h3() -> html::HtmlElement<html::H3, impl leptos::attr::Attribute, ()> {
    html::h3()
        .attr("data-slot", "h3")
        .class(typography_style().h3().classes())
}

pub fn h4() -> html::HtmlElement<html::H4, impl leptos::attr::Attribute, ()> {
    html::h4()
        .attr("data-slot", "h4")
        .class(typography_style().h4().classes())
}

pub fn p() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    html::p()
        .attr("data-slot", "p")
        .class(typography_style().p().classes())
}

pub fn blockquote() -> html::HtmlElement<html::Blockquote, impl leptos::attr::Attribute, ()> {
    html::blockquote()
        .attr("data-slot", "blockquote")
        .class(typography_style().blockquote().classes())
}

pub fn list() -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    html::ul()
        .attr("data-slot", "list")
        .class(typography_style().list().classes())
}

pub fn inline_code() -> html::HtmlElement<html::Code, impl leptos::attr::Attribute, ()> {
    html::code()
        .attr("data-slot", "inline-code")
        .class(typography_style().inline_code().classes())
}

pub fn lead() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    html::p()
        .attr("data-slot", "lead")
        .class(typography_style().lead().classes())
}

pub fn large() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "large")
        .class(typography_style().large().classes())
}

pub fn small() -> html::HtmlElement<html::Small, impl leptos::attr::Attribute, ()> {
    html::small()
        .attr("data-slot", "small")
        .class(typography_style().small().classes())
}

pub fn muted() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    html::p()
        .attr("data-slot", "muted")
        .class(typography_style().muted().classes())
}

pub fn table_container() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div().class(typography_style().table_container().classes())
}
pub fn table() -> html::HtmlElement<html::Table, impl leptos::attr::Attribute, ()> {
    html::table().class(typography_style().table().classes())
}
pub fn table_row() -> html::HtmlElement<html::Tr, impl leptos::attr::Attribute, ()> {
    html::tr().class(typography_style().table_row().classes())
}
pub fn table_head() -> html::HtmlElement<html::Th, impl leptos::attr::Attribute, ()> {
    html::th().class(typography_style().table_head().classes())
}
pub fn table_cell() -> html::HtmlElement<html::Td, impl leptos::attr::Attribute, ()> {
    html::td().class(typography_style().table_cell().classes())
}
