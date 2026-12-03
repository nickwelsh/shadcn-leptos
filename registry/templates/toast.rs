use super::icons::TOAST_CLOSE;
use super::icons::icon;
use leptos::{html, prelude::*};
pub use leptos_aria_toast::{Toast, ToastPoliteness, ToastQueue, use_toast_queue};
use tailwind_variants::tv;

tv! {
    pub toast_style {
        slots: {
            base: "{{toast.ToastViewport.ToastPrimitive_Viewport1}}",
            list: "grid gap-2",
            notification: "{{toast.Toast.ToastPrimitive_Root1}} relative! flex items-center justify-between p-3",
            message: "{{toast.ToastDescription.ToastPrimitive_Description1}}",
            close: "{{toast.ToastClose.ToastPrimitive_Close1}} inline-flex size-6 items-center justify-center",
            close_icon: "size-4",
        },
    }
}

pub struct ToasterBuilder {
    class: Signal<String>,
}
pub fn toaster() -> ToasterBuilder {
    ToasterBuilder {
        class: Signal::default(),
    }
}
impl ToasterBuilder {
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
                let notices = move || {
                    queue
                        .toasts()
                        .into_iter()
                        .map(|toast| {
                            let queue = queue.clone();
                            let key = toast.key;
                            let role = match toast.politeness {
                                ToastPoliteness::Polite => "status",
                                ToastPoliteness::Assertive => "alert",
                            };
                            html::li()
                                .attr("data-slot", "toast")
                                .attr("role", role)
                                .class(toast_style().notification().classes())
                                .child((
                                    html::span()
                                        .class(toast_style().message().classes())
                                        .child(toast.message),
                                    html::button()
                                        .attr("type", "button")
                                        .attr("aria-label", "Dismiss notification")
                                        .class(toast_style().close().classes())
                                        .on(leptos::ev::click, move |_| queue.remove(&key))
                                        .child(icon(
                                            TOAST_CLOSE,
                                            toast_style().close_icon().classes(),
                                        )),
                                ))
                        })
                        .collect_view()
                };
                (
                    children(),
                    html::section()
                        .attr("data-slot", "toast-viewport")
                        .attr("aria-label", "Notifications")
                        .class(move || toast_style().base().class(self.class.get()).classes())
                        .child(
                            html::ol()
                                .class(toast_style().list().classes())
                                .child(notices),
                        ),
                )
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
        })
    }
}
