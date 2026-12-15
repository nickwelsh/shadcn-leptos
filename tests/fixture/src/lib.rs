mod catalog;
pub mod view_catalog;

use components::ui::{
    button::{ButtonVariant, button},
    select::{SelectOption, select},
};
use leptos::{html, prelude::*};

pub fn app() -> impl IntoView {
    let count = RwSignal::new(0);
    let selected = RwSignal::new(String::from("none"));
    let mut disabled = SelectOption::new("berry", "Blackberry");
    disabled.disabled = true;

    let form = html::form()
        .child(
            button()
                .variant(ButtonVariant::Outline)
                .on_press(move |_| count.update(|n| *n += 1))
                .child(move || format!("Pressed {}", count.get())),
        )
        .child(
            select("fruit", "Fruit")
                .name("fruit")
                .placeholder("Choose a fruit")
                .on_change(move |key| selected.set(key))
                .options([
                    SelectOption::new("a", "Apple"),
                    disabled,
                    SelectOption::new("sku-42", "Cherry"),
                ]),
        )
        .child(html::output().id("selection").child(move || selected.get()))
        .child(html::button().r#type("reset").child("Reset"));
    (form, catalog::examples(), catalog::other_families())
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    leptos::mount::hydrate_body(app);
}
