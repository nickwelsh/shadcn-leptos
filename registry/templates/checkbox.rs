use super::icons::CHECKBOX_CHECK;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub checkbox_style {
        slots: {
            indicator: "{{checkbox.Checkbox.span1}}",
            base: "{{checkbox.Checkbox.CheckboxPrimitive1}} [&>input]:sr-only",
        },
    }
}

pub struct CheckboxBuilder {
    props: leptos_aria_checkbox::CheckboxProps,
    name: Option<String>,
    value: String,
    required: Signal<bool>,
}
pub fn checkbox() -> CheckboxBuilder {
    CheckboxBuilder {
        name: None,
        value: "on".into(),
        required: false.into(),
        props: leptos_aria_checkbox::CheckboxProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl CheckboxBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
    pub fn required(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.required = value.into();
        self
    }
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
        let mixed = self.props.is_indeterminate;
        let disabled = self.props.is_disabled;
        let read_only = self.props.is_read_only;
        // The primitive does not expose its selected state to the indicator.
        // Share one signal with it, including for initially-uncontrolled boxes.
        let selected = self.props.is_selected.unwrap_or_else(|| {
            let value = RwSignal::new(self.props.default_selected.get_untracked());
            let on_change = self.props.on_change.take();
            self.props.on_change = Some(Box::new(move |checked| {
                value.set(checked);
                if let Some(on_change) = &on_change {
                    on_change(checked);
                }
            }));
            value.into()
        });
        let on_change = self.props.on_change;
        let required = self.required;
        let validated = RwSignal::new(false);
        let invalid =
            move || validated.get() && required.get() && !selected.get() && !disabled.get();
        html::label()
            .attr("data-slot", "checkbox")
            .attr("data-selected", move || selected.get().then_some("true"))
            .attr("data-indeterminate", move || mixed.get().then_some("true"))
            .attr("data-disabled", move || disabled.get().then_some("true"))
            .attr("data-readonly", move || read_only.get().then_some("true"))
            .attr("data-invalid", move || invalid().then_some("true"))
            .class(move || styles.base().class(class.get()).classes())
            .on(leptos::ev::mousedown, |e| e.prevent_default())
            .child((
                html::input()
                    .r#type("checkbox")
                    .name(self.name)
                    .value(self.value)
                    .required(move || required.get())
                    .disabled(move || disabled.get())
                    .readonly(move || read_only.get())
                    .checked(move || selected.get())
                    .prop("checked", move || selected.get())
                    .prop("indeterminate", move || mixed.get())
                    .attr("aria-invalid", move || invalid().then_some("true"))
                    .on(leptos::ev::invalid, move |_| validated.set(true))
                    .on(leptos::ev::click, move |e| {
                        if read_only.get_untracked() {
                            e.prevent_default();
                        }
                    })
                    .on(leptos::ev::change, move |e| {
                        let input = event_target::<leptos::web_sys::HtmlInputElement>(&e);
                        if !disabled.get_untracked() && !read_only.get_untracked() {
                            if let Some(on_change) = &on_change {
                                on_change(input.checked());
                            }
                        }
                        input.set_checked(selected.get_untracked());
                        input.set_indeterminate(mixed.get_untracked());
                        validated.set(true);
                    }),
                html::span()
                    .attr("data-slot", "checkbox-indicator")
                    .class(checkbox_style().indicator().classes())
                    .child(move || {
                        (selected.get() || mixed.get()).then(|| icon(CHECKBOX_CHECK, String::new()))
                    }),
                children(),
            ))
    }
}

#[leptos::component]
pub fn Checkbox(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] name: Option<String>,
    #[prop(optional, into)] value: Option<String>,
    #[prop(optional, into)] required: Option<Signal<bool>>,
    #[prop(optional, into)] default_selected: Option<Signal<bool>>,
    #[prop(optional, into)] selected: Option<Signal<bool>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] read_only: Option<Signal<bool>>,
    #[prop(optional, into)] indeterminate: Option<Signal<bool>>,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = checkbox();
    if let Some(name) = name {
        builder = builder.name(name);
    }
    if let Some(value) = value {
        builder = builder.value(value);
    }
    if let Some(required) = required {
        builder = builder.required(required);
    }
    if let Some(default_selected) = default_selected {
        builder = builder.default_selected(default_selected);
    }
    if let Some(selected) = selected {
        builder = builder.selected(selected);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(read_only) = read_only {
        builder = builder.read_only(read_only);
    }
    if let Some(indeterminate) = indeterminate {
        builder = builder.indeterminate(indeterminate);
    }
    if let Some(on_change) = on_change {
        builder = builder.on_change(move |a| on_change.run(a));
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}
