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
    html::div()
        .attr("data-slot", "message-group")
        .class(message_style().group().classes())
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
        html::div()
            .attr("data-slot", "message")
            .attr("data-align", self.align.as_str())
            .class(message_style().align(self.align).base().classes())
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn message_avatar() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "message-avatar")
        .class(message_style().avatar().classes())
}

pub fn message_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "message-content")
        .class(message_style().content().classes())
}

pub fn message_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "message-header")
        .class(message_style().header().classes())
}

pub fn message_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "message-footer")
        .class(message_style().footer().classes())
}
