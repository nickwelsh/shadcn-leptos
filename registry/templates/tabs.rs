use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub tabs_style {
        slots: {
            list: "{{tabs.TabsList.TabListPrimitive1}}",
            base: "{{tabs.Tabs.TabsPrimitive1}}",
            trigger: "{{tabs.TabsTrigger.TabPrimitive1}}",
            content: "{{tabs.TabsContent.TabPanelPrimitive1}}",
        },
        variants: {
            variant: {
                Default => { list: "{{tabs.tabsListVariants.variant.default}}" },
                Line => { list: "{{tabs.tabsListVariants.variant.line}}" },
            },
        },
        defaults: { variant: Default },
    }
}

pub use tabs_style::Variant as TabsVariant;
pub struct TabBuilder {
    key: String,
    label: String,
    disabled: Signal<bool>,
}
pub struct TabItem {
    tab: TabBuilder,
    content: Children,
}
pub fn tab(key: impl Into<String>, label: impl Into<String>) -> TabBuilder {
    TabBuilder {
        key: key.into(),
        label: label.into(),
        disabled: false.into(),
    }
}
impl TabBuilder {
    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> TabItem {
        TabItem {
            tab: self,
            content: Children::to_children(move || child),
        }
    }
}
pub struct TabsBuilder {
    id: String,
    label: String,
    initial: Option<String>,
    variant: TabsVariant,
}
pub fn tabs(id: impl Into<String>, label: impl Into<String>) -> TabsBuilder {
    TabsBuilder {
        id: id.into(),
        label: label.into(),
        initial: None,
        variant: TabsVariant::Default,
    }
}
impl TabsBuilder {
    pub fn default_value(mut self, key: impl Into<String>) -> Self {
        self.initial = Some(key.into());
        self
    }
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn items(self, items: impl IntoIterator<Item = TabItem>) -> impl IntoView {
        use leptos_aria_tabs::{Tab, TabPanel, TabPanelProps, TabProps, Tabs, TabsProps};
        let items: Vec<_> = items.into_iter().collect();
        let selected = self.initial.or_else(|| {
            items
                .iter()
                .find(|i| !i.tab.disabled.get_untracked())
                .map(|i| i.tab.key.clone())
        });
        let (triggers, panels): (Vec<_>, Vec<_>) = items
            .into_iter()
            .map(|i| {
                let key = format!("{}-{}", self.id, i.tab.key);
                ((key.clone(), i.tab.label, i.tab.disabled), (key, i.content))
            })
            .unzip();
        let owner = Owner::new();
        let tree = owner.with(|| {
            // The primitive provides the selection context to both lists of children.
            // Its tablist contains only tabs. Panels are siblings in the same owner.
            let styles = tabs_style().variant(self.variant);
            let props = TabsProps::builder()
                .class(styles.list().classes())
                .children(Children::to_children(move || {
                    triggers
                        .into_iter()
                        .map(|(key, label, disabled)| {
                            Tab(TabProps::builder()
                                .key(key)
                                .is_disabled(disabled)
                                .class(tabs_style().trigger().classes())
                                .children(Children::to_children(move || label))
                                .build())
                            .add_any_attr(leptos::attr::custom::custom_attribute(
                                "data-slot",
                                "tabs-trigger",
                            ))
                        })
                        .collect_view()
                }))
                .build();
            let list = Tabs(TabsProps {
                default_selected_key: selected.map(|k| format!("{}-{k}", self.id)),
                ..props
            })
            .add_any_attr(leptos::attr::aria_label(self.label))
            .add_any_attr(leptos::attr::custom::custom_attribute(
                "data-slot",
                "tabs-list",
            ))
            .add_any_attr(leptos::attr::custom::custom_attribute(
                "data-variant",
                self.variant.as_str(),
            ));
            let panels = panels
                .into_iter()
                .map(|(key, content)| {
                    TabPanel(
                        TabPanelProps::builder()
                            .key(key)
                            .class(tabs_style().content().classes())
                            .children(content)
                            .build(),
                    )
                    .add_any_attr(leptos::attr::custom::custom_attribute(
                        "data-slot",
                        "tabs-content",
                    ))
                })
                .collect_view();
            html::div()
                .id(self.id)
                .attr("data-slot", "tabs")
                .attr("data-orientation", "horizontal")
                .class(styles.base().classes())
                .child((list, panels))
        });
        leptos::tachys::reactive_graph::OwnedView::new_with_owner(tree, owner)
    }
}
