use leptos::prelude::*;
pub use leptos_aria_toggle::ToggleGroupMode;
use tailwind_variants::tv;

tv! {
    pub toggle_group_style {
        slots: {
            base: "{{toggle-group.ToggleGroup.ToggleGroupPrimitive1}}",
            item: "{{toggle-group.ToggleGroupItem.TogglePrimitive1}} {{toggle.toggleVariants.base}}",
        },
        variants: {
            variant: {
                Default => { item: "{{toggle.toggleVariants.variant.default}}" },
                Outline => { item: "{{toggle.toggleVariants.variant.outline}}" },
            },
            size: {
                Default => { item: "{{toggle.toggleVariants.size.default}}" },
                Sm => { item: "{{toggle.toggleVariants.size.sm}}" },
                Lg => { item: "{{toggle.toggleVariants.size.lg}}" },
            },
            orientation: {
                Horizontal => { base: "" },
                Vertical => { base: "" },
            },
        },
        defaults: { variant: Default, size: Default, orientation: Horizontal },
    }
}

pub use toggle_group_style::{
    Orientation as ToggleGroupOrientation, Size as ToggleGroupSize, Variant as ToggleGroupVariant,
};

pub struct ToggleGroupBuilder {
    variant: ToggleGroupVariant,
    size: ToggleGroupSize,
    orientation: ToggleGroupOrientation,
    props: leptos_aria_toggle::ToggleGroupProps,
}
pub fn toggle_group() -> ToggleGroupBuilder {
    ToggleGroupBuilder {
        variant: ToggleGroupVariant::Default,
        size: ToggleGroupSize::Default,
        orientation: ToggleGroupOrientation::Horizontal,
        props: leptos_aria_toggle::ToggleGroupProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl ToggleGroupBuilder {
    pub fn variant(mut self, v: ToggleGroupVariant) -> Self {
        self.variant = v;
        self
    }
    pub fn size(mut self, v: ToggleGroupSize) -> Self {
        self.size = v;
        self
    }
    pub fn orientation(mut self, v: ToggleGroupOrientation) -> Self {
        self.orientation = v;
        self
    }
    pub fn mode(mut self, value: impl Into<Signal<ToggleGroupMode>>) -> Self {
        self.props.mode = value.into();
        self
    }
    pub fn default_value(mut self, value: impl Into<Vec<String>>) -> Self {
        self.props.default_value = value.into();
        self
    }
    pub fn value(mut self, value: impl Into<Signal<Vec<String>>>) -> Self {
        self.props.value = Some(value.into());
        self
    }
    pub fn on_change(mut self, value: impl Fn(Vec<String>) + Send + Sync + 'static) -> Self {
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
        let styles = toggle_group_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                provide_context(GroupStyle(self.variant, self.size));
                leptos_aria_toggle::ToggleGroup(self.props)
                    .add_any_attr(leptos::attr::custom::custom_attribute(
                        "data-slot",
                        "toggle-group",
                    ))
                    .add_any_attr(leptos::attr::custom::custom_attribute(
                        "data-orientation",
                        self.orientation.as_str(),
                    ))
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub struct ToggleGroupItemBuilder {
    props: leptos_aria_toggle::ToggleGroupItemProps,
}
pub fn toggle_group_item(value: impl Into<String>) -> ToggleGroupItemBuilder {
    ToggleGroupItemBuilder {
        props: leptos_aria_toggle::ToggleGroupItemProps::builder()
            .value(value)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl ToggleGroupItemBuilder {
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
        self.props.children = Children::to_children(children);
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                let GroupStyle(variant, size) = expect_context::<GroupStyle>();
                let class = self.props.class;
                self.props.class = Signal::derive(move || {
                    toggle_group_style()
                        .variant(variant)
                        .size(size)
                        .item()
                        .class(class.get())
                        .classes()
                });
                leptos_aria_toggle::ToggleGroupItem(self.props).add_any_attr(
                    leptos::attr::custom::custom_attribute("data-slot", "toggle-group-item"),
                )
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

#[derive(Clone, Copy)]
struct GroupStyle(ToggleGroupVariant, ToggleGroupSize);
