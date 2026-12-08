use super::icons::TOAST_CLOSE;
use super::icons::icon;
use leptos::{html, prelude::*, wasm_bindgen::JsCast, web_sys};
pub use leptos_aria_toast::{Toast, ToastPoliteness, ToastQueue, use_toast_queue};
use std::collections::HashMap;
use tailwind_variants::tv;

tv! {
    pub toast_style {
        slots: {
            base: "{{toast.ToastViewport.ToastPrimitive_Viewport1}}",
            notification: "{{toast.Toast.ToastPrimitive_Root1}}",
            content: "{{toast.ToastContent.ToastPrimitive_Content1}}",
            text: "flex min-w-0 flex-1 flex-col gap-1",
            title: "{{toast.ToastTitle.ToastPrimitive_Title1}}",
            message: "{{toast.ToastDescription.ToastPrimitive_Description1}}",
            close: "{{button.base}} {{button.variant.ghost}} {{button.size.icon-sm}} {{toast.ToastClose.ToastPrimitive_Close1}}",
        },
    }
}

/// Publish a title and description on the same queue as `push_message`.
#[derive(Clone)]
pub struct Notifications {
    queue: ToastQueue,
    descriptions: RwSignal<HashMap<String, String>>,
}
pub fn use_notifications() -> Notifications {
    expect_context()
}
impl Notifications {
    pub fn push(&self, toast: Toast, description: impl Into<String>) {
        self.queue.push(toast);
        // ToastQueue assigns a key synchronously, including for anonymous messages.
        if let Some(toast) = self.queue.toasts_untracked().last() {
            self.descriptions.update(|m| {
                m.insert(toast.key.clone(), description.into());
            });
        }
    }
    pub(super) fn description(&self, key: &str) -> Option<String> {
        self.descriptions.with(|m| m.get(key).cloned())
    }
    pub(super) fn queue(&self) -> ToastQueue {
        self.queue.clone()
    }
}

