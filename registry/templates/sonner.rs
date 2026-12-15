use super::icons::{
    SONNER_ERROR, SONNER_INFO, SONNER_LOADING, SONNER_SUCCESS, SONNER_WARNING, icon,
};
use leptos::{html, prelude::*, svg};
use tailwind_variants::tv;

tv! {
    pub sonner_style {
        slots: {
            base: "toaster group pointer-events-none fixed right-6 bottom-6 z-[999999999] w-[356px] max-[600px]:inset-x-4 max-[600px]:bottom-4 max-[600px]:w-auto",
            notice: "pointer-events-auto absolute right-0 bottom-0 z-[calc(1000-var(--toast-index))] flex w-full items-center gap-1.5 rounded-(--radius) border border-border bg-popover p-4 text-[13px] text-popover-foreground shadow-[0_4px_12px_rgba(0,0,0,0.1)] [transform:translateY(0)] data-[expanded=false]:data-[front=false]:h-(--toast-frontmost-height) data-[expanded=false]:data-[front=false]:[transform:translateY(calc(-14px*var(--toast-index)))_scale(calc(1-var(--toast-index)*0.05))] data-[expanded=false]:data-[front=false]:[&>*]:opacity-0 data-[expanded=true]:h-(--toast-height) data-[expanded=true]:[transform:translateY(calc(-1*var(--toast-offset-y)-14px*var(--toast-index)))] data-[expanded=true]:after:absolute data-[expanded=true]:after:bottom-full data-[expanded=true]:after:h-[15px] data-[expanded=true]:after:w-full data-[expanded=true]:after:start-0 data-[visible=false]:pointer-events-none data-[visible=false]:opacity-0",
            content: "flex flex-col gap-0.5",
            title: "leading-[1.5] font-medium",
            description: "leading-[1.4] text-[#3f3f3f] dark:text-[#e8e8e8]",
            action: "ml-auto mr-0 flex h-6 shrink-0 cursor-pointer items-center rounded-[4px] border-0 bg-popover-foreground px-2 text-xs font-medium text-popover outline-none focus-visible:shadow-[0_0_0_2px_rgba(0,0,0,.4)]",
            cancel: "ml-auto mr-0 flex h-6 shrink-0 cursor-pointer items-center rounded-[4px] border-0 bg-black/[.08] px-2 text-xs font-medium text-popover-foreground outline-none dark:bg-[rgba(255,255,255,.3)] focus-visible:shadow-[0_0_0_2px_rgba(0,0,0,.4)]",
            close: "absolute start-0 top-0 z-1 flex size-5 -translate-x-[35%] -translate-y-[35%] cursor-pointer items-center justify-center rounded-full border border-[hsl(0,0%,93%)] bg-popover text-[hsl(0,0%,9%)] rtl:translate-x-[35%] dark:border-border dark:text-popover-foreground",
        },
    }
}

pub use super::toast::{
    Notifications, Toast, ToastAction, ToastOptions, ToastPoliteness, ToastPosition, ToastQueue,
    ToastStatus, use_notifications, use_toast_queue,
};
pub fn toaster() -> super::toast::ToasterBuilder {
    super::toast::toaster()
        .viewport(sonner_viewport)
        .close_button(false)
}

