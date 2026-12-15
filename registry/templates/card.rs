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
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = card_style().size(self.size).base().classes();
        html::div()
            .attr("data-slot", "card")
            .attr("data-size", self.size.as_str())
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn card_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    card_header_with_class(None)
}

fn card_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = card_style().header().classes();
    html::div()
        .attr("data-slot", "card-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn card_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    card_title_with_class(None)
}

fn card_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = card_style().title().classes();
    html::div()
        .attr("data-slot", "card-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn card_description() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    card_description_with_class(None)
}

fn card_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = card_style().description().classes();
    html::div()
        .attr("data-slot", "card-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn card_action() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    card_action_with_class(None)
}

fn card_action_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = card_style().action().classes();
    html::div()
        .attr("data-slot", "card-action")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn card_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    card_content_with_class(None)
}

fn card_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = card_style().content().classes();
    html::div()
        .attr("data-slot", "card-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn card_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    card_footer_with_class(None)
}

fn card_footer_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = card_style().footer().classes();
    html::div()
        .attr("data-slot", "card-footer")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Card(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] size: Option<CardSize>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = card();
    if let Some(size) = size {
        builder = builder.size(size);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn CardHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    card_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CardTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    card_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CardDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    card_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CardAction(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    card_action_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CardContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    card_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CardFooter(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    card_footer_with_class(class).child(children.map(|children| children()))
}
