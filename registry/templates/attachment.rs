use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub attachment_style {
        slots: {
            base: "{{attachment.Attachment.div1}}",
            media: "{{attachment.AttachmentMedia.div1}}",
            content: "{{attachment.AttachmentContent.div1}}",
            title: "{{attachment.AttachmentTitle.span1}}",
            description: "{{attachment.AttachmentDescription.span1}}",
            actions: "{{attachment.AttachmentActions.div1}}",
            action: "{{button.base}} {{button.variant.ghost}} {{button.size.icon-xs}} {{attachment.AttachmentAction.Button1}}",
            configurable_action: "{{button.base}} {{attachment.AttachmentAction.Button1}}",
            trigger: "{{attachment.AttachmentTrigger.button1}}",
            group: "{{attachment.AttachmentGroup.div1}}",
        },
        variants: {
            action_variant: {
                Default => { configurable_action: "{{button.variant.default}}" },
                Outline => { configurable_action: "{{button.variant.outline}}" },
                Secondary => { configurable_action: "{{button.variant.secondary}}" },
                Ghost => { configurable_action: "{{button.variant.ghost}}" },
                Destructive => { configurable_action: "{{button.variant.destructive}}" },
                Link => { configurable_action: "{{button.variant.link}}" },
            },
            action_size: {
                Default => { configurable_action: "{{button.size.default}}" },
                Xs => { configurable_action: "{{button.size.xs}}" },
                Sm => { configurable_action: "{{button.size.sm}}" },
                Lg => { configurable_action: "{{button.size.lg}}" },
                Icon => { configurable_action: "{{button.size.icon}}" },
                IconXs => { configurable_action: "{{button.size.icon-xs}}" },
                IconSm => { configurable_action: "{{button.size.icon-sm}}" },
                IconLg => { configurable_action: "{{button.size.icon-lg}}" },
            },
            size: {
                Default => { base: "{{attachment.attachmentVariants.size.default}}" },
                Sm => { base: "{{attachment.attachmentVariants.size.sm}}" },
                Xs => { base: "{{attachment.attachmentVariants.size.xs}}" },
            },
            orientation: {
                Horizontal => { base: "{{attachment.attachmentVariants.orientation.horizontal}}" },
                Vertical => { base: "{{attachment.attachmentVariants.orientation.vertical}}" },
            },
            state: {
                Idle => { base: "" },
                Uploading => { base: "" },
                Processing => { base: "" },
                Error => { base: "" },
                Done => { base: "" },
            },
            variant: {
                Icon => { media: "{{attachment.attachmentMediaVariants.variant.icon}}" },
                Image => { media: "{{attachment.attachmentMediaVariants.variant.image}}" },
            },
        },
        defaults: { size: Default, orientation: Horizontal, state: Done, variant: Icon },
    }
}

