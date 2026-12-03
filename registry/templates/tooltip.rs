use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub tooltip_style {
        slots: {
            base: "{{tooltip.Tooltip.TooltipPrimitive1}}",
        },
    }
}

pub struct TooltipBuilder {
    props: leptos_aria_overlay::TooltipProps,
}
pub fn tooltip(label: impl Into<String>) -> TooltipBuilder {
    TooltipBuilder {
        props: leptos_aria_overlay::TooltipProps::builder()
            .label(label)
            .children(Children::to_children(|| ()))
            .trigger(leptos_aria_overlay::TooltipTrigger::Hover)
            .build(),
    }
}
impl TooltipBuilder {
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
        let styles = tooltip_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        leptos_aria_overlay::Tooltip(self.props)
    }
}
