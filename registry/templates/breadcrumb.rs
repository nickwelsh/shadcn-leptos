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
    html::nav()
        .attr("aria-label", "breadcrumb")
        .attr("data-slot", "breadcrumb")
        .class(breadcrumb_style().base().classes())
}

pub fn breadcrumb_list() -> html::HtmlElement<html::Ol, impl leptos::attr::Attribute, ()> {
    html::ol()
        .attr("data-slot", "breadcrumb-list")
        .attr("aria-label", "Breadcrumbs")
        .class(breadcrumb_style().list().classes())
}

pub fn breadcrumb_item() -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    html::li()
        .attr("data-slot", "breadcrumb-item")
        .class(breadcrumb_style().item().classes())
}

pub fn breadcrumb_link() -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    html::a()
        .attr("data-slot", "breadcrumb-link")
        .class(breadcrumb_style().link().classes())
}

pub fn breadcrumb_page() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    html::span()
        .attr("data-slot", "breadcrumb-page")
        .attr("role", "link")
        .attr("aria-disabled", "true")
        .attr("aria-current", "page")
        .class(breadcrumb_style().page().classes())
}

pub fn breadcrumb_ellipsis() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    html::span()
        .attr("data-slot", "breadcrumb-ellipsis")
        .attr("role", "presentation")
        .attr("aria-hidden", "true")
        .class(breadcrumb_style().ellipsis().classes())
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
