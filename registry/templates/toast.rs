use super::icons::TOAST_CLOSE;
use super::icons::icon;
use leptos::{html, prelude::*, wasm_bindgen::JsCast, web_sys};
pub use leptos_aria_toast::{Toast, ToastPoliteness};
use std::collections::HashMap;
use std::time::Duration;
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
            action: "{{button.base}} {{button.variant.outline}} {{button.size.sm}}",
            close: "{{button.base}} {{button.variant.ghost}} {{button.size.icon-sm}} {{toast.ToastClose.ToastPrimitive_Close1}}",
        },
    }
}

#[derive(Clone, Copy)]
struct Expiry {
    remaining: f64,
    started: f64,
    generation: u64,
    revision: u64,
}

/// A keyed queue. Updating a key replaces its notice instead of duplicating it.
///
/// Preserves the method surface of leptos_aria_toast 0.1.3's queue: `new`,
/// `push`, `push_message`, `remove`, `clear`, `toasts`, `toasts_untracked`,
/// `len`, and `is_empty`, as well as `Clone` and `Default`. The local queue adds
/// remaining-time `pause`/`resume` and keyed replacement. It is not nominally
/// interchangeable with `leptos_aria_toast::ToastQueue` or its region context;
/// use this module's `use_toast_queue` inside this module's toaster.
#[derive(Clone, Default)]
pub struct ToastQueue {
    toasts: RwSignal<Vec<Toast>>,
    timers: StoredValue<HashMap<String, Expiry>>,
    paused: RwSignal<bool>,
    generation: StoredValue<u64>,
}
impl ToastQueue {
    pub fn new() -> Self {
        Self::default()
    }
    fn now() -> f64 {
        #[cfg(target_arch = "wasm32")]
        {
            window().performance().map_or(0., |p| p.now())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            0.
        }
    }
    pub fn push(&self, mut toast: Toast) {
        if toast.key.is_empty() {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            toast.key = format!(
                "toast-{}",
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            );
        }
        let key = toast.key.clone();
        let remaining = toast.expiry.unwrap_or(Duration::from_secs(5)).as_secs_f64() * 1000.;
        self.toasts.update(|items| {
            if let Some(item) = items.iter_mut().find(|item| item.key == key) {
                *item = toast;
            } else {
                items.push(toast);
            }
        });
        self.generation.update_value(|n| *n += 1);
        let generation = self.generation.get_value();
        self.timers.update_value(|timers| {
            timers.insert(
                key.clone(),
                Expiry {
                    remaining,
                    started: Self::now(),
                    generation,
                    revision: generation,
                },
            );
        });
        if !self.paused.get_untracked() {
            self.schedule(key, remaining, generation);
        }
    }
    fn schedule(&self, key: String, remaining: f64, generation: u64) {
        if !remaining.is_finite() {
            return;
        }
        let queue = self.clone();
        set_timeout(
            move || {
                if queue.paused.try_get_untracked() == Some(false)
                    && queue
                        .timers
                        .try_with_value(|timers| {
                            timers
                                .get(&key)
                                .is_some_and(|timer| timer.generation == generation)
                        })
                        .unwrap_or(false)
                {
                    queue.remove(&key);
                }
            },
            Duration::from_secs_f64(remaining.max(0.) / 1000.),
        );
    }
    pub fn pause(&self) {
        if self.paused.get_untracked() {
            return;
        }
        self.paused.set(true);
        let now = Self::now();
        self.timers.update_value(|timers| {
            for timer in timers.values_mut() {
                timer.remaining = (timer.remaining - (now - timer.started)).max(0.);
            }
        });
    }
    pub fn resume(&self) {
        if !self.paused.get_untracked() {
            return;
        }
        self.paused.set(false);
        self.generation.update_value(|n| *n += 1);
        let generation = self.generation.get_value();
        self.timers.update_value(|timers| {
            for timer in timers.values_mut() {
                timer.started = Self::now();
                timer.generation = generation;
            }
        });
        for (key, timer) in self.timers.get_value() {
            self.schedule(key, timer.remaining, timer.generation);
        }
    }
    pub fn push_message(&self, message: impl Into<String>) {
        self.push(Toast {
            key: String::new(),
            message: message.into(),
            politeness: ToastPoliteness::Polite,
            expiry: None,
        });
    }
    pub fn remove(&self, key: &str) {
        self.toasts
            .update(|items| items.retain(|item| item.key != key));
        self.timers.update_value(|timers| {
            timers.remove(key);
        });
    }
    pub fn clear(&self) {
        self.toasts.set(Vec::new());
        self.timers.update_value(|timers| timers.clear());
    }
    pub fn toasts(&self) -> Vec<Toast> {
        self.toasts.get()
    }
    pub fn toasts_untracked(&self) -> Vec<Toast> {
        self.toasts.get_untracked()
    }
    pub fn len(&self) -> usize {
        self.toasts_untracked().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
pub fn use_toast_queue() -> ToastQueue {
    expect_context::<Notifications>().queue()
}

#[derive(Clone)]
pub struct ToastAction {
    pub label: String,
    pub on_action: std::sync::Arc<dyn Fn() + Send + Sync>,
}
impl ToastAction {
    pub fn new(label: impl Into<String>, action: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            label: label.into(),
            on_action: std::sync::Arc::new(action),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastStatus {
    #[default]
    Default,
    Loading,
    Success,
    Error,
    Warning,
    Info,
}
impl ToastStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Loading => "loading",
            Self::Success => "success",
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }
}
#[derive(Clone, Default)]
pub struct ToastOptions {
    pub status: ToastStatus,
    pub action: Option<ToastAction>,
    pub cancel: Option<ToastAction>,
}

/// An injectable manager shared by Toast and Sonner.
#[derive(Clone)]
pub struct Notifications {
    queue: ToastQueue,
    descriptions: RwSignal<HashMap<String, String>>,
    options: RwSignal<HashMap<String, ToastOptions>>,
}
pub fn use_notifications() -> Notifications {
    expect_context()
}
impl Notifications {
    fn key(key: String) -> String {
        if !key.is_empty() {
            return key;
        }
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        format!(
            "notification-{}",
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )
    }
    pub fn new() -> Self {
        Self {
            queue: ToastQueue::new(),
            descriptions: RwSignal::new(HashMap::new()),
            options: RwSignal::new(HashMap::new()),
        }
    }
    pub fn push(&self, toast: Toast, description: impl Into<String>) {
        self.push_with_options(toast, description, ToastOptions::default());
    }
    pub fn push_with_options(
        &self,
        mut toast: Toast,
        description: impl Into<String>,
        options: ToastOptions,
    ) {
        toast.key = Self::key(toast.key);
        let key = toast.key.clone();
        self.descriptions.update(|items| {
            items.insert(key.clone(), description.into());
        });
        self.options.update(|items| {
            items.insert(key, options);
        });
        self.queue.push(toast);
    }
    /// Resolves in place under one key. A dismissed pending notice is not resurrected.
    pub fn promise(
        &self,
        key: impl Into<String>,
        loading: impl Into<String>,
        future: impl std::future::Future<Output = Result<String, String>> + 'static,
    ) {
        let key = Self::key(key.into());
        self.push_with_options(
            Toast {
                key: key.clone(),
                message: loading.into(),
                politeness: ToastPoliteness::Polite,
                expiry: Some(Duration::from_secs(86400)),
            },
            "",
            ToastOptions {
                status: ToastStatus::Loading,
                ..Default::default()
            },
        );
        let generation = self.queue.generation.get_value();
        // Pending promises have no expiry. Invalidate the timeout already
        // scheduled by push without changing the notice revision.
        self.queue.generation.update_value(|value| *value += 1);
        let timer_generation = self.queue.generation.get_value();
        self.queue.timers.update_value(|timers| {
            if let Some(timer) = timers.get_mut(&key) {
                timer.remaining = f64::INFINITY;
                timer.generation = timer_generation;
            }
        });
        let manager = self.clone();
        leptos::task::spawn_local(async move {
            let result = future.await;
            if !manager
                .queue
                .timers
                .try_with_value(|timers| {
                    timers
                        .get(&key)
                        .is_some_and(|timer| timer.revision == generation)
                })
                .unwrap_or(false)
            {
                return;
            }
            let (message, status) = match result {
                Ok(message) => (message, ToastStatus::Success),
                Err(message) => (message, ToastStatus::Error),
            };
            manager.push_with_options(
                Toast {
                    key,
                    message,
                    politeness: ToastPoliteness::Polite,
                    expiry: None,
                },
                "",
                ToastOptions {
                    status,
                    ..Default::default()
                },
            );
        });
    }
    pub(super) fn options(&self, key: &str) -> ToastOptions {
        self.options
            .with(|items| items.get(key).cloned().unwrap_or_default())
    }
    pub(super) fn description(&self, key: &str) -> Option<String> {
        self.descriptions
            .with(|m| m.get(key).filter(|value| !value.is_empty()).cloned())
    }
    pub fn queue(&self) -> ToastQueue {
        self.queue.clone()
    }
}

pub struct ToasterBuilder {
    class: Signal<String>,
    viewport: fn(Notifications, Signal<String>, bool) -> AnyView,
    close_button: bool,
    manager: Option<Notifications>,
    position: ToastPosition,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}
impl ToastPosition {
    pub(super) fn style(self) -> &'static str {
        match self {
            Self::TopLeft => "top:24px;bottom:auto;left:24px;right:auto;--toast-direction:1",
            Self::TopCenter => {
                "top:24px;bottom:auto;left:50%;right:auto;transform:translateX(-50%);--toast-direction:1"
            }
            Self::TopRight => "top:24px;bottom:auto;left:auto;right:24px;--toast-direction:1",
            Self::BottomLeft => "top:auto;bottom:24px;left:24px;right:auto;--toast-direction:-1",
            Self::BottomCenter => {
                "top:auto;bottom:24px;left:50%;right:auto;transform:translateX(-50%);--toast-direction:-1"
            }
            Self::BottomRight => "--toast-direction:-1",
        }
    }
    pub(super) fn top(self) -> bool {
        matches!(self, Self::TopLeft | Self::TopCenter | Self::TopRight)
    }
}
pub fn toaster() -> ToasterBuilder {
    ToasterBuilder {
        class: Signal::default(),
        viewport: toast_viewport,
        close_button: true,
        manager: None,
        position: ToastPosition::default(),
    }
}
impl ToasterBuilder {
    pub fn manager(mut self, manager: Notifications) -> Self {
        self.manager = Some(manager);
        self
    }
    pub fn position(mut self, position: ToastPosition) -> Self {
        self.position = position;
        self
    }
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
                let notifications = self.manager.unwrap_or_else(Notifications::new);
                let queue = notifications.queue();
                let descriptions = notifications.descriptions;
                let options = notifications.options;
                Effect::new(move |_| {
                    let live = queue.toasts();
                    descriptions.update(|m| m.retain(|key, _| live.iter().any(|t| &t.key == key)));
                    options.update(|m| m.retain(|key, _| live.iter().any(|t| &t.key == key)));
                });
                provide_context(self.position);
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
            let height = if rendered_height {
                el.get_bounding_client_rect().height()
            } else {
                f64::from(el.offset_height())
            };
            let _ = style.remove_property("height");
            let _ = style.remove_property("transform");
            if offset == 0. {
                front = height;
            }
            for (name, value) in [
                ("--toast-height", height),
                ("--toast-frontmost-height", front),
                ("--toast-offset-y", offset),
            ] {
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
    let pause_queue = queue.clone();
    Effect::new(move |_| {
        if expanded() {
            pause_queue.pause();
        } else {
            pause_queue.resume();
        }
    });
    let position = use_context::<ToastPosition>().unwrap_or_default();
    measure_stack(
        queue.clone(),
        move || viewport.get_untracked().map(Into::into),
        false,
    );
    let hotkey_queue = queue.clone();
    Effect::new(move |_| {
        let hotkey_queue = hotkey_queue.clone();
        let listener = window_event_listener(leptos::ev::keydown, move |e| {
            if e.key() == "F6" && !hotkey_queue.is_empty() {
                e.prevent_default();
                if let Some(el) = viewport.get_untracked() {
                    let _ = el.focus();
                }
            }
        });
        on_cleanup(move || listener.remove());
    });
    html::section().node_ref(viewport).attr("data-slot", "toast-viewport").attr("aria-label", "Notifications")
        .style(position.style())
        .attr("aria-live", "polite").attr("aria-relevant", "additions text").attr("tabindex", "-1")
        .class(move || toast_style().base().class(class.get()).classes())
        .on(leptos::ev::mouseenter, move |_| hovering.set(true))
        .on(leptos::ev::mouseleave, move |_| hovering.set(false))
        .on(leptos::ev::focusin, move |_| focused.set(true))
        .on(leptos::ev::focusout, move |_| queue_microtask(move || {
            focused.set(viewport.get_untracked().is_some_and(|el| el.contains(document().active_element().as_ref().map(AsRef::as_ref))));
        }))
        .child(move || queue.toasts().into_iter().rev().enumerate().map(|(i, toast)| {
            let description = notifications.description(&toast.key);
            let options = notifications.options(&toast.key);
            let actions = toast_actions(options.clone(), queue.clone(), toast.key.clone());
            let swipe = StoredValue::new(None::<(i32, i32)>);
            let swipe_queue = queue.clone();
            let swipe_key = toast.key.clone();
            let queue = queue.clone();
            let escape_queue = queue.clone();
            let key = toast.key.clone();
            let role = match toast.politeness {ToastPoliteness::Polite => "dialog", ToastPoliteness::Assertive => "alertdialog"};
            html::div().attr("data-slot", "toast").attr("role", role).attr("aria-modal", "false").attr("aria-label", toast.message.clone())
                .attr("data-status", options.status.as_str())
                .on(leptos::ev::pointerdown, move |event| {
                    if event.target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()).is_some_and(|target| target.closest("button,a,input").ok().flatten().is_some()) { return; }
                    swipe.set_value(Some((event.client_x(), event.client_y())));
                    if let Some(target) = event.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()) { let _ = target.set_pointer_capture(event.pointer_id()); }
                })
                .on(leptos::ev::pointermove, move |event| {
                    if let Some((x, y)) = swipe.get_value() {
                        if let Some(target) = event.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()) {
                            let _ = target.style().set_property("--toast-swipe-movement-x", &format!("{}px", event.client_x() - x));
                            let _ = target.style().set_property("--toast-swipe-movement-y", &format!("{}px", event.client_y() - y));
                        }
                    }
                })
                .on(leptos::ev::pointerup, move |event| {
                    if let Some((x, y)) = swipe.get_value() {
                        if (event.client_x() - x).abs() > 80 || (event.client_y() - y).abs() > 80 { swipe_queue.remove(&swipe_key); }
                    }
                    swipe.set_value(None);
                    if let Some(target) = event.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()) {
                        let _ = target.style().set_property("--toast-swipe-movement-x", "0px");
                        let _ = target.style().set_property("--toast-swipe-movement-y", "0px");
                    }
                })
                .on(leptos::ev::pointercancel, move |_| swipe.set_value(None))
                .attr("aria-description", description.clone()).attr("tabindex", "0")
                .attr("data-limited", (i >= 3).then_some(""))
                .attr("data-expanded", move || expanded().then_some(""))
                .on(leptos::ev::keydown, move |e| if e.key() == "Escape" {escape_queue.remove(&key)})
                .style(format!("touch-action:none;--toast-index:{i};--toast-swipe-movement-y:0px;--toast-swipe-movement-x:0px"))
                .class(toast_style().notification().classes())
                .child(html::div().attr("data-slot", "toast-content")
                    .attr("data-behind", (i > 0).then_some(""))
                    .attr("data-expanded", move || expanded().then_some(""))
                    .class(toast_style().content().classes())
                    .child((html::div().class(toast_style().text().classes()).child((
                        html::h2().attr("data-slot", "toast-title").class(toast_style().title().classes()).child(toast.message),
                        description.map(|d| html::p().attr("data-slot", "toast-description").class(toast_style().message().classes()).child(d)),
                    )), actions, close.then(|| html::button().attr("type", "button").attr("aria-label", "Close toast").attr("data-slot", "toast-close")
                        .class(toast_style().close().classes())
                        .on(leptos::ev::click, move |_| queue.remove(&toast.key)).child(icon(TOAST_CLOSE, String::new()))))))
        }).collect_view()).into_any()
}

