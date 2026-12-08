use super::icons::MESSAGE_SCROLLER_END;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub message_scroller_style {
        slots: {
            base: "{{message-scroller.MessageScroller.MessageScrollerPrimitive_Root1}}",
            viewport: "{{message-scroller.MessageScrollerViewport.MessageScrollerPrimitive_Viewport1}}",
            content: "{{message-scroller.MessageScrollerContent.MessageScrollerPrimitive_Content1}}",
            button: "{{button.base}} {{button.variant.secondary}} {{button.size.icon-sm}} {{message-scroller.MessageScrollerButton.MessageScrollerPrimitive_Button1}}",
            item: "{{message-scroller.MessageScrollerItem.MessageScrollerPrimitive_Item1}}",
        },
    }
}

pub fn message_scroller_item() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "message-scroller-item")
        .attr("data-scroll-anchor", "false")
        .class(message_scroller_style().item().classes())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScrollEdge {
    Start,
    End,
}

pub struct MessageScrollerBuilder {
    label: String,
    initial_position: ScrollEdge,
    direction: ScrollEdge,
    auto_scroll: bool,
}
pub fn message_scroller(label: impl Into<String>) -> MessageScrollerBuilder {
    MessageScrollerBuilder {
        label: label.into(),
        initial_position: ScrollEdge::End,
        direction: ScrollEdge::End,
        auto_scroll: true,
    }
}
impl MessageScrollerBuilder {
    pub fn default_scroll_position(mut self, edge: ScrollEdge) -> Self {
        self.initial_position = edge;
        self
    }
    pub fn button_direction(mut self, edge: ScrollEdge) -> Self {
        self.direction = edge;
        self
    }
    pub fn auto_scroll(mut self, enabled: bool) -> Self {
        self.auto_scroll = enabled;
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let node = NodeRef::<html::Div>::new();
        let content = NodeRef::<html::Div>::new();
        let at_end = RwSignal::new(true);
        let at_start = RwSignal::new(true);
        let sync = move || {
            if let Some(el) = node.get_untracked() {
                at_end.set(el.scroll_height() - el.client_height() - el.scroll_top() <= 8);
                at_start.set(el.scroll_top() <= 8);
            }
        };
        let scroll = move |edge| {
            if let Some(el) = node.get_untracked() {
                el.set_scroll_top(if edge == ScrollEdge::End {
                    el.scroll_height()
                } else {
                    0
                });
                sync();
            }
        };
        Effect::new(move |_| {
            let Some(inner) = content.get() else { return };
            let Some(viewport) = node.get() else { return };
            scroll(self.initial_position);
            use leptos::wasm_bindgen::{JsCast, closure::Closure};
            let callback = Closure::wrap(Box::new(move || {
                if self.auto_scroll && at_end.get_untracked() {
                    scroll(ScrollEdge::End);
                } else {
                    sync();
                }
            }) as Box<dyn FnMut()>);
            if let Ok(observer) =
                leptos::web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref())
            {
                observer.observe(&inner);
                observer.observe(&viewport);
                let observer = leptos::prelude::StoredValue::new_local((observer, callback));
                on_cleanup(move || observer.with_value(|(o, _)| o.disconnect()));
            }
        });
        let viewport = html::div()
            .node_ref(node)
            .attr("data-slot", "message-scroller-viewport")
            .attr("tabindex", "0")
            .attr("role", "region")
            .attr("aria-label", self.label)
            .class(message_scroller_style().viewport().classes())
            .on(leptos::ev::scroll, move |_| sync())
            .child(
                html::div()
                    .node_ref(content)
                    .attr("data-slot", "message-scroller-content")
                    .attr("role", "log")
                    .attr("aria-relevant", "additions")
                    .class(message_scroller_style().content().classes())
                    .child(child),
            );
        let start = self.direction == ScrollEdge::Start;
        let active = move || {
            if start {
                !at_start.get()
            } else {
                !at_end.get()
            }
        };
        let button = html::button()
            .attr("type", "button")
            .attr("data-slot", "message-scroller-button")
            .attr("data-direction", if start { "start" } else { "end" })
            .attr("data-size", "icon-sm")
            .attr("data-variant", "secondary")
            .attr(
                "aria-label",
                if start {
                    "Scroll to start"
                } else {
                    "Scroll to end"
                },
            )
            .attr("inert", move || (!active()).then_some(""))
            .attr("data-active", move || active().to_string())
            .attr("tabindex", move || (!active()).then_some("-1"))
            .class(message_scroller_style().button().classes())
            .on(leptos::ev::click, move |_| scroll(self.direction))
            .child(icon(MESSAGE_SCROLLER_END, String::new()));
        html::div()
            .attr("data-slot", "message-scroller")
            .class(message_scroller_style().base().classes())
            .child((viewport, button))
    }
}
