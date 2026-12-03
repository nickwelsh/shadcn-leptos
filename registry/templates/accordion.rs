use super::icons::ACCORDION_COLLAPSE;
use super::icons::ACCORDION_EXPAND;
use super::icons::icon;
use leptos::{html, prelude::*};
pub use leptos_aria_accordion::AccordionMode;
use tailwind_variants::tv;

tv! {
    pub accordion_style {
        slots: {
            base: "{{accordion.Accordion.AccordionPrimitive1}}",
            item: "{{accordion.AccordionItem.AccordionItemPrimitive1}}",
            header: "{{accordion.AccordionTrigger.AccordionHeaderPrimitive1}}",
            expand_icon: "{{accordion.AccordionTrigger.IconPlaceholder1}}",
            collapse_icon: "{{accordion.AccordionTrigger.IconPlaceholder2}}",
            trigger: "{{accordion.AccordionTrigger.AccordionTriggerPrimitive1}}",
            body: "{{accordion.AccordionContent.div1}}",
            content: "{{accordion.AccordionContent.AccordionContentPrimitive1}}",
        },
    }
}

pub struct AccordionBuilder {
    props: leptos_aria_accordion::AccordionProps,
}
pub fn accordion() -> AccordionBuilder {
    AccordionBuilder {
        props: leptos_aria_accordion::AccordionProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl AccordionBuilder {
    pub fn mode(mut self, value: impl Into<Signal<AccordionMode>>) -> Self {
        self.props.mode = value.into();
        self
    }
    pub fn default_open(mut self, value: impl Into<Vec<String>>) -> Self {
        self.props.default_open = value.into();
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
        let styles = accordion_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                leptos_aria_accordion::Accordion(self.props).add_any_attr(
                    leptos::attr::custom::custom_attribute("data-slot", "accordion"),
                )
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub struct AccordionItemBuilder {
    props: leptos_aria_accordion::AccordionItemProps,
}
pub fn accordion_item(key: impl Into<String>) -> AccordionItemBuilder {
    AccordionItemBuilder {
        props: leptos_aria_accordion::AccordionItemProps::builder()
            .key(key)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl AccordionItemBuilder {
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
        let styles = accordion_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.item().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                leptos_aria_accordion::AccordionItem(self.props).add_any_attr(
                    leptos::attr::custom::custom_attribute("data-slot", "accordion-item"),
                )
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub struct AccordionTriggerBuilder {
    props: leptos_aria_accordion::AccordionTriggerProps,
}
pub fn accordion_trigger() -> AccordionTriggerBuilder {
    AccordionTriggerBuilder {
        props: leptos_aria_accordion::AccordionTriggerProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl AccordionTriggerBuilder {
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
        let styles = accordion_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.trigger().class(class.get()).classes());
        self.props.children = Children::to_children(move || {
            let child = children();
            (
                child,
                icon(ACCORDION_EXPAND, accordion_style().expand_icon().classes()),
                icon(
                    ACCORDION_COLLAPSE,
                    accordion_style().collapse_icon().classes(),
                ),
            )
        });
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                html::h3()
                    .class(accordion_style().header().classes())
                    .child(
                        leptos_aria_accordion::AccordionTrigger(self.props).add_any_attr(
                            leptos::attr::custom::custom_attribute(
                                "data-slot",
                                "accordion-trigger",
                            ),
                        ),
                    )
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub struct AccordionContentBuilder {
    props: leptos_aria_accordion::AccordionPanelProps,
}
pub fn accordion_content() -> AccordionContentBuilder {
    AccordionContentBuilder {
        props: leptos_aria_accordion::AccordionPanelProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl AccordionContentBuilder {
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
        let styles = accordion_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.content().class(class.get()).classes());
        self.props.children = Children::to_children(move || {
            let child = children();
            html::div()
                .class(accordion_style().body().classes())
                .child(child)
        });
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                leptos_aria_accordion::AccordionPanel(self.props).add_any_attr(
                    leptos::attr::custom::custom_attribute("data-slot", "accordion-content"),
                )
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}
