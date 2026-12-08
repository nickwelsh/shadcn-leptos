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
        self.props.is_selected = Some(selected);
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(move || {
            (
                html::span()
                    .attr("data-slot", "checkbox-indicator")
                    .class(checkbox_style().indicator().classes())
                    .child(move || {
                        (selected.get() || mixed.get()).then(|| icon(CHECKBOX_CHECK, String::new()))
                    }),
                children(),
            )
        });
        use leptos::attr::custom::custom_attribute as attr;
        leptos_aria_checkbox::Checkbox(self.props)
            .add_any_attr(attr("data-slot", "checkbox"))
            .add_any_attr(attr("data-selected", move || {
                selected.get().then_some("true")
            }))
            .add_any_attr(attr("data-indeterminate", move || {
                mixed.get().then_some("true")
            }))
            .add_any_attr(attr("data-disabled", move || {
                disabled.get().then_some("true")
            }))
            .add_any_attr(attr("data-readonly", move || {
                read_only.get().then_some("true")
            }))
            .add_any_attr(leptos::ev::on(
                leptos::ev::capture(leptos::ev::click),
                move |e| {
                    if read_only.get_untracked() {
                        e.prevent_default();
                    }
                },
            ))
            .add_any_attr(leptos::ev::on(leptos::ev::change, move |e| {
                // Native activation clears indeterminate and toggles checked even
                // if the owner of a controlled checkbox declined the change.
                let input = event_target::<leptos::web_sys::HtmlInputElement>(&e);
                input.set_checked(selected.get_untracked());
                input.set_indeterminate(mixed.get_untracked());
            }))
    }
}
