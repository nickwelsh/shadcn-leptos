use super::icons::MESSAGE_SCROLLER_END;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub message_scroller_style {
        slots: {
            base: "{{message-scroller.MessageScroller.MessageScrollerPrimitive_Root1}}",
            viewport: "{{message-scroller.MessageScrollerViewport.MessageScrollerPrimitive_Viewport1}} overflow-y-auto",
            content: "{{message-scroller.MessageScrollerContent.MessageScrollerPrimitive_Content1}}",
            button: "{{message-scroller.MessageScrollerButton.MessageScrollerPrimitive_Button1}} {{button.base}} {{button.size.icon-sm}} {{button.variant.secondary}}",
            item: "{{message-scroller.MessageScrollerItem.MessageScrollerPrimitive_Item1}}",
        },
    }
}

pub fn message_scroller_item() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "message-scroller-item")
        .class(message_scroller_style().item().classes())
}

pub struct MessageScrollerBuilder {
    label: String,
}
pub fn message_scroller(label: impl Into<String>) -> MessageScrollerBuilder {
    MessageScrollerBuilder {
        label: label.into(),
    }
}
impl MessageScrollerBuilder {
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let node = NodeRef::<html::Div>::new();
        let content = NodeRef::<html::Div>::new();
        let at_end = RwSignal::new(true);
        let scroll = move || {
            if let Some(el) = node.get_untracked() {
                el.set_scroll_top(el.scroll_height());
            }
        };
        Effect::new(move |_| {
            let Some(inner) = content.get() else { return };
            scroll();
            use leptos::wasm_bindgen::{JsCast, closure::Closure};
            let callback = Closure::wrap(Box::new(move || {
                if at_end.get_untracked() {
                    scroll();
                }
            }) as Box<dyn FnMut()>);
            if let Ok(observer) =
                leptos::web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref())
            {
                observer.observe(&inner);
                let observer = leptos::prelude::StoredValue::new_local((observer, callback));
                on_cleanup(move || observer.with_value(|(o, _)| o.disconnect()));
            }
        });
        let viewport = html::div()
            .node_ref(node)
            .attr("tabindex", "0")
            .attr("role", "log")
            .attr("aria-label", self.label)
            .class(message_scroller_style().viewport().classes())
            .on(leptos::ev::scroll, move |_| {
                if let Some(el) = node.get_untracked() {
                    at_end.set(el.scroll_height() - el.client_height() - el.scroll_top() <= 2);
                }
            })
            .child(
                html::div()
                    .node_ref(content)
                    .class(message_scroller_style().content().classes())
                    .child(child),
            );
        let button = html::button()
            .attr("type", "button")
            .attr("aria-label", "Scroll to latest message")
            .attr("hidden", move || at_end.get())
            .class(message_scroller_style().button().classes())
            .on(leptos::ev::click, move |_| scroll())
            .child(icon(MESSAGE_SCROLLER_END, String::new()));
        html::div()
            .attr("data-slot", "message-scroller")
            .class(message_scroller_style().base().classes())
            .child((viewport, button))
    }
}
