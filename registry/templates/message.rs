use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub message_style {
        slots: {
            group: "{{message.MessageGroup.div1}}",
            base: "{{message.Message.div1}}",
            avatar: "{{message.MessageAvatar.div1}}",
            content: "{{message.MessageContent.div1}}",
            header: "{{message.MessageHeader.div1}}",
            footer: "{{message.MessageFooter.div1}}",
        },
        variants: {
            align: {
                Start => { base: "" },
                End => { base: "" },
            },
        },
        defaults: { align: Start },
    }
}

pub fn message_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    message_group_with_class(None)
}

fn message_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = message_style().group().classes();
    html::div()
        .attr("data-slot", "message-group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub use message_style::Align as MessageAlign;
pub struct MessageBuilder {
    align: MessageAlign,
}
pub fn message() -> MessageBuilder {
    MessageBuilder {
        align: MessageAlign::Start,
    }
}
impl MessageBuilder {
    pub fn align(mut self, value: MessageAlign) -> Self {
        self.align = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = message_style().align(self.align).base().classes();
        html::div()
            .attr("data-slot", "message")
            .attr("data-align", self.align.as_str())
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn message_avatar() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    message_avatar_with_class(None)
}

fn message_avatar_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = message_style().avatar().classes();
    html::div()
        .attr("data-slot", "message-avatar")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn message_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    message_content_with_class(None)
}

fn message_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = message_style().content().classes();
    html::div()
        .attr("data-slot", "message-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn message_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    message_header_with_class(None)
}

fn message_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = message_style().header().classes();
    html::div()
        .attr("data-slot", "message-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn message_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    message_footer_with_class(None)
}

fn message_footer_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = message_style().footer().classes();
    html::div()
        .attr("data-slot", "message-footer")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn MessageGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    message_group_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Message(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] align: Option<MessageAlign>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = message();
    if let Some(align) = align {
        builder = builder.align(align);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn MessageAvatar(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    message_avatar_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn MessageContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    message_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn MessageHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    message_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn MessageFooter(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    message_footer_with_class(class).child(children.map(|children| children()))
}
