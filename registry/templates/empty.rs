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
    empty_with_class(None)
}

fn empty_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = empty_style().base().classes();
    html::div()
        .attr("data-slot", "empty")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn empty_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    empty_header_with_class(None)
}

fn empty_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = empty_style().header().classes();
    html::div()
        .attr("data-slot", "empty-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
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
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = empty_style().variant(self.variant).media().classes();
        html::div()
            .attr("data-slot", "empty-icon")
            .attr("data-variant", self.variant.as_str())
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn empty_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    empty_title_with_class(None)
}

fn empty_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = empty_style().title().classes();
    html::div()
        .attr("data-slot", "empty-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn empty_description() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    empty_description_with_class(None)
}

fn empty_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = empty_style().description().classes();
    html::div()
        .attr("data-slot", "empty-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn empty_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    empty_content_with_class(None)
}

fn empty_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = empty_style().content().classes();
    html::div()
        .attr("data-slot", "empty-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Empty(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    empty_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn EmptyHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    empty_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn EmptyMedia(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<EmptyMediaVariant>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = empty_media();
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn EmptyTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    empty_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn EmptyDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    empty_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn EmptyContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    empty_content_with_class(class).child(children.map(|children| children()))
}
