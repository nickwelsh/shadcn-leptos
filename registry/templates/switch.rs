use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub switch_style {
        slots: {
            thumb: "{{switch.Switch.span1}}",
            label: "sr-only",
            base: "{{switch.Switch.SwitchPrimitive1}} [&>input]:sr-only has-focus-visible:ring-2",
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
    props: leptos_aria_toggle::SwitchProps,
}
pub fn switch() -> SwitchBuilder {
    SwitchBuilder {
        size: SwitchSize::Default,
        props: leptos_aria_toggle::SwitchProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl SwitchBuilder {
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
        let styles = switch_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(move || {
            let child = children();
            (
                html::span()
                    .attr("data-slot", "switch-thumb")
                    .class(switch_style().thumb().classes()),
                html::span()
                    .class(switch_style().label().classes())
                    .child(child),
            )
        });
        leptos_aria_toggle::Switch(self.props)
            .add_any_attr(leptos::attr::custom::custom_attribute(
                "data-slot",
                "switch",
            ))
            .add_any_attr(leptos::attr::custom::custom_attribute(
                "data-size",
                self.size.as_str(),
            ))
    }
}
