use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub badge_style {
        slots: {
            base: "{{badge.Badge.span1}}",
        },
        variants: {
            variant: {
                Default => { base: "{{badge.badgeVariants.variant.default}}" },
                Secondary => { base: "{{badge.badgeVariants.variant.secondary}}" },
                Destructive => { base: "{{badge.badgeVariants.variant.destructive}}" },
                Outline => { base: "{{badge.badgeVariants.variant.outline}}" },
                Ghost => { base: "{{badge.badgeVariants.variant.ghost}}" },
                Link => { base: "{{badge.badgeVariants.variant.link}}" },
            },
        },
        defaults: { variant: Default },
    }
}

pub use badge_style::Variant as BadgeVariant;
pub struct BadgeBuilder {
    variant: BadgeVariant,
}
pub fn badge() -> BadgeBuilder {
    BadgeBuilder {
        variant: BadgeVariant::Default,
    }
}
impl BadgeBuilder {
    pub fn variant(mut self, value: BadgeVariant) -> Self {
        self.variant = value;
        self
    }

    /// Apply the recipe to the supplied root, without inserting a wrapper.
    pub fn on<E: leptos::html::ElementType, A: leptos::attr::Attribute>(
        self,
        root: html::HtmlElement<E, A, ()>,
    ) -> html::HtmlElement<E, impl leptos::attr::Attribute, ()> {
        root.attr("data-slot", "badge")
            .attr("data-variant", self.variant.as_str())
            .class(badge_style().variant(self.variant).base().classes())
    }

    pub fn element(self) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
        let base = badge_style().variant(self.variant).base().classes();
        html::span()
            .attr("data-slot", "badge")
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

#[leptos::component]
pub fn Badge(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<BadgeVariant>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = badge();
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}
