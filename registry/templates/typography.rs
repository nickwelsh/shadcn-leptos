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
    h1_with_class(None)
}

fn h1_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::H1, impl leptos::attr::Attribute, ()> {
    let base = typography_style().h1().classes();
    html::h1()
        .attr("data-slot", "h1")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn h2() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    h2_with_class(None)
}

fn h2_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    let base = typography_style().h2().classes();
    html::h2()
        .attr("data-slot", "h2")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn h3() -> html::HtmlElement<html::H3, impl leptos::attr::Attribute, ()> {
    h3_with_class(None)
}

fn h3_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::H3, impl leptos::attr::Attribute, ()> {
    let base = typography_style().h3().classes();
    html::h3()
        .attr("data-slot", "h3")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn h4() -> html::HtmlElement<html::H4, impl leptos::attr::Attribute, ()> {
    h4_with_class(None)
}

fn h4_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::H4, impl leptos::attr::Attribute, ()> {
    let base = typography_style().h4().classes();
    html::h4()
        .attr("data-slot", "h4")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn p() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    p_with_class(None)
}

fn p_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    let base = typography_style().p().classes();
    html::p().attr("data-slot", "p").class(move || match class {
        Some(class) => tailwind_variants::cn!(&base, class.get()),
        None => base.clone(),
    })
}

pub fn blockquote() -> html::HtmlElement<html::Blockquote, impl leptos::attr::Attribute, ()> {
    blockquote_with_class(None)
}

fn blockquote_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Blockquote, impl leptos::attr::Attribute, ()> {
    let base = typography_style().blockquote().classes();
    html::blockquote()
        .attr("data-slot", "blockquote")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn list() -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    list_with_class(None)
}

fn list_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    let base = typography_style().list().classes();
    html::ul()
        .attr("data-slot", "list")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn inline_code() -> html::HtmlElement<html::Code, impl leptos::attr::Attribute, ()> {
    inline_code_with_class(None)
}

fn inline_code_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Code, impl leptos::attr::Attribute, ()> {
    let base = typography_style().inline_code().classes();
    html::code()
        .attr("data-slot", "inline-code")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn lead() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    lead_with_class(None)
}

fn lead_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    let base = typography_style().lead().classes();
    html::p()
        .attr("data-slot", "lead")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn large() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    large_with_class(None)
}

fn large_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = typography_style().large().classes();
    html::div()
        .attr("data-slot", "large")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn small() -> html::HtmlElement<html::Small, impl leptos::attr::Attribute, ()> {
    small_with_class(None)
}

fn small_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Small, impl leptos::attr::Attribute, ()> {
    let base = typography_style().small().classes();
    html::small()
        .attr("data-slot", "small")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn muted() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    muted_with_class(None)
}

fn muted_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    let base = typography_style().muted().classes();
    html::p()
        .attr("data-slot", "muted")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn table_container() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    table_container_with_class(None)
}

fn table_container_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = typography_style().table_container().classes();
    html::div().class(move || match class {
        Some(class) => tailwind_variants::cn!(&base, class.get()),
        None => base.clone(),
    })
}
pub fn table() -> html::HtmlElement<html::Table, impl leptos::attr::Attribute, ()> {
    table_with_class(None)
}

fn table_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Table, impl leptos::attr::Attribute, ()> {
    let base = typography_style().table().classes();
    html::table().class(move || match class {
        Some(class) => tailwind_variants::cn!(&base, class.get()),
        None => base.clone(),
    })
}
pub fn table_row() -> html::HtmlElement<html::Tr, impl leptos::attr::Attribute, ()> {
    table_row_with_class(None)
}

fn table_row_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Tr, impl leptos::attr::Attribute, ()> {
    let base = typography_style().table_row().classes();
    html::tr().class(move || match class {
        Some(class) => tailwind_variants::cn!(&base, class.get()),
        None => base.clone(),
    })
}
pub fn table_head() -> html::HtmlElement<html::Th, impl leptos::attr::Attribute, ()> {
    table_head_with_class(None)
}

fn table_head_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Th, impl leptos::attr::Attribute, ()> {
    let base = typography_style().table_head().classes();
    html::th().class(move || match class {
        Some(class) => tailwind_variants::cn!(&base, class.get()),
        None => base.clone(),
    })
}
pub fn table_cell() -> html::HtmlElement<html::Td, impl leptos::attr::Attribute, ()> {
    table_cell_with_class(None)
}

fn table_cell_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Td, impl leptos::attr::Attribute, ()> {
    let base = typography_style().table_cell().classes();
    html::td().class(move || match class {
        Some(class) => tailwind_variants::cn!(&base, class.get()),
        None => base.clone(),
    })
}

#[leptos::component]
pub fn H1(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    h1_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn H2(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    h2_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn H3(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    h3_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn H4(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    h4_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn P(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    p_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Blockquote(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    blockquote_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn List(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    list_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn InlineCode(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    inline_code_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Lead(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    lead_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Large(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    large_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Small(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    small_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Muted(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    muted_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableContainer(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_container_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Table(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableRow(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_row_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableHead(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_head_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableCell(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_cell_with_class(class).child(children.map(|children| children()))
}
