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
            .add_any_attr(attr("data-slot", "toggle"))
            .add_any_attr(attr("data-selected", move || {
                selected.get().then_some("true")
            }))
            .add_any_attr(attr("data-disabled", move || {
                disabled.get().then_some("true")
            }))
    }
}