fn sonner_viewport(notifications: Notifications, class: Signal<String>, close: bool) -> AnyView {
    let queue = notifications.queue();
    let list = NodeRef::<html::Ol>::new();
    super::toast::measure_stack(
        queue.clone(),
        move || list.get_untracked().map(Into::into),
        true,
    );
    let hover = RwSignal::new(false);
    let focus = RwSignal::new(false);
    let position = use_context::<ToastPosition>().unwrap_or_default();
    let interaction_queue = queue.clone();
    Effect::new(move |_| {
        let _ = interaction_queue.toasts();
        // Removing a focused action does not dispatch focusout in every browser.
        // Reconcile after the list renders so later notices can expire normally.
        queue_microtask(move || {
            if let Some(el) = list.get_untracked() {
                focus.set(el.contains(document().active_element().as_ref().map(AsRef::as_ref)));
                hover.set(el.matches(":hover").unwrap_or(false));
            }
        });
    });
    let pause_queue = queue.clone();
    Effect::new(move |_| {
        if hover.get() || focus.get() {
            pause_queue.pause();
        } else {
            pause_queue.resume();
        }
    });
    let hotkey_queue = queue.clone();
    Effect::new(move |_| {
        let hotkey_queue = hotkey_queue.clone();
        let listener = window_event_listener(leptos::ev::keydown, move |e| {
            if e.alt_key() && e.code() == "KeyT" && !hotkey_queue.is_empty() {
                if let Some(el) = list.get_untracked() {
                    let _ = el.focus();
                }
            }
        });
        on_cleanup(move || listener.remove());
    });
    html::section()
        .child(html::style().child("@keyframes shadcn-sonner-status{from{opacity:0;transform:scale(.8)}to{opacity:1;transform:scale(1)}}"))
        .attr("aria-label", "Notifications alt+T").attr("aria-live", "polite").attr("aria-relevant", "additions text").attr("aria-atomic", "false").child(
        html::ol().node_ref(list).attr("tabindex", "-1").attr("data-sonner-toaster", "")
            .on(leptos::ev::mouseenter, move |_| hover.set(true))
            .on(leptos::ev::mouseleave, move |_| hover.set(false))
            .on(leptos::ev::focusin, move |_| focus.set(true))
            .on(leptos::ev::focusout, move |_| queue_microtask(move || {
                focus.set(list.get_untracked().is_some_and(|el| el.contains(document().active_element().as_ref().map(AsRef::as_ref))));
            }))
            .style(format!("font-family:ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,Segoe UI,Roboto,Helvetica Neue,Arial,Noto Sans,sans-serif;{}", position.style()))
            .class(move || sonner_style().base().class(class.get()).classes())
            .child(move || queue.toasts().into_iter().rev().enumerate().map(|(index, toast)| {
                let description = notifications.description(&toast.key);
                let options = notifications.options(&toast.key);
                let actions = options.cancel.clone().into_iter().map(|action| (action, true))
                    .chain(options.action.clone().into_iter().map(|action| (action, false)))
                    .map(|(action, cancel)| {
                        let queue = queue.clone();
                        let key = toast.key.clone();
                        html::button().r#type("button").attr("data-button", "true")
                            .attr("data-cancel", cancel.then_some("true"))
                            .class(if cancel { sonner_style().cancel().classes() } else { sonner_style().action().classes() })
                            .on(leptos::ev::click, move |_| { queue.remove(&key); (action.on_action)(); })
                            .child(action.label)
                    }).collect_view();
                let queue = queue.clone();
                html::li().attr("data-sonner-toast", "").attr("data-slot", "toast")
                    .attr("data-status", options.status.as_str())
                    .attr("data-front", (index == 0).to_string()).attr("data-visible", (index < 3).to_string())
                    .attr("data-expanded", move || (hover.get() || focus.get()).to_string())
                    .style(format!("--toast-index:{index};{}", if position.top() { "top:0;bottom:auto;transform:translateY(calc(var(--toast-offset-y) + 14px * var(--toast-index)))" } else { "" }))
                    .attr("role", match toast.politeness {ToastPoliteness::Polite => "status", ToastPoliteness::Assertive => "alert"})
                    .class(sonner_style().notice().classes())
                    .child((status_icon(options.status), html::div().class(sonner_style().content().classes()).child((
                        html::div().attr("data-title", "").class(sonner_style().title().classes()).child(toast.message),
                        description.map(|d| html::div().attr("data-description", "").class(sonner_style().description().classes()).child(d)),
                    )), actions, close.then(|| html::button().attr("type", "button").attr("aria-label", "Close toast")
                        .class(sonner_style().close().classes()).on(leptos::ev::click, move |_| queue.remove(&toast.key)).child(close_icon()))))
            }).collect_view())
    ).into_any()
}

fn status_icon(status: ToastStatus) -> impl IntoView {
    let artwork = match status {
        ToastStatus::Success => Some(SONNER_SUCCESS),
        ToastStatus::Error => Some(SONNER_ERROR),
        ToastStatus::Info => Some(SONNER_INFO),
        ToastStatus::Warning => Some(SONNER_WARNING),
        ToastStatus::Loading => Some(SONNER_LOADING),
        ToastStatus::Default => None,
    };
    artwork.map(|artwork| html::div().attr("data-icon", "").attr("aria-hidden", "true")
        .class("relative -ml-[3px] mr-1 flex size-4 shrink-0 items-center justify-start [&>svg]:-ml-px [&>svg]:shrink-0")
        // Keep the completed status animation, not merely its final identity
        // transform: Sonner retains its forwards-filled fade on promise SVGs.
        .child(if status == ToastStatus::Loading {
            html::div().class("absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 origin-center")
                .child(icon(artwork, "-ml-px size-4 shrink-0 animate-spin".into())).into_any()
        } else {
            icon(artwork, match status {
                ToastStatus::Success | ToastStatus::Error => "size-4 animate-[shadcn-sonner-status_300ms_ease_forwards]".into(),
                _ => "size-4".into(),
            }).into_any()
        }))
}

// The close button is Sonner's built-in 12px glyph, not the configurable
// icon-library glyph used for the Base UI toast.
fn close_icon() -> impl IntoView {
    svg::svg()
        .attr("aria-hidden", "true")
        .attr("width", "12")
        .attr("height", "12")
        .attr("viewBox", "0 0 24 24")
        .attr("fill", "none")
        .attr("stroke", "currentColor")
        .attr("stroke-width", "1.5")
        .attr("stroke-linecap", "round")
        .attr("stroke-linejoin", "round")
        .child((
            svg::line()
                .attr("x1", "18")
                .attr("y1", "6")
                .attr("x2", "6")
                .attr("y2", "18"),
            svg::line()
                .attr("x1", "6")
                .attr("y1", "6")
                .attr("x2", "18")
                .attr("y2", "18"),
        ))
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
