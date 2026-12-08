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
            close: "absolute start-0 top-0 z-1 flex size-5 -translate-x-[35%] -translate-y-[35%] cursor-pointer items-center justify-center rounded-full border border-[hsl(0,0%,93%)] bg-popover text-[hsl(0,0%,9%)] rtl:translate-x-[35%] dark:border-border dark:text-popover-foreground",
        },
    }
}

pub use super::toast::{
    Notifications, Toast, ToastPoliteness, ToastQueue, use_notifications, use_toast_queue,
};
pub fn toaster() -> super::toast::ToasterBuilder {
    super::toast::toaster()
        .viewport(sonner_viewport)
        .close_button(false)
}

fn sonner_viewport(notifications: Notifications, class: Signal<String>, close: bool) -> AnyView {
    let queue = notifications.queue();
    let list = NodeRef::<html::Ol>::new();
    super::toast::measure_stack(queue.clone(), move || list.get_untracked().map(Into::into), true);
    let hover = RwSignal::new(false);
    let focus = RwSignal::new(false);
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
    html::section().attr("aria-label", "Notifications alt+T").attr("aria-live", "polite").attr("aria-relevant", "additions text").attr("aria-atomic", "false").child(
        html::ol().node_ref(list).attr("tabindex", "-1").attr("data-sonner-toaster", "")
            .on(leptos::ev::mouseenter, move |_| hover.set(true))
            .on(leptos::ev::mouseleave, move |_| hover.set(false))
            .on(leptos::ev::focusin, move |_| focus.set(true))
            .on(leptos::ev::focusout, move |_| focus.set(false))
            .style("font-family:ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,Segoe UI,Roboto,Helvetica Neue,Arial,Noto Sans,sans-serif")
            .class(move || sonner_style().base().class(class.get()).classes())
            .child(move || queue.toasts().into_iter().rev().enumerate().map(|(index, toast)| {
                let description = notifications.description(&toast.key);
                let queue = queue.clone();
                html::li().attr("data-sonner-toast", "").attr("data-slot", "toast")
                    .attr("data-front", (index == 0).to_string()).attr("data-visible", (index < 3).to_string())
                    .attr("data-expanded", move || (hover.get() || focus.get()).to_string())
                    .style(format!("--toast-index:{index}"))
                    .attr("role", match toast.politeness {ToastPoliteness::Polite => "status", ToastPoliteness::Assertive => "alert"})
                    .class(sonner_style().notice().classes())
                    .child((html::div().class(sonner_style().content().classes()).child((
                        html::div().attr("data-title", "").class(sonner_style().title().classes()).child(toast.message),
                        description.map(|d| html::div().attr("data-description", "").class(sonner_style().description().classes()).child(d)),
                    )), close.then(|| html::button().attr("type", "button").attr("aria-label", "Close toast")
                        .class(sonner_style().close().classes()).on(leptos::ev::click, move |_| queue.remove(&toast.key)).child(close_icon()))))
            }).collect_view())
    ).into_any()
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