pub fn toast_status_icon(status: ToastStatus) -> impl IntoView {
    (status != ToastStatus::Default).then(|| {
        html::span()
            .attr("data-slot", "toast-status-icon")
            .attr("aria-label", status.as_str())
            .child(match status {
                ToastStatus::Success => "✓",
                ToastStatus::Error => "✕",
                ToastStatus::Loading => "◌",
                ToastStatus::Warning => "!",
                _ => "i",
            })
    })
}
pub fn toast_viewport_part(
    queue: ToastQueue,
) -> html::HtmlElement<html::Section, impl leptos::attr::Attribute, ()> {
    let hovering = RwSignal::new(false);
    let focused = RwSignal::new(false);
    let viewport = NodeRef::<html::Section>::new();
    Effect::new(move |_| {
        if hovering.get() || focused.get() {
            queue.pause();
        } else {
            queue.resume();
        }
    });
    html::section()
        .node_ref(viewport)
        .attr("data-slot", "toast-viewport")
        .attr("aria-label", "Notifications")
        .attr("aria-live", "polite")
        .class(toast_style().base().classes())
        .on(leptos::ev::mouseenter, move |_| hovering.set(true))
        .on(leptos::ev::mouseleave, move |_| hovering.set(false))
        .on(leptos::ev::focusin, move |_| focused.set(true))
        .on(leptos::ev::focusout, move |_| {
            queue_microtask(move || {
                focused.set(viewport.get_untracked().is_some_and(|el| {
                    el.contains(document().active_element().as_ref().map(AsRef::as_ref))
                }));
            })
        })
}
pub fn toast_root() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    toast_root_with_class(None)
}

