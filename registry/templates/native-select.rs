use super::icons::NATIVE_SELECT_TRIGGER;
use super::icons::icon_with_slot;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub native_select_style {
        slots: {
            base: "{{native-select.NativeSelect.select1}}",
            option: "{{native-select.NativeSelectOption.option1}}",
            opt_group: "{{native-select.NativeSelectOptGroup.optgroup1}}",
            wrapper: "{{native-select.NativeSelect.div1}}",
            icon: "{{native-select.NativeSelect.IconPlaceholder1}}",
        },
        variants: {
            size: {
                Default => { base: "" },
                Sm => { base: "" },
            },
        },
        defaults: { size: Default },
    }
}

pub use native_select_style::Size as NativeSelectSize;
pub struct NativeSelectBuilder {
    size: NativeSelectSize,
    id: Option<String>,
    name: Option<String>,
    label: Option<String>,
    disabled: Signal<bool>,
    required: bool,
    on_change: Option<Callback<String>>,
}
pub fn native_select() -> NativeSelectBuilder {
    NativeSelectBuilder {
        size: NativeSelectSize::Default,
        id: None,
        name: None,
        label: None,
        disabled: false.into(),
        required: false,
        on_change: None,
    }
}
impl NativeSelectBuilder {
    pub fn size(mut self, value: NativeSelectSize) -> Self {
        self.size = value;
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
    pub fn on_change(mut self, change: impl Fn(String) + Send + Sync + 'static) -> Self {
        self.on_change = Some(Callback::new(change));
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Select, impl leptos::attr::Attribute, ()> {
        html::select()
            .attr("id", self.id)
            .attr("name", self.name)
            .attr("aria-label", self.label)
            .disabled(move || self.disabled.get())
            .required(self.required)
            .on(leptos::ev::change, move |event| {
                if let Some(change) = self.on_change {
                    change.run(event_target_value(&event));
                }
            })
            .attr("data-slot", "native-select")
            .attr("data-size", self.size.as_str())
            .class(native_select_style().size(self.size).base().classes())
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        native_select_wrapper()
            .attr("data-size", self.size.as_str())
            .child((
                self.element().child(child),
                icon_with_slot(
                    NATIVE_SELECT_TRIGGER,
                    native_select_style().icon().classes(),
                    "native-select-icon",
                ),
            ))
    }
}

pub fn native_select_option() -> html::HtmlElement<html::Option_, impl leptos::attr::Attribute, ()>
{
    html::option()
        .attr("data-slot", "native-select-option")
        .class(native_select_style().option().classes())
}

pub fn native_select_opt_group()
-> html::HtmlElement<html::Optgroup, impl leptos::attr::Attribute, ()> {
    html::optgroup()
        .attr("data-slot", "native-select-optgroup")
        .class(native_select_style().opt_group().classes())
}

pub fn native_select_wrapper() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "native-select-wrapper")
        .class(native_select_style().wrapper().classes())
}
