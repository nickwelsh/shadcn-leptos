use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub card_style {
        slots: {
            base: "{{card.Card.div1}}",
            header: "{{card.CardHeader.div1}}",
            title: "{{card.CardTitle.div1}}",
            description: "{{card.CardDescription.div1}}",
            action: "{{card.CardAction.div1}}",
            content: "{{card.CardContent.div1}}",
            footer: "{{card.CardFooter.div1}}",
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

pub use card_style::Size as CardSize;
pub struct CardBuilder {
    size: CardSize,
}
pub fn card() -> CardBuilder {
    CardBuilder {
        size: CardSize::Default,
    }
}
impl CardBuilder {
    pub fn size(mut self, value: CardSize) -> Self {
        self.size = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        html::div()
            .attr("data-slot", "card")
            .attr("data-size", self.size.as_str())
            .class(card_style().size(self.size).base().classes())
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn card_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "card-header")
        .class(card_style().header().classes())
}

pub fn card_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "card-title")
        .class(card_style().title().classes())
}

pub fn card_description() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "card-description")
        .class(card_style().description().classes())
}

pub fn card_action() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "card-action")
        .class(card_style().action().classes())
}

pub fn card_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "card-content")
        .class(card_style().content().classes())
}

pub fn card_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "card-footer")
        .class(card_style().footer().classes())
}
