use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub empty_style {
        slots: {
            base: "{{empty.Empty.div1}}",
            header: "{{empty.EmptyHeader.div1}}",
            media: "{{empty.EmptyMedia.div1}}",
            title: "{{empty.EmptyTitle.div1}}",
            description: "{{empty.EmptyDescription.div1}}",
            content: "{{empty.EmptyContent.div1}}",
        },
        variants: {
            variant: {
                Default => { media: "{{empty.emptyMediaVariants.variant.default}}" },
                Icon => { media: "{{empty.emptyMediaVariants.variant.icon}}" },
            },
        },
        defaults: { variant: Default },
    }
}

pub fn empty() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "empty")
        .class(empty_style().base().classes())
}

pub fn empty_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "empty-header")
        .class(empty_style().header().classes())
}

pub use empty_style::Variant as EmptyMediaVariant;
pub struct EmptyMediaBuilder {
    variant: EmptyMediaVariant,
}
pub fn empty_media() -> EmptyMediaBuilder {
    EmptyMediaBuilder {
        variant: EmptyMediaVariant::Default,
    }
}
impl EmptyMediaBuilder {
    pub fn variant(mut self, value: EmptyMediaVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        html::div()
            .attr("data-slot", "empty-icon")
            .attr("data-variant", self.variant.as_str())
            .class(empty_style().variant(self.variant).media().classes())
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn empty_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "empty-title")
        .class(empty_style().title().classes())
}

pub fn empty_description() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "empty-description")
        .class(empty_style().description().classes())
}

pub fn empty_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "empty-content")
        .class(empty_style().content().classes())
}
