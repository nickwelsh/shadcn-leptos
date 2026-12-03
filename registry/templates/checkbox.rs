use super::icons::CHECKBOX_CHECK;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub checkbox_style {
        slots: {
            indicator: "{{checkbox.Checkbox.span1}} hidden peer-checked:grid peer-indeterminate:grid",
            label: "sr-only",
            base: "{{checkbox.Checkbox.CheckboxPrimitive1}} [&>input]:sr-only has-focus-visible:ring-2 [&:has(input:checked)_[data-slot=checkbox-indicator]]:grid [&:has(input:indeterminate)_[data-slot=checkbox-indicator]]:grid",
        },
    }
}

pub struct CheckboxBuilder {
    props: leptos_aria_checkbox::CheckboxProps,
}
pub fn checkbox() -> CheckboxBuilder {
    CheckboxBuilder {
        props: leptos_aria_checkbox::CheckboxProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl CheckboxBuilder {
    pub fn default_selected(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.default_selected = value.into();
        self
    }
    pub fn selected(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.is_selected = Some(value.into());
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.is_disabled = value.into();
        self
    }
    pub fn read_only(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.is_read_only = value.into();
        self
    }
    pub fn indeterminate(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.is_indeterminate = value.into();
        self
    }
    pub fn on_change(mut self, value: impl Fn(bool) + Send + Sync + 'static) -> Self {
        self.props.on_change = Some(Box::new(value));
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.props.class = value.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        mut self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        let styles = checkbox_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(move || {
            let child = children();
            (
                html::span()
                    .attr("data-slot", "checkbox-indicator")
                    .class(checkbox_style().indicator().classes())
                    .child(icon(CHECKBOX_CHECK, String::new())),
                html::span()
                    .class(checkbox_style().label().classes())
                    .child(child),
            )
        });
        leptos_aria_checkbox::Checkbox(self.props).add_any_attr(
            leptos::attr::custom::custom_attribute("data-slot", "checkbox"),
        )
    }
}
