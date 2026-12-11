use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub bubble_style {
        slots: {
            group: "{{bubble.BubbleGroup.div1}}",
            base: "{{bubble.Bubble.div1}}",
            content: "{{bubble.BubbleContent.div1}}",
            reactions: "{{bubble.BubbleReactions.div1}}",
        },
        variants: {
            variant: {
                Default => { base: "{{bubble.bubbleVariants.variant.default}}" },
                Secondary => { base: "{{bubble.bubbleVariants.variant.secondary}}" },
                Muted => { base: "{{bubble.bubbleVariants.variant.muted}}" },
                Tinted => { base: "{{bubble.bubbleVariants.variant.tinted}}" },
                Outline => { base: "{{bubble.bubbleVariants.variant.outline}}" },
                Ghost => { base: "{{bubble.bubbleVariants.variant.ghost}}" },
                Destructive => { base: "{{bubble.bubbleVariants.variant.destructive}}" },
            },
            align: {
                Start => { base: "" },
                End => { base: "" },
            },
            side: {
                Top => { reactions: "{{bubble.bubbleReactionsVariants.side.top}}" },
                Bottom => { reactions: "{{bubble.bubbleReactionsVariants.side.bottom}}" },
            },
            reactions_align: {
                Start => { reactions: "{{bubble.bubbleReactionsVariants.align.start}}" },
                End => { reactions: "{{bubble.bubbleReactionsVariants.align.end}}" },
            },
        },
        defaults: { variant: Default, align: Start, side: Bottom, reactions_align: End },
    }
}

pub fn bubble_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "bubble-group")
        .class(bubble_style().group().classes())
}

pub use bubble_style::Align as BubbleAlign;
pub use bubble_style::Variant as BubbleVariant;
pub struct BubbleBuilder {
    variant: BubbleVariant,
    align: BubbleAlign,
}
pub fn bubble() -> BubbleBuilder {
    BubbleBuilder {
        variant: BubbleVariant::Default,
        align: BubbleAlign::Start,
    }
}
impl BubbleBuilder {
    pub fn variant(mut self, value: BubbleVariant) -> Self {
        self.variant = value;
        self
    }
    pub fn align(mut self, value: BubbleAlign) -> Self {
        self.align = value;
        self
    }

    pub fn on<E: leptos::html::ElementType, A: leptos::attr::Attribute>(
        self,
        root: html::HtmlElement<E, A, ()>,
    ) -> html::HtmlElement<E, impl leptos::attr::Attribute, ()> {
        root.attr("data-slot", "bubble")
            .attr("data-variant", self.variant.as_str())
            .attr("data-align", self.align.as_str())
            .class(
                bubble_style()
                    .variant(self.variant)
                    .align(self.align)
                    .base()
                    .classes(),
            )
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        html::div()
            .attr("data-slot", "bubble")
            .attr("data-variant", self.variant.as_str())
            .attr("data-align", self.align.as_str())
            .class(
                bubble_style()
                    .variant(self.variant)
                    .align(self.align)
                    .base()
                    .classes(),
            )
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn bubble_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "bubble-content")
        .class(bubble_style().content().classes())
}

pub fn bubble_content_on<E: leptos::html::ElementType, A: leptos::attr::Attribute>(
    root: html::HtmlElement<E, A, ()>,
) -> html::HtmlElement<E, impl leptos::attr::Attribute, ()> {
    root.attr("data-slot", "bubble-content")
        .class(bubble_style().content().classes())
}

pub fn bubble_group_on<E: leptos::html::ElementType, A: leptos::attr::Attribute>(
    root: html::HtmlElement<E, A, ()>,
) -> html::HtmlElement<E, impl leptos::attr::Attribute, ()> {
    root.attr("data-slot", "bubble-group")
        .class(bubble_style().group().classes())
}

pub use bubble_style::ReactionsAlign as BubbleReactionsAlign;
pub use bubble_style::Side as BubbleReactionsSide;
pub struct BubbleReactionsBuilder {
    side: BubbleReactionsSide,
    align: BubbleReactionsAlign,
}
pub fn bubble_reactions() -> BubbleReactionsBuilder {
    BubbleReactionsBuilder {
        side: BubbleReactionsSide::Bottom,
        align: BubbleReactionsAlign::End,
    }
}
impl BubbleReactionsBuilder {
    pub fn side(mut self, value: BubbleReactionsSide) -> Self {
        self.side = value;
        self
    }
    pub fn align(mut self, value: BubbleReactionsAlign) -> Self {
        self.align = value;
        self
    }

    pub fn on<E: leptos::html::ElementType, A: leptos::attr::Attribute>(
        self,
        root: html::HtmlElement<E, A, ()>,
    ) -> html::HtmlElement<E, impl leptos::attr::Attribute, ()> {
        root.attr("data-slot", "bubble-reactions")
            .attr("data-side", self.side.as_str())
            .attr("data-align", self.align.as_str())
            .class(
                bubble_style()
                    .side(self.side)
                    .reactions_align(self.align)
                    .reactions()
                    .classes(),
            )
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        html::div()
            .attr("data-slot", "bubble-reactions")
            .attr("data-side", self.side.as_str())
            .attr("data-align", self.align.as_str())
            .class(
                bubble_style()
                    .side(self.side)
                    .reactions_align(self.align)
                    .reactions()
                    .classes(),
            )
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}
