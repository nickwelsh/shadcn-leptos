use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub radio_group_style {
        slots: {
            base: "{{radio-group.RadioGroup.RadioGroupPrimitive1}}",
            indicator: "{{radio-group.RadioGroupItem.span1}}",
            dot: "{{radio-group.RadioGroupItem.span2}} hidden group-has-checked/radio-group-item:block",
            item: "{{radio-group.RadioGroupItem.RadioPrimitive1}} [&>input]:sr-only",
        },
    }
}

pub struct RadioGroupBuilder {
    props: leptos_aria_radio::RadioGroupProps,
}
pub fn radio_group() -> RadioGroupBuilder {
    RadioGroupBuilder {
        props: leptos_aria_radio::RadioGroupProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl RadioGroupBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.props.name = Some(value.into());
        self
    }
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.props.label = Some(value.into());
        self
    }
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.props.default_value = Some(value.into());
        self
    }
    pub fn value(mut self, value: impl Into<Signal<Option<String>>>) -> Self {
        self.props.value = Some(value.into());
        self
    }
    pub fn on_change(mut self, value: impl Fn(Option<String>) + Send + Sync + 'static) -> Self {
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
        let styles = radio_group_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                let disabled = self.props.is_disabled;
                leptos_aria_radio::RadioGroup(self.props)
                    .add_any_attr(leptos::attr::custom::custom_attribute(
                        "data-slot",
                        "radio-group",
                    ))
                    .add_any_attr(leptos::attr::aria_orientation("vertical"))
                    .add_any_attr(leptos::attr::aria_disabled(move || {
                        disabled.get().then_some("true")
                    }))
                    .add_any_attr(leptos::attr::custom::custom_attribute(
                        "data-orientation",
                        "vertical",
                    ))
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub struct RadioGroupItemBuilder {
    props: leptos_aria_radio::RadioProps,
}
pub fn radio_group_item(value: impl Into<String>) -> RadioGroupItemBuilder {
    RadioGroupItemBuilder {
        props: leptos_aria_radio::RadioProps::builder()
            .value(value)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl RadioGroupItemBuilder {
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
        let styles = radio_group_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.item().class(class.get()).classes());
        self.props.children = Children::to_children(move || {
            (
                html::span()
                    .attr("data-slot", "radio-group-indicator")
                    .class(radio_group_style().indicator().classes())
                    .child(html::span().class(radio_group_style().dot().classes())),
                children(),
            )
        });
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                leptos_aria_radio::Radio(self.props).add_any_attr(
                    leptos::attr::custom::custom_attribute("data-slot", "radio-group-item"),
                )
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}
