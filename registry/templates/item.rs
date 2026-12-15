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
    item_group_with_class(None)
}

fn item_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = item_style().group().classes();
    html::div()
        .attr("role", "list")
        .attr("data-slot", "item-group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn item_separator() -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    item_separator_with_class(None)
}

fn item_separator_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    let base = item_style().separator().classes();
    html::hr()
        .attr("data-slot", "item-separator")
        .attr("role", "separator")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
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
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = item_style()
            .variant(self.variant)
            .size(self.size)
            .base()
            .classes();
        html::div()
            .attr("data-slot", "item")
            .attr("data-variant", self.variant.as_str())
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
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = item_style().media_variant(self.variant).media().classes();
        html::div()
            .attr("data-slot", "item-media")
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

pub fn item_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    item_content_with_class(None)
}

fn item_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = item_style().content().classes();
    html::div()
        .attr("data-slot", "item-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn item_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    item_title_with_class(None)
}

fn item_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = item_style().title().classes();
    html::div()
        .attr("data-slot", "item-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn item_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    item_description_with_class(None)
}

fn item_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    let base = item_style().description().classes();
    html::p()
        .attr("data-slot", "item-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn item_actions() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    item_actions_with_class(None)
}

fn item_actions_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = item_style().actions().classes();
    html::div()
        .attr("data-slot", "item-actions")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn item_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    item_header_with_class(None)
}

fn item_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = item_style().header().classes();
    html::div()
        .attr("data-slot", "item-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn item_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    item_footer_with_class(None)
}

fn item_footer_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = item_style().footer().classes();
    html::div()
        .attr("data-slot", "item-footer")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn ItemGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    item_group_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ItemSeparator(#[prop(optional, into)] class: Option<Signal<String>>) -> impl IntoView {
    item_separator_with_class(class)
}

#[leptos::component]
pub fn Item(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<ItemVariant>,
    #[prop(optional)] size: Option<ItemSize>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = item();
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn ItemMedia(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<ItemMediaVariant>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = item_media();
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn ItemContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    item_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ItemTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    item_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ItemDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    item_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ItemActions(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    item_actions_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ItemHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    item_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ItemFooter(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    item_footer_with_class(class).child(children.map(|children| children()))
}
