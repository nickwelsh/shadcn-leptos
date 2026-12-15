use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub toggle_style {
        slots: {
            base: "{{toggle.Toggle.TogglePrimitive1}}",
        },
        variants: {
            variant: {
                Default => { base: "{{toggle.toggleVariants.variant.default}}" },
                Outline => { base: "{{toggle.toggleVariants.variant.outline}}" },
            },
            size: {
                Default => { base: "{{toggle.toggleVariants.size.default}}" },
                Sm => { base: "{{toggle.toggleVariants.size.sm}}" },
                Lg => { base: "{{toggle.toggleVariants.size.lg}}" },
            },
        },
        defaults: { variant: Default, size: Default },
    }
}

pub use toggle_style::Variant as ToggleVariant;

pub use leptos_aria_button::ButtonType as ToggleButtonType;
pub use leptos_aria_interactions::PressEvent;
pub use toggle_style::Size as ToggleSize;

pub struct ToggleBuilder {
    props: leptos_aria_toggle::ToggleButtonProps,
    variant: ToggleVariant,
    size: ToggleSize,
}
pub fn toggle() -> ToggleBuilder {
    ToggleBuilder {
        props: leptos_aria_toggle::ToggleButtonProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
        variant: ToggleVariant::Default,
        size: ToggleSize::Default,
    }
}
impl ToggleBuilder {
    pub fn button_type(mut self, value: impl Into<Signal<ToggleButtonType>>) -> Self {
        self.props.r#type = value.into();
        self
    }
    pub fn on_press(mut self, press: impl Fn(&PressEvent) + Send + Sync + 'static) -> Self {
        self.props.on_press = Some(Box::new(press));
        self
    }
    pub fn variant(mut self, value: ToggleVariant) -> Self {
        self.variant = value;
        self
    }
    pub fn size(mut self, value: ToggleSize) -> Self {
        self.size = value;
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
    pub fn on_change(mut self, value: impl Fn(bool) + Send + Sync + 'static) -> Self {
        self.props.on_change = Some(Box::new(value));
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.is_disabled = value.into();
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
        let styles = toggle_style().variant(self.variant).size(self.size);
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        let state = leptos_aria_toggle::use_toggle_state(leptos_aria_toggle::UseToggleStateProps {
            default_selected: Some(self.props.default_selected.get_untracked()),
            is_selected: self.props.is_selected,
            on_change: self.props.on_change.take(),
            ..Default::default()
        });
        let selected = state.selected_signal();
        let disabled = self.props.is_disabled;
        self.props.is_selected = Some(selected);
        self.props.on_change = Some(Box::new(move |next| state.set_selected(next)));
        use leptos::attr::custom::custom_attribute as attr;
        leptos_aria_toggle::ToggleButton(self.props)
            // The press primitive focuses before the browser's default
            // mousedown. Match native pointer focus without a keyboard ring.
            .add_any_attr(leptos::ev::on(
                leptos::ev::capture(leptos::ev::pointerdown),
                |event| {
                    use leptos::{
                        wasm_bindgen::JsCast,
                        web_sys::{FocusOptions, HtmlElement},
                    };
                    if event.button() == 0 && event.pointer_type() != "touch" {
                        if let Some(button) = event
                            .current_target()
                            .and_then(|target| target.dyn_into::<HtmlElement>().ok())
                        {
                            let options = FocusOptions::new();
                            options.set_prevent_scroll(true);
                            options.set_focus_visible(false);
                            let _ = button.focus_with_options(&options);
                        }
                    }
                },
            ))
            .add_any_attr(attr("data-slot", "toggle"))
            .add_any_attr(attr("data-selected", move || {
                selected.get().then_some("true")
            }))
            .add_any_attr(attr("data-disabled", move || {
                disabled.get().then_some("true")
            }))
    }
}

#[leptos::component]
pub fn Toggle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] button_type: Option<Signal<ToggleButtonType>>,
    #[prop(optional)] on_press: Option<Box<dyn Fn(&PressEvent) + Send + Sync>>,
    #[prop(optional)] variant: Option<ToggleVariant>,
    #[prop(optional)] size: Option<ToggleSize>,
    #[prop(optional, into)] default_selected: Option<Signal<bool>>,
    #[prop(optional, into)] selected: Option<Signal<bool>>,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = toggle();
    if let Some(button_type) = button_type {
        builder = builder.button_type(button_type);
    }
    if let Some(on_press) = on_press {
        builder = builder.on_press(on_press);
    }
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(default_selected) = default_selected {
        builder = builder.default_selected(default_selected);
    }
    if let Some(selected) = selected {
        builder = builder.selected(selected);
    }
    if let Some(on_change) = on_change {
        builder = builder.on_change(move |a| on_change.run(a));
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}
