use iconify::svg;
use leptos::tachys::html::InertElement;

/// Render trusted, compile-time SVG artwork as a single decorative SVG element.
pub(super) fn icon(svg: &'static str, class: String) -> InertElement {
    let class = class
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;");
    InertElement::new(svg.replacen(
        "<svg",
        &format!(r#"<svg aria-hidden="true" focusable="false" class="{class}""#),
        1,
    ))
}

pub(super) fn icon_with_slot(svg: &'static str, class: String, slot: &'static str) -> InertElement {
    let class = class
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;");
    InertElement::new(svg.replacen(
        "<svg",
        &format!(r#"<svg data-slot="{slot}" aria-hidden="true" focusable="false" class="{class}""#),
        1,
    ))
}
