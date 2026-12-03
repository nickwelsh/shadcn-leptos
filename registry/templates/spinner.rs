use super::icons::SPINNER;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub spinner_style {
        slots: {
            base: "{{spinner.Spinner.IconPlaceholder1}}",
        },
    }
}

pub fn spinner() -> impl IntoView {
    html::span()
        .attr("role", "status")
        .attr("aria-label", "Loading")
        .attr("data-slot", "spinner")
        .child(icon(SPINNER, spinner_style().base().classes()))
}
