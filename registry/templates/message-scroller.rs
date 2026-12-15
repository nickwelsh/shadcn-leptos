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
    message_scroller_item_with_class(None)
}

fn message_scroller_item_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = message_scroller_style().item().classes();
    html::div()
        .attr("data-slot", "message-scroller-item")
        .attr("data-scroll-anchor", "false")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScrollEdge {
    Start,
    End,
}

#[derive(Clone, Copy)]
pub struct MessageScrollController {
    viewport: NodeRef<html::Div>,
    content: NodeRef<html::Div>,
    pub at_start: RwSignal<bool>,
    pub at_end: RwSignal<bool>,
    pub scrollable: RwSignal<bool>,
    pub visible_message_ids: RwSignal<Vec<String>>,
    pub current_anchor_id: RwSignal<Option<String>>,
}
#[derive(Clone, Copy, Default)]
pub enum MessageScrollAlign {
    Start,
    Center,
    End,
    #[default]
    Nearest,
}
impl Default for MessageScrollController {
    fn default() -> Self {
        Self::new()
    }
}
impl MessageScrollController {
    pub fn new() -> Self {
        Self {
            viewport: NodeRef::new(),
            content: NodeRef::new(),
            at_start: RwSignal::new(true),
            at_end: RwSignal::new(true),
            scrollable: RwSignal::new(false),
            visible_message_ids: RwSignal::new(Vec::new()),
            current_anchor_id: RwSignal::new(None),
        }
    }
    pub fn sync(self) {
        if let Some(el) = self.viewport.get_untracked() {
            self.at_start.set(el.scroll_top() <= 8);
            self.at_end
                .set(el.scroll_height() - el.client_height() - el.scroll_top() <= 8);
            self.scrollable.set(el.scroll_height() > el.client_height());
            let viewport = el.get_bounding_client_rect();
            let mut visible = Vec::new();
            let mut anchor = None;
            if let Ok(messages) = el.query_selector_all("[data-message-id]") {
                use leptos::wasm_bindgen::JsCast;
                for index in 0..messages.length() {
                    let Some(message) = messages
                        .item(index)
                        .and_then(|n| n.dyn_into::<leptos::web_sys::Element>().ok())
                    else {
                        continue;
                    };
                    let rect = message.get_bounding_client_rect();
                    if rect.bottom() > viewport.top() && rect.top() < viewport.bottom() {
                        if let Some(id) = message.get_attribute("data-message-id") {
                            if message.get_attribute("data-scroll-anchor").as_deref()
                                == Some("true")
                            {
                                anchor = Some(id.clone());
                            }
                            visible.push(id);
                        }
                    }
                }
            }
            self.visible_message_ids.set(visible);
            self.current_anchor_id.set(anchor);
        }
    }
    pub fn scroll_to(self, edge: ScrollEdge) {
        if let Some(el) = self.viewport.get_untracked() {
            el.set_scroll_top(if edge == ScrollEdge::End {
                el.scroll_height()
            } else {
                0
            });
            self.sync();
        }
    }
    pub fn button_visible(self, edge: ScrollEdge) -> Signal<bool> {
        Signal::derive(move || {
            self.scrollable.get()
                && if edge == ScrollEdge::Start {
                    !self.at_start.get()
                } else {
                    !self.at_end.get()
                }
        })
    }
    pub fn scroll_to_message(self, id: &str, align: MessageScrollAlign) -> bool {
        use leptos::wasm_bindgen::JsCast;
        let Some(el) = self.viewport.get_untracked() else {
            return false;
        };
        let Ok(messages) = el.query_selector_all("[data-message-id]") else {
            return false;
        };
        for index in 0..messages.length() {
            let Some(message) = messages
                .item(index)
                .and_then(|n| n.dyn_into::<leptos::web_sys::Element>().ok())
            else {
                continue;
            };
            if message.get_attribute("data-message-id").as_deref() != Some(id) {
                continue;
            }
            let viewport = el.get_bounding_client_rect();
            let rect = message.get_bounding_client_rect();
            let offset = match align {
                MessageScrollAlign::Start => rect.top() - viewport.top(),
                MessageScrollAlign::Center => {
                    rect.top() - viewport.top() - (viewport.height() - rect.height()) / 2.
                }
                MessageScrollAlign::End => rect.bottom() - viewport.bottom(),
                MessageScrollAlign::Nearest if rect.top() < viewport.top() => {
                    rect.top() - viewport.top()
                }
                MessageScrollAlign::Nearest if rect.bottom() > viewport.bottom() => {
                    rect.bottom() - viewport.bottom()
                }
                MessageScrollAlign::Nearest => 0.,
            };
            el.set_scroll_top(el.scroll_top() + (offset.round() as i32));
            self.sync();
            return true;
        }
        false
    }
}
pub fn message_scroller_message(
    id: impl Into<String>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    message_scroller_item().attr("data-message-id", id.into())
}
pub fn message_scroller_content(
    controller: MessageScrollController,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    message_scroller_content_with_class(controller, None)
}

