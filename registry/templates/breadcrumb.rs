use super::icons::BREADCRUMB_MORE;
use super::icons::BREADCRUMB_SEPARATOR;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub breadcrumb_style {
        slots: {
            base: "{{breadcrumb.Breadcrumb.nav1}}",
            list: "{{breadcrumb.BreadcrumbList.BreadcrumbsPrimitive1}}",
            item: "{{breadcrumb.BreadcrumbItem.BreadcrumbPrimitive1}}",
            link: "{{breadcrumb.BreadcrumbLink.LinkPrimitive1}}",
            page: "{{breadcrumb.BreadcrumbPage.span1}}",
            ellipsis: "{{breadcrumb.BreadcrumbEllipsis.span1}}",
            separator: "{{breadcrumb.BreadcrumbItem.span1}}",
        },
    }
}

pub fn breadcrumb() -> html::HtmlElement<html::Nav, impl leptos::attr::Attribute, ()> {
    breadcrumb_with_class(None)
}

fn breadcrumb_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Nav, impl leptos::attr::Attribute, ()> {
    let base = breadcrumb_style().base().classes();
    html::nav()
        .attr("aria-label", "breadcrumb")
        .attr("data-slot", "breadcrumb")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn breadcrumb_list() -> html::HtmlElement<html::Ol, impl leptos::attr::Attribute, ()> {
    breadcrumb_list_with_class(None)
}

fn breadcrumb_list_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Ol, impl leptos::attr::Attribute, ()> {
    let base = breadcrumb_style().list().classes();
    html::ol()
        .attr("data-slot", "breadcrumb-list")
        .attr("aria-label", "Breadcrumbs")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn breadcrumb_item() -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    breadcrumb_item_with_class(None)
}

fn breadcrumb_item_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    let base = breadcrumb_style().item().classes();
    html::li()
        .attr("data-slot", "breadcrumb-item")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn breadcrumb_link() -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    breadcrumb_link_with_class(None)
}

fn breadcrumb_link_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    let base = breadcrumb_style().link().classes();
    html::a()
        .attr("data-slot", "breadcrumb-link")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn breadcrumb_page() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    breadcrumb_page_with_class(None)
}

fn breadcrumb_page_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = breadcrumb_style().page().classes();
    html::span()
        .attr("data-slot", "breadcrumb-page")
        .attr("role", "link")
        .attr("aria-disabled", "true")
        .attr("aria-current", "page")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn breadcrumb_ellipsis() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    breadcrumb_ellipsis_with_class(None)
}

fn breadcrumb_ellipsis_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = breadcrumb_style().ellipsis().classes();
    html::span()
        .attr("data-slot", "breadcrumb-ellipsis")
        .attr("role", "presentation")
        .attr("aria-hidden", "true")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn breadcrumb_separator() -> impl IntoView {
    html::span()
        .attr("data-slot", "breadcrumb-separator")
        .attr("aria-hidden", "true")
        .attr("role", "presentation")
        .class(breadcrumb_style().separator().classes())
        .child(icon(BREADCRUMB_SEPARATOR, String::new()))
}

pub fn breadcrumb_more() -> impl IntoView {
    breadcrumb_ellipsis().child((
        icon(BREADCRUMB_MORE, String::new()),
        html::span().class("sr-only").child("More"),
    ))
}

/// A collection entry. The last entry is always the current page, even when it
/// has an href; preceding entries get a separator inside their list item.
pub struct BreadcrumbEntry {
    pub label: String,
    pub href: Option<String>,
}
impl BreadcrumbEntry {
    pub fn new(label: impl Into<String>, href: Option<String>) -> Self {
        Self {
            label: label.into(),
            href,
        }
    }
}

pub fn breadcrumb_collection(entries: impl IntoIterator<Item = BreadcrumbEntry>) -> impl IntoView {
    let entries: Vec<_> = entries.into_iter().collect();
    let len = entries.len();
    breadcrumb().child(
        breadcrumb_list().child(
            entries
                .into_iter()
                .enumerate()
                .map(|(index, entry)| {
                    let current = index + 1 == len;
                    let content = if current {
                        // Aria collections keep the link recipe for the current
                        // item; the explicit page helper remains foreground.
                        breadcrumb_link()
                            .attr("role", "link")
                            .attr("aria-disabled", "true")
                            .attr("aria-current", "page")
                            .child(entry.label)
                            .into_any()
                    } else {
                        breadcrumb_link()
                            .attr("href", entry.href)
                            .child(entry.label)
                            .into_any()
                    };
                    breadcrumb_item().child((content, (!current).then(breadcrumb_separator)))
                })
                .collect_view(),
        ),
    )
}

#[leptos::component]
pub fn Breadcrumb(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    breadcrumb_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn BreadcrumbList(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    breadcrumb_list_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn BreadcrumbItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    breadcrumb_item_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn BreadcrumbLink(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    breadcrumb_link_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn BreadcrumbPage(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    breadcrumb_page_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn BreadcrumbEllipsis(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    breadcrumb_ellipsis_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn BreadcrumbSeparator() -> impl IntoView {
    breadcrumb_separator()
}

#[leptos::component]
pub fn BreadcrumbMore() -> impl IntoView {
    breadcrumb_more()
}

#[leptos::component]
pub fn BreadcrumbCollection(entries: Vec<BreadcrumbEntry>) -> impl IntoView {
    breadcrumb_collection(entries)
}
