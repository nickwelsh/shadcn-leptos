use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub input_otp_style {
        slots: {
            base: "{{input-otp.InputOTP.OTPInput1}}",
            cell: "{{input-otp.InputOTPSlot.div1|[&_.leptos-aria-otp-field__cell]:}}",
        },
    }
}

pub struct InputOtpBuilder {
    length: usize,
    label: String,
    disabled: Signal<bool>,
    value: Option<Signal<String>>,
    on_change: Option<leptos_aria_text_field::BoxedTextChangeCallback>,
}
pub fn input_otp(label: impl Into<String>) -> InputOtpBuilder {
    InputOtpBuilder {
        length: 6,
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
        use leptos_aria_text_field::OneTimePasswordField;
        let class = [
            input_otp_style().base().classes(),
            input_otp_style().cell().classes(),
        ]
        .join(" ");
        view! { <OneTimePasswordField length=self.length label=self.label is_disabled=self.disabled nostrip:value=self.value nostrip:on_change=self.on_change class=class /> }
    }
}