fn message_scroller_content_with_class(
    controller: MessageScrollController,
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = message_scroller_style().content().classes();
    html::div()
        .node_ref(controller.content)
        .attr("data-slot", "message-scroller-content")
        .attr("role", "log")
        .attr("aria-relevant", "additions")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn message_scroller_button(
    controller: MessageScrollController,
    edge: ScrollEdge,
) -> impl IntoView {
    let active = controller.button_visible(edge);
    html::button()
        .attr("type", "button")
        .attr("data-slot", "message-scroller-button")
        .attr(
            "data-direction",
            if edge == ScrollEdge::Start {
                "start"
            } else {
                "end"
            },
        )
        .attr("data-size", "icon-sm")
        .attr("data-variant", "secondary")
        .attr(
            "aria-label",
            if edge == ScrollEdge::Start {
                "Scroll to start"
            } else {
                "Scroll to end"
            },
        )
        .attr("inert", move || (!active.get()).then_some(""))
        .attr("data-active", move || active.get().to_string())
        .attr("tabindex", move || (!active.get()).then_some("-1"))
        .class(message_scroller_style().button().classes())
        .on(leptos::ev::click, move |_| controller.scroll_to(edge))
        .child(icon(MESSAGE_SCROLLER_END, String::new()))
}

pub struct MessageScrollerBuilder {
    label: String,
    initial_position: ScrollEdge,
    direction: ScrollEdge,
    auto_scroll: bool,
    controller: Option<MessageScrollController>,
    viewport_only: bool,
    show_button: bool,
    composed_content: bool,
}
pub fn message_scroller(label: impl Into<String>) -> MessageScrollerBuilder {
    MessageScrollerBuilder {
        label: label.into(),
        initial_position: ScrollEdge::End,
        direction: ScrollEdge::End,
        auto_scroll: true,
        controller: None,
        viewport_only: false,
        show_button: true,
        composed_content: false,
    }
}
impl MessageScrollerBuilder {
    pub fn controller(mut self, controller: MessageScrollController) -> Self {
        self.controller = Some(controller);
        self
    }
    pub fn show_button(mut self, show: bool) -> Self {
        self.show_button = show;
        self
    }
    /// Return only the viewport; place a controller-driven button anywhere else.
    pub fn viewport(mut self, content: impl IntoView + 'static) -> impl IntoView {
        self.viewport_only = true;
        self.child(content)
    }
    /// A standalone viewport accepting a separately configured
    /// `message_scroller_content(controller)` without another content wrapper.
    pub fn parts(mut self, content: impl IntoView + 'static) -> impl IntoView {
        self.viewport_only = true;
        self.composed_content = true;
        self.child(content)
    }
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
        let controller = self.controller.unwrap_or_default();
        let node = controller.viewport;
        let content = controller.content;
        let at_end = controller.at_end;
        let at_start = controller.at_start;
        let sync = move || controller.sync();
        let scroll = move |edge| controller.scroll_to(edge);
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
            .child(if self.composed_content {
                child.into_any()
            } else {
                html::div()
                    .node_ref(content)
                    .attr("data-slot", "message-scroller-content")
                    .attr("role", "log")
                    .attr("aria-relevant", "additions")
                    .class(message_scroller_style().content().classes())
                    .child(child)
                    .into_any()
            });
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
        if self.viewport_only {
            return viewport.into_any();
        }
        html::div()
            .attr("data-slot", "message-scroller")
            .class(message_scroller_style().base().classes())
            .child((viewport, self.show_button.then_some(button)))
            .into_any()
    }
}

#[leptos::component]
pub fn MessageScrollerItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    message_scroller_item_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn MessageScrollerMessage(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] id: String,
) -> impl IntoView {
    message_scroller_message(id).child(children.map(|children| children()))
}

#[leptos::component]
pub fn MessageScrollerContent(
    #[prop(optional)] children: Option<Children>,
    controller: MessageScrollController,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    message_scroller_content_with_class(controller, class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn MessageScrollerButton(
    controller: MessageScrollController,
    edge: ScrollEdge,
) -> impl IntoView {
    message_scroller_button(controller, edge)
}

#[leptos::component]
pub fn MessageScroller(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] label: String,
    #[prop(optional)] controller: Option<MessageScrollController>,
    #[prop(optional)] show_button: Option<bool>,
    #[prop(optional)] default_scroll_position: Option<ScrollEdge>,
    #[prop(optional)] button_direction: Option<ScrollEdge>,
    #[prop(optional)] auto_scroll: Option<bool>,
) -> impl IntoView {
    let mut builder = message_scroller(label);
    if let Some(controller) = controller {
        builder = builder.controller(controller);
    }
    if let Some(show_button) = show_button {
        builder = builder.show_button(show_button);
    }
    if let Some(default_scroll_position) = default_scroll_position {
        builder = builder.default_scroll_position(default_scroll_position);
    }
    if let Some(button_direction) = button_direction {
        builder = builder.button_direction(button_direction);
    }
    if let Some(auto_scroll) = auto_scroll {
        builder = builder.auto_scroll(auto_scroll);
    }
    builder.child(children.map(|children| children()))
}
