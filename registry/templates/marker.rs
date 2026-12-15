use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub marker_style {
        slots: {
            base: "{{marker.Marker.div1}}",
            icon: "{{marker.MarkerIcon.span1}}",
            content: "{{marker.MarkerContent.span1}}",
        },
        variants: {
            variant: {
                Default => { base: "{{marker.markerVariants.variant.default}}" },
                Separator => { base: "{{marker.markerVariants.variant.separator}}" },
                Border => { base: "{{marker.markerVariants.variant.border}}" },
            },
        },
        defaults: { variant: Default },
    }
}

pub use marker_style::Variant as MarkerVariant;
pub struct MarkerBuilder {
    variant: MarkerVariant,
}
pub fn marker() -> MarkerBuilder {
    MarkerBuilder {
        variant: MarkerVariant::Default,
    }
}
impl MarkerBuilder {
    pub fn variant(mut self, value: MarkerVariant) -> Self {
        self.variant = value;
        self
    }

    /// Apply the recipe to the supplied root, without inserting a wrapper.
    pub fn on<E: leptos::html::ElementType, A: leptos::attr::Attribute>(
        self,
        root: html::HtmlElement<E, A, ()>,
    ) -> html::HtmlElement<E, impl leptos::attr::Attribute, ()> {
        root.attr("data-slot", "marker")
            .attr("data-variant", self.variant.as_str())
            .class(marker_style().variant(self.variant).base().classes())
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = marker_style().variant(self.variant).base().classes();
        html::div()
            .attr("data-slot", "marker")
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

pub fn marker_icon() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    marker_icon_with_class(None)
}

fn marker_icon_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = marker_style().icon().classes();
    html::span()
        .attr("data-slot", "marker-icon")
        .attr("aria-hidden", "true")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn marker_content() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    marker_content_with_class(None)
}

fn marker_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = marker_style().content().classes();
    html::span()
        .attr("data-slot", "marker-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Marker(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<MarkerVariant>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = marker();
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn MarkerIcon(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    marker_icon_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn MarkerContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    marker_content_with_class(class).child(children.map(|children| children()))
}
