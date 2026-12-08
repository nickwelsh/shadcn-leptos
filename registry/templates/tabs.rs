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
            orientation: {
                Horizontal => { base: "" },
                Vertical => { base: "" },
            },
        },
        defaults: { variant: Default, orientation: Horizontal },
    }
}

pub use tabs_style::{Orientation as TabsOrientation, Variant as TabsVariant};
pub struct TabBuilder {
    key: String,
    label: String,
    disabled: Signal<bool>,
}
pub struct TabItem {
    tab: TabBuilder,
    content: Box<dyn Fn() -> AnyView + Send>,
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
    pub fn child(self, child: impl IntoView + Clone + 'static) -> TabItem {
        self.children(move || child.clone())
    }
    pub fn children<V: IntoView + 'static>(self, child: impl Fn() -> V + Send + 'static) -> TabItem {
        TabItem {
            tab: self,
            content: Box::new(move || child().into_any()),
        }
    }
}
pub struct TabsBuilder {
    id: String,
    label: String,
    initial: Option<String>,
    variant: TabsVariant,
    orientation: TabsOrientation,
}
pub fn tabs(id: impl Into<String>, label: impl Into<String>) -> TabsBuilder {
    TabsBuilder {
        id: id.into(),
        label: label.into(),
        initial: None,
        variant: TabsVariant::Default,
        orientation: TabsOrientation::Horizontal,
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
    pub fn orientation(mut self, orientation: TabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }
    pub fn items(self, items: impl IntoIterator<Item = TabItem>) -> impl IntoView {
        use leptos::attr::custom::custom_attribute as attr;
        use leptos_aria_tabs::{
            Tab, TabPanel, TabPanelProps, TabProps, Tabs, TabsContext, TabsProps,
        };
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
                            let context = expect_context::<TabsContext>();
                            let selected_key = key.clone();
                            Tab(TabProps::builder()
                                .key(key)
                                .is_disabled(disabled)
                                .class(tabs_style().trigger().classes())
                                .children(Children::to_children(move || label))
                                .build())
                            .add_any_attr(attr("data-slot", "tabs-trigger"))
                            .add_any_attr(attr("data-selected", move || context.is_selected(&selected_key).then_some("true")))
                            .add_any_attr(attr("data-disabled", move || disabled.get().then_some("true")))
                        })
                        .collect_view()
                }))
                .build();
            let list = Tabs(TabsProps {
                default_selected_key: selected.map(|k| format!("{}-{k}", self.id)),
                ..props
            })
            .add_any_attr(leptos::attr::aria_label(self.label))
            .add_any_attr(leptos::attr::aria_orientation(self.orientation.as_str()))
            .add_any_attr(attr("data-orientation", self.orientation.as_str()))
            .add_any_attr(leptos::ev::on(leptos::ev::capture(leptos::ev::keydown), move |e| {
                // The primitive accepts both vertical and horizontal arrows. In a
                // horizontal list Up/Down should leave selection alone and scroll.
                if self.orientation == TabsOrientation::Horizontal && matches!(e.key().as_str(), "ArrowUp" | "ArrowDown") {
                    e.stop_propagation();
                }
            }))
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
                    let context = expect_context::<TabsContext>();
                    let selected = Memo::new({
                        let key = key.clone();
                        move |_| context.is_selected(&key)
                    });
                    move || selected.get().then(|| {
                        let panel = NodeRef::<html::Div>::new();
                        let child = content();
                        TabPanel(
                            TabPanelProps::builder()
                                .key(key.clone())
                                .class(tabs_style().content().classes())
                                .children(Children::to_children(move || child))
                                .build(),
                        )
                        .add_any_attr(leptos::tachys::html::node_ref::node_ref(panel))
                        .add_any_attr(leptos::attr::tabindex(move || {
                            let has_tabbable = panel.get().is_some_and(|el| el.query_selector(
                                ":is(a[href],button,input,select,textarea,[tabindex]):not(:disabled,[tabindex='-1'],[hidden],input[type=hidden])"
                            ).ok().flatten().is_some());
                            (!has_tabbable).then_some("0")
                        }))
                        .add_any_attr(attr("data-slot", "tabs-content"))
                    })
                })
                .collect_view();
            html::div()
                .id(self.id)
                .attr("data-slot", "tabs")
                .attr("data-orientation", self.orientation.as_str())
                .class(styles.base().classes())
                .child((list, panels))
        });
        leptos::tachys::reactive_graph::OwnedView::new_with_owner(tree, owner)
    }
}
