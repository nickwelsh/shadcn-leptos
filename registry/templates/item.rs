use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub item_style {
        slots: {
            group: "{{item.ItemGroup.div1}}",
            separator: "{{separator.Separator.SeparatorPrimitive1}} {{item.ItemSeparator.Separator1}}",
            base: "{{item.Item.Element1}}",
            media: "{{item.ItemMedia.div1}}",
            content: "{{item.ItemContent.div1}}",
            title: "{{item.ItemTitle.div1}}",
            description: "{{item.ItemDescription.p1}}",
            actions: "{{item.ItemActions.div1}}",
            header: "{{item.ItemHeader.div1}}",
            footer: "{{item.ItemFooter.div1}}",
        },
        variants: {
            variant: {
                Default => { base: "{{item.itemVariants.variant.default}}" },
                Outline => { base: "{{item.itemVariants.variant.outline}}" },
                Muted => { base: "{{item.itemVariants.variant.muted}}" },
            },
            size: {
                Default => { base: "{{item.itemVariants.size.default}}" },
                Sm => { base: "{{item.itemVariants.size.sm}}" },
                Xs => { base: "{{item.itemVariants.size.xs}}" },
            },
            media_variant: {
                Default => { media: "{{item.itemMediaVariants.variant.default}}" },
                Icon => { media: "{{item.itemMediaVariants.variant.icon}}" },
                Image => { media: "{{item.itemMediaVariants.variant.image}}" },
            },
        },
        defaults: { variant: Default, size: Default, media_variant: Default },
    }
}

pub fn item_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("role", "list")
        .attr("data-slot", "item-group")
        .class(item_style().group().classes())
}

pub fn item_separator() -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    html::hr()
        .attr("data-slot", "item-separator")
        .attr("role", "separator")
        .class(item_style().separator().classes())
}

pub use item_style::Size as ItemSize;
pub use item_style::Variant as ItemVariant;
pub struct ItemBuilder {
    variant: ItemVariant,
    size: ItemSize,
}
pub fn item() -> ItemBuilder {
    ItemBuilder {
        variant: ItemVariant::Default,
        size: ItemSize::Default,
    }
}
impl ItemBuilder {
    /// Use the same recipe on a real navigable link without an extra wrapper.
    pub fn href(
        self,
        href: impl Into<String>,
    ) -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
        html::a()
            .href(href.into())
            .attr("data-slot", "item")
            .attr("data-variant", self.variant.as_str())
            .attr("data-size", self.size.as_str())
            .class(
                item_style()
                    .variant(self.variant)
                    .size(self.size)
                    .base()
                    .classes(),
            )
    }
    pub fn variant(mut self, value: ItemVariant) -> Self {
        self.variant = value;
        self
    }
    pub fn size(mut self, value: ItemSize) -> Self {
        self.size = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        html::div()
            .attr("data-slot", "item")
            .attr("data-variant", self.variant.as_str())
            .attr("data-size", self.size.as_str())
            .class(
                item_style()
                    .variant(self.variant)
                    .size(self.size)
                    .base()
                    .classes(),
            )
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub use item_style::MediaVariant as ItemMediaVariant;
pub struct ItemMediaBuilder {
    variant: ItemMediaVariant,
}
pub fn item_media() -> ItemMediaBuilder {
    ItemMediaBuilder {
        variant: ItemMediaVariant::Default,
    }
}
impl ItemMediaBuilder {
    pub fn variant(mut self, value: ItemMediaVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        html::div()
            .attr("data-slot", "item-media")
            .attr("data-variant", self.variant.as_str())
            .class(item_style().media_variant(self.variant).media().classes())
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn item_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "item-content")
        .class(item_style().content().classes())
}

pub fn item_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "item-title")
        .class(item_style().title().classes())
}

pub fn item_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    html::p()
        .attr("data-slot", "item-description")
        .class(item_style().description().classes())
}

pub fn item_actions() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "item-actions")
        .class(item_style().actions().classes())
}

pub fn item_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "item-header")
        .class(item_style().header().classes())
}

pub fn item_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "item-footer")
        .class(item_style().footer().classes())
}