fn toast_root_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = toast_style().notification().classes();
    html::div()
        .attr("data-slot", "toast")
        .attr("role", "dialog")
        .attr("aria-modal", "false")
        .attr("tabindex", "0")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn toast_close(queue: ToastQueue, key: impl Into<String>) -> impl IntoView {
    let key = key.into();
    html::button()
        .attr("type", "button")
        .attr("aria-label", "Close toast")
        .attr("data-slot", "toast-close")
        .class(toast_style().close().classes())
        .on(leptos::ev::click, move |_| queue.remove(&key))
        .child(icon(TOAST_CLOSE, String::new()))
}
pub fn toast_title() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    toast_title_with_class(None)
}

fn toast_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    let base = toast_style().title().classes();
    html::h2()
        .attr("data-slot", "toast-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn toast_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    toast_description_with_class(None)
}

fn toast_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    let base = toast_style().message().classes();
    html::p()
        .attr("data-slot", "toast-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn toast_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    toast_content_with_class(None)
}

fn toast_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = toast_style().content().classes();
    html::div()
        .attr("data-slot", "toast-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn toast_action(
    action: ToastAction,
    queue: ToastQueue,
    key: impl Into<String>,
) -> impl IntoView {
    let key = key.into();
    html::button()
        .attr("type", "button")
        .attr("data-slot", "toast-action")
        .class(toast_style().action().classes())
        .on(leptos::ev::click, move |_| {
            queue.remove(&key);
            (action.on_action)();
        })
        .child(action.label)
}
pub(super) fn toast_actions(
    options: ToastOptions,
    queue: ToastQueue,
    key: String,
) -> impl IntoView {
    (
        options
            .action
            .map(|action| toast_action(action, queue.clone(), key.clone())),
        options.cancel.map(|action| {
            toast_action(action, queue, key)
                .add_any_attr(leptos::attr::custom::custom_attribute("data-cancel", ""))
        }),
    )
}

#[leptos::component]
pub fn Toaster(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] manager: Option<Notifications>,
    #[prop(optional)] position: Option<ToastPosition>,
    #[prop(optional)] close_button: Option<bool>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = toaster();
    if let Some(manager) = manager {
        builder = builder.manager(manager);
    }
    if let Some(position) = position {
        builder = builder.position(position);
    }
    if let Some(close_button) = close_button {
        builder = builder.close_button(close_button);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn ToastStatusIcon(status: ToastStatus) -> impl IntoView {
    toast_status_icon(status)
}

#[leptos::component]
pub fn ToastViewportPart(
    #[prop(optional)] children: Option<Children>,
    queue: ToastQueue,
) -> impl IntoView {
    toast_viewport_part(queue).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ToastRoot(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    toast_root_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ToastClose(queue: ToastQueue, #[prop(into)] key: String) -> impl IntoView {
    toast_close(queue, key)
}

#[leptos::component]
pub fn ToastTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    toast_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ToastDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    toast_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ToastContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    toast_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ToastAction(
    action: ToastAction,
    queue: ToastQueue,
    #[prop(into)] key: String,
) -> impl IntoView {
    toast_action(action, queue, key)
}
