use super::icons::SPINNER;
use leptos::{prelude::*, tachys::html::InertElement};
use tailwind_variants::tv;

tv! {
    pub spinner_style {
        slots: {
            base: "{{spinner.Spinner.IconPlaceholder1}}",
        },
    }
}

pub fn spinner() -> impl IntoView {
    let class = spinner_style().base().classes();
    InertElement::new(SPINNER.replacen(
        "<svg",
        &format!(r#"<svg role="status" aria-label="Loading" data-slot="spinner" class="{class}""#),
        1,
    ))
}

#[leptos::component]
pub fn Spinner() -> impl IntoView {
    spinner()
}