pub use attachment_style::Orientation as AttachmentOrientation;
pub use attachment_style::Size as AttachmentSize;
pub use attachment_style::State as AttachmentState;
pub struct AttachmentBuilder {
    size: AttachmentSize,
    orientation: AttachmentOrientation,
    state: AttachmentState,
}
pub fn attachment() -> AttachmentBuilder {
    AttachmentBuilder {
        size: AttachmentSize::Default,
        orientation: AttachmentOrientation::Horizontal,
        state: AttachmentState::Done,
    }
}
impl AttachmentBuilder {
    pub fn size(mut self, value: AttachmentSize) -> Self {
        self.size = value;
        self
    }
    pub fn orientation(mut self, value: AttachmentOrientation) -> Self {
        self.orientation = value;
        self
    }
    pub fn state(mut self, value: AttachmentState) -> Self {
        self.state = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = attachment_style()
            .size(self.size)
            .orientation(self.orientation)
            .state(self.state)
            .base()
            .classes();
        html::div()
            .attr("data-slot", "attachment")
            .attr("data-size", self.size.as_str())
            .attr("data-orientation", self.orientation.as_str())
            .attr("data-state", self.state.as_str())
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub use attachment_style::Variant as AttachmentMediaVariant;
pub struct AttachmentMediaBuilder {
    variant: AttachmentMediaVariant,
}
pub fn attachment_media() -> AttachmentMediaBuilder {
    AttachmentMediaBuilder {
        variant: AttachmentMediaVariant::Icon,
    }
}
impl AttachmentMediaBuilder {
    pub fn variant(mut self, value: AttachmentMediaVariant) -> Self {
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
        let base = attachment_style().variant(self.variant).media().classes();
        html::div()
            .attr("data-slot", "attachment-media")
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

pub fn attachment_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    attachment_content_with_class(None)
}

fn attachment_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = attachment_style().content().classes();
    html::div()
        .attr("data-slot", "attachment-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn attachment_title() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    attachment_title_with_class(None)
}

fn attachment_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = attachment_style().title().classes();
    html::span()
        .attr("data-slot", "attachment-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn attachment_description() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    attachment_description_with_class(None)
}

fn attachment_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = attachment_style().description().classes();
    html::span()
        .attr("data-slot", "attachment-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn attachment_actions() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    attachment_actions_with_class(None)
}

fn attachment_actions_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = attachment_style().actions().classes();
    html::div()
        .attr("data-slot", "attachment-actions")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn attachment_action() -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    attachment_action_with_class(None)
}

fn attachment_action_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    let base = attachment_style().action().classes();
    html::button()
        .attr("data-slot", "attachment-action")
        .attr("data-variant", "ghost")
        .attr("data-size", "icon-xs")
        .attr("type", "button")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn attachment_trigger() -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    attachment_trigger_with_class(None)
}

fn attachment_trigger_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    let base = attachment_style().trigger().classes();
    html::button()
        .attr("data-slot", "attachment-trigger")
        .attr("type", "button")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

/// Replace the trigger root; button-specific attributes are deliberately not added.
pub fn attachment_trigger_on<E: leptos::html::ElementType, A: leptos::attr::Attribute>(
    root: html::HtmlElement<E, A, ()>,
) -> html::HtmlElement<E, impl leptos::attr::Attribute, ()> {
    root.attr("data-slot", "attachment-trigger")
        .class(attachment_style().trigger().classes())
}

pub use attachment_style::{
    ActionSize as AttachmentActionSize, ActionVariant as AttachmentActionVariant,
};

/// The configurable equivalent of `attachment_action()` (ghost, icon-xs).
pub fn attachment_action_with(
    variant: AttachmentActionVariant,
    size: AttachmentActionSize,
) -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    attachment_action_with_with_class(variant, size, None)
}

fn attachment_action_with_with_class(
    variant: AttachmentActionVariant,
    size: AttachmentActionSize,
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    let base = attachment_style()
        .action_variant(variant)
        .action_size(size)
        .configurable_action()
        .classes();
    html::button()
        .attr("data-slot", "attachment-action")
        .attr("data-variant", variant.as_str())
        .attr("data-size", size.as_str())
        .attr("type", "button")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn attachment_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    attachment_group_with_class(None)
}

fn attachment_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = attachment_style().group().classes();
    html::div()
        .attr("data-slot", "attachment-group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Attachment(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] size: Option<AttachmentSize>,
    #[prop(optional)] orientation: Option<AttachmentOrientation>,
    #[prop(optional)] state: Option<AttachmentState>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = attachment();
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(orientation) = orientation {
        builder = builder.orientation(orientation);
    }
    if let Some(state) = state {
        builder = builder.state(state);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn AttachmentMedia(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<AttachmentMediaVariant>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = attachment_media();
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn AttachmentContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    attachment_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AttachmentTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    attachment_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AttachmentDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    attachment_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AttachmentActions(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    attachment_actions_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AttachmentAction(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    attachment_action_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AttachmentTrigger(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    attachment_trigger_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AttachmentActionWith(
    #[prop(optional)] children: Option<Children>,
    variant: AttachmentActionVariant,
    size: AttachmentActionSize,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    attachment_action_with_with_class(variant, size, class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn AttachmentGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    attachment_group_with_class(class).child(children.map(|children| children()))
}
