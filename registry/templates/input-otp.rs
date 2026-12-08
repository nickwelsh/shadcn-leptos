use super::icons::{INPUT_OTP_SEPARATOR, icon};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub input_otp_style {
        slots: {
            base: "pointer-events-none relative flex cursor-text items-center select-none has-disabled:cursor-default has-disabled:opacity-50",
            input: "{{input-otp.InputOTP.OTPInput1}} pointer-events-auto absolute inset-0 flex h-full w-full border-0 border-transparent bg-transparent text-left [font-family:monospace] text-[length:100cqh] leading-none tracking-[-0.5em] text-transparent tabular-nums caret-transparent shadow-none outline-0 outline-transparent selection:bg-transparent selection:text-transparent",
            group: "{{input-otp.InputOTPGroup.div1}}",
            cell: "{{input-otp.InputOTPSlot.div1}}",
            caret: "{{input-otp.InputOTPSlot.div2}}",
            line: "{{input-otp.InputOTPSlot.div3}}",
            separator: "{{input-otp.InputOTPSeparator.div1}}",
        },
    }
}

pub struct InputOtpBuilder {
    length: usize,
    split: Option<usize>,
    label: String,
    disabled: Signal<bool>,
    value: Option<Signal<String>>,
    on_change: Option<leptos_aria_text_field::BoxedTextChangeCallback>,
}
pub fn input_otp(label: impl Into<String>) -> InputOtpBuilder {
    InputOtpBuilder {
        length: 6,
        split: None,
        label: label.into(),
        disabled: false.into(),
        value: None,
        on_change: None,
    }
}
impl InputOtpBuilder {
    pub fn length(mut self, length: usize) -> Self {
        self.length = length;
        self
    }
    /// Separate two groups of slots after the given number of characters.
    pub fn split_after(mut self, index: usize) -> Self {
        self.split = Some(index);
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.disabled = value.into();
        self
    }
    pub fn value(mut self, value: impl Into<Signal<String>>) -> Self {
        self.value = Some(value.into());
        self
    }
    pub fn on_change(mut self, f: impl Fn(&str) + 'static) -> Self {
        self.on_change = Some(Box::new(f));
        self
    }
    pub fn render(self) -> impl IntoView {
        let length = self.length.max(1);
        let split = self
            .split
            .filter(|&i| i > 0 && i < length)
            .unwrap_or(length);
        let local = RwSignal::new(String::new());
        let value = self.value.unwrap_or_else(|| local.into());
        let input = NodeRef::<html::Input>::new();
        let selection = RwSignal::new(None::<(usize, usize)>);
        let sync_selection = move || {
            if let Some(el) = input.get_untracked() {
                let start = el.selection_start().ok().flatten().unwrap_or(0) as usize;
                let end = el.selection_end().ok().flatten().unwrap_or(0) as usize;
                selection.set(Some((start.min(length - 1), end)));
            }
        };
        let group = move |range: std::ops::Range<usize>| {
            html::div()
                .attr("data-slot", "input-otp-group")
                .class(input_otp_style().group().classes())
                .child(
                    range
                        .map(|i| {
                            let active = move || {
                                selection
                                    .get()
                                    .is_some_and(|(a, b)| i == a || (i > a && i < b))
                            };
                            let ch = move || value.get().chars().nth(i);
                            html::div()
                                .attr("data-slot", "input-otp-slot")
                                .attr("data-active", move || active().to_string())
                                .class(input_otp_style().cell().classes())
                                .child((
                                    move || ch().map(|c| c.to_string()),
                                    move || {
                                        (active() && ch().is_none()).then(|| {
                                            html::div()
                                                .class(input_otp_style().caret().classes())
                                                .child(
                                                    html::div()
                                                        .class(input_otp_style().line().classes()),
                                                )
                                        })
                                    },
                                ))
                        })
                        .collect_view(),
                )
        };
        let separator = || {
            html::div()
                .attr("role", "separator")
                .attr("data-slot", "input-otp-separator")
                .class(input_otp_style().separator().classes())
                .child(icon(INPUT_OTP_SEPARATOR, String::new()))
        };
        let field = html::input()
            .node_ref(input)
            .attr("data-slot", "input-otp")
            .attr("type", "text")
            .attr("aria-label", self.label)
            .attr("autocomplete", "one-time-code")
            .attr("inputmode", "numeric")
            .attr("spellcheck", "false")
            .attr("maxlength", length.to_string())
            .attr("value", value.get_untracked())
            .prop("value", move || value.get())
            .disabled(move || self.disabled.get())
            .class(input_otp_style().input().classes())
            .on(leptos::ev::input, move |e| {
                let next = event_target_value(&e);
                local.set(next.clone());
                if let Some(f) = &self.on_change {
                    f(&next);
                }
                if let (Some(controlled), Some(el)) = (self.value, input.get_untracked()) {
                    el.set_value(&controlled.get_untracked());
                }
                sync_selection();
            })
            .on(leptos::ev::focus, move |_| {
                if let Some(el) = input.get_untracked() {
                    let end = el.value().encode_utf16().count() as u32;
                    let _ = el.set_selection_range(end.min(length as u32 - 1), end);
                }
                sync_selection();
            })
            .on(leptos::ev::select, move |_| sync_selection())
            .on(leptos::ev::keyup, move |_| sync_selection())
            .on(leptos::ev::click, move |_| sync_selection())
            .on(leptos::ev::blur, move |_| selection.set(None));
        html::div()
            .class(input_otp_style().base().classes())
            .child((
                group(0..split),
                (split < length).then(|| (separator(), group(split..length))),
                html::div()
                    .class("absolute inset-0 [container-type:size]")
                    .child(field),
            ))
    }
}
