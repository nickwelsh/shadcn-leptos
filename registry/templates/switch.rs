use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub switch_style {
        slots: {
            thumb: "{{switch.Switch.span1}}",
            base: "{{switch.Switch.SwitchPrimitive1}}",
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

pub use switch_style::Size as SwitchSize;

pub struct SwitchBuilder {
    size: SwitchSize,
    read_only: Signal<bool>,
    name: Option<String>,
    value: String,
    required: Signal<bool>,
    props: leptos_aria_toggle::SwitchProps,
}
pub fn switch() -> SwitchBuilder {
    SwitchBuilder {
        size: SwitchSize::Default,
        read_only: false.into(),
        name: None,
        value: "on".into(),
        required: false.into(),
        props: leptos_aria_toggle::SwitchProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl SwitchBuilder {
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
    pub fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
        self
    }
    pub fn default_checked(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.default_checked = value.into();
        self
    }
    pub fn checked(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.is_checked = Some(value.into());
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.is_disabled = value.into();
        self
    }
    pub fn read_only(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.read_only = value.into();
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
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        let state = leptos_aria_toggle::use_toggle_state(leptos_aria_toggle::UseToggleStateProps {
            default_selected: Some(self.props.default_checked.get_untracked()),
            is_selected: self.props.is_checked,
            on_change: self.props.on_change,
            ..Default::default()
        });
        let checked = state.selected_signal();
        let disabled = self.props.is_disabled;
        let read_only = self.read_only;
        let class = self.props.class;
        let required = self.required;
        let validated = RwSignal::new(false);
        let invalid =
            move || validated.get() && required.get() && !checked.get() && !disabled.get();
        html::label()
            .attr("data-slot", "switch")
            .attr("data-size", self.size.as_str())
            .attr("data-selected", move || checked.get().then_some("true"))
            .attr("data-disabled", move || disabled.get().then_some("true"))
            .attr("data-readonly", move || read_only.get().then_some("true"))
            .attr("data-invalid", move || invalid().then_some("true"))
            .class(move || switch_style().base().class(class.get()).classes())
            .child((
                html::input()
                    .r#type("checkbox")
                    .name(self.name)
                    .value(self.value)
                    .required(move || required.get())
                    .role("switch")
                    .class("sr-only")
                    .checked(move || checked.get())
                    .prop("checked", move || checked.get())
                    .disabled(move || disabled.get())
                    .attr("aria-invalid", move || invalid().then_some("true"))
                    .attr("aria-readonly", move || read_only.get().then_some("true"))
                    .on(leptos::ev::invalid, move |_| validated.set(true))
                    .on(leptos::ev::click, move |e| {
                        if read_only.get_untracked() {
                            e.prevent_default();
                        }
                    })
                    .on(leptos::ev::change, move |e| {
                        let input = event_target::<leptos::web_sys::HtmlInputElement>(&e);
                        state.set_selected(input.checked());
                        input.set_checked(checked.get_untracked());
                        validated.set(true);
                    }),
                html::span()
                    .attr("data-slot", "switch-thumb")
                    .attr("data-selected", move || checked.get().then_some("true"))
                    .class(switch_style().thumb().classes()),
                children(),
            ))
    }
}

#[leptos::component]
pub fn Switch(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] name: Option<String>,
    #[prop(optional, into)] value: Option<String>,
    #[prop(optional, into)] required: Option<Signal<bool>>,
    #[prop(optional)] size: Option<SwitchSize>,
    #[prop(optional, into)] default_checked: Option<Signal<bool>>,
    #[prop(optional, into)] checked: Option<Signal<bool>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] read_only: Option<Signal<bool>>,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = switch();
    if let Some(name) = name {
        builder = builder.name(name);
    }
    if let Some(value) = value {
        builder = builder.value(value);
    }
    if let Some(required) = required {
        builder = builder.required(required);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(default_checked) = default_checked {
        builder = builder.default_checked(default_checked);
    }
    if let Some(checked) = checked {
        builder = builder.checked(checked);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(read_only) = read_only {
        builder = builder.read_only(read_only);
    }
    if let Some(on_change) = on_change {
        builder = builder.on_change(move |a| on_change.run(a));
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}