pub struct ToasterBuilder {
    class: Signal<String>,
    viewport: fn(Notifications, Signal<String>, bool) -> AnyView,
    close_button: bool,
}
pub fn toaster() -> ToasterBuilder {
    ToasterBuilder {
        class: Signal::default(),
        viewport: toast_viewport,
        close_button: true,
    }
}
impl ToasterBuilder {
    pub(super) fn viewport(
        mut self,
        viewport: fn(Notifications, Signal<String>, bool) -> AnyView,
    ) -> Self {
        self.viewport = viewport;
        self
    }
    pub fn close_button(mut self, enabled: bool) -> Self {
        self.close_button = enabled;
        self
    }
    pub fn class(mut self, class: impl Into<Signal<String>>) -> Self {
        self.class = class.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        Unsuspend::new(move || {
            let owner = Owner::new();
            let view = owner.with(|| {
                let queue = ToastQueue::new();
                provide_context(leptos_aria_toast::ToastRegionContext {
                    queue: queue.clone(),
                });
                let descriptions = RwSignal::new(HashMap::new());
                let notifications = Notifications {
                    queue: queue.clone(),
                    descriptions,
                };
                Effect::new(move |_| {
                    let live = queue.toasts();
                    descriptions.update(|m| m.retain(|key, _| live.iter().any(|t| &t.key == key)));
                });
                provide_context(notifications.clone());
                (
                    children(),
                    (self.viewport)(notifications, self.class, self.close_button),
                )
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
        })
    }
}

// Both libraries place the latest notice at the bottom. The Base primitive
// measures layout height; Sonner measures the rendered box (including scale).
pub(super) fn measure_stack(
    queue: ToastQueue,
    viewport: impl Fn() -> Option<web_sys::Element> + Copy + 'static,
    rendered_height: bool,
) {
    let measure = move || {
        let Some(viewport) = viewport() else { return };
        let mut offset = 0.;
        let mut front = 0.;
        let mut next = viewport.first_element_child();
        while let Some(node) = next {
            next = node.next_element_sibling();
            let el: web_sys::HtmlElement = node.unchecked_into();
            let style = el.style();
            let _ = style.set_property("height", "auto");
            let _ = style.set_property("transform", "none");
            let height = if rendered_height { el.get_bounding_client_rect().height() } else { f64::from(el.offset_height()) };
            let _ = style.remove_property("height");
            let _ = style.remove_property("transform");
            if offset == 0. { front = height; }
            for (name, value) in [("--toast-height", height), ("--toast-frontmost-height", front), ("--toast-offset-y", offset)] {
                let _ = style.set_property(name, &format!("{value}px"));
            }
            offset += height;
        }
    };
    Effect::new(move |_| {
        let _ = queue.toasts();
        request_animation_frame(measure);
    });
    Effect::new(move |_| {
        let listener = window_event_listener(leptos::ev::resize, move |_| measure());
        on_cleanup(move || listener.remove());
    });
}

fn toast_viewport(notifications: Notifications, class: Signal<String>, close: bool) -> AnyView {
    let hovering = RwSignal::new(false);
    let focused = RwSignal::new(false);
    let expanded = move || hovering.get() || focused.get();
    let viewport = NodeRef::<html::Section>::new();
    let queue = notifications.queue();
    measure_stack(queue.clone(), move || viewport.get_untracked().map(Into::into), false);
    let hotkey_queue = queue.clone();
    Effect::new(move |_| {
        let hotkey_queue = hotkey_queue.clone();
        let listener = window_event_listener(leptos::ev::keydown, move |e| {
            if e.key() == "F6" && !hotkey_queue.is_empty() {
                e.prevent_default();
                if let Some(el) = viewport.get_untracked() { let _ = el.focus(); }
            }
        });
        on_cleanup(move || listener.remove());
    });
    html::section().node_ref(viewport).attr("data-slot", "toast-viewport").attr("aria-label", "Notifications")
        .attr("aria-live", "polite").attr("aria-relevant", "additions text").attr("tabindex", "-1")
        .class(move || toast_style().base().class(class.get()).classes())
        .on(leptos::ev::mouseenter, move |_| hovering.set(true))
        .on(leptos::ev::mouseleave, move |_| hovering.set(false))
        .on(leptos::ev::focusin, move |_| focused.set(true))
        .on(leptos::ev::focusout, move |_| focused.set(false))
        .child(move || queue.toasts().into_iter().rev().enumerate().map(|(i, toast)| {
            let description = notifications.description(&toast.key);
            let queue = queue.clone();
            let escape_queue = queue.clone();
            let key = toast.key.clone();
            let role = match toast.politeness {ToastPoliteness::Polite => "dialog", ToastPoliteness::Assertive => "alertdialog"};
            html::div().attr("data-slot", "toast").attr("role", role).attr("aria-modal", "false").attr("aria-label", toast.message.clone())
                .attr("aria-description", description.clone()).attr("tabindex", "0")
                .attr("data-limited", (i >= 3).then_some(""))
                .attr("data-expanded", move || expanded().then_some(""))
                .on(leptos::ev::keydown, move |e| if e.key() == "Escape" {escape_queue.remove(&key)})
                .style(format!("--toast-index:{i};--toast-swipe-movement-y:0px;--toast-swipe-movement-x:0px"))
                .class(toast_style().notification().classes())
                .child(html::div().attr("data-slot", "toast-content")
                    .attr("data-behind", (i > 0).then_some(""))
                    .attr("data-expanded", move || expanded().then_some(""))
                    .class(toast_style().content().classes())
                    .child((html::div().class(toast_style().text().classes()).child((
                        html::h2().attr("data-slot", "toast-title").class(toast_style().title().classes()).child(toast.message),
                        description.map(|d| html::p().attr("data-slot", "toast-description").class(toast_style().message().classes()).child(d)),
                    )), close.then(|| html::button().attr("type", "button").attr("aria-label", "Close toast").attr("data-slot", "toast-close")
                        .class(toast_style().close().classes())
                        .on(leptos::ev::click, move |_| queue.remove(&toast.key)).child(icon(TOAST_CLOSE, String::new()))))))
        }).collect_view()).into_any()
}
