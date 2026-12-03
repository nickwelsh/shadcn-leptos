use super::icons::DROPDOWN_MENU_CHECK;
use super::icons::{DROPDOWN_MENU_SUBMENU, icon};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub dropdown_menu_style {
        slots: {
            submenu: "relative",
            submenu_trigger: "{{dropdown-menu.DropdownMenuSubTrigger.MenuItemPrimitive1}}",
            submenu_arrow: "{{dropdown-menu.DropdownMenuSubTrigger.IconPlaceholder1}}",
            submenu_panel: "absolute start-full top-0 z-50",
            base: "{{dropdown-menu.DropdownMenu.PopoverPrimitive1}} z-50",
            item: "{{dropdown-menu.DropdownMenuItem.MenuItemPrimitive1}}",
            group: "{{dropdown-menu.DropdownMenuGroup.MenuSectionPrimitive1}}",
            label: "{{dropdown-menu.DropdownMenuLabel.HeaderPrimitive1}}",
            separator: "{{dropdown-menu.DropdownMenuSeparator.SeparatorPrimitive1}}",
            shortcut: "{{dropdown-menu.DropdownMenuShortcut.span1}}",
            trigger: "{{dropdown-menu.DropdownMenuTrigger.MenuTriggerPrimitive1}} relative inline-block [&>.leptos-aria-menu-trigger__menu]:absolute [&>.leptos-aria-menu-trigger__menu]:z-50 {{button.base|[&>button]:}} {{button.size.default|[&>button]:}} {{button.variant.outline|[&>button]:}}",
            check: "absolute end-2 inline-flex size-4 items-center justify-center [&_svg]:size-3.5",
        },
        variants: {
            selection_mode: {
                None => { item: "{{dropdown-menu.dropdownMenuItemVariants.selectionMode.none}}" },
                Single => { item: "{{dropdown-menu.dropdownMenuItemVariants.selectionMode.single}}" },
                Multiple => { item: "{{dropdown-menu.dropdownMenuItemVariants.selectionMode.multiple}}" },
            },
            variant: {
                Default => { item: "" },
                Destructive => { item: "" },
            },
        },
        defaults: { selection_mode: None, variant: Default },
    }
}

pub use dropdown_menu_style::Variant as DropdownMenuItemVariant;

pub struct DropdownMenuContentBuilder {
    props: leptos_aria_menu::MenuProps,
}
pub fn dropdown_menu_content() -> DropdownMenuContentBuilder {
    DropdownMenuContentBuilder {
        props: leptos_aria_menu::MenuProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl DropdownMenuContentBuilder {
    pub fn open(mut self, value: RwSignal<bool>) -> Self {
        self.props.is_open = Some(value);
        self
    }
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.props.label = Some(value.into());
        self
    }
    pub fn on_action(mut self, value: impl Fn(String) + Send + Sync + 'static) -> Self {
        self.props.on_action = Some(Box::new(value));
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
        let styles = dropdown_menu_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                super::menu_support::menu(self.props)
                    .add_any_attr(leptos::ev::on(
                        leptos::ev::capture(leptos::ev::keydown),
                        super::menu_support::submenu_keys,
                    ))
                    .add_any_attr(leptos::attr::custom::custom_attribute(
                        "data-slot",
                        "dropdown-menu-content",
                    ))
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub struct DropdownMenuItemBuilder {
    mode: dropdown_menu_style::SelectionMode,
    checked: Option<Signal<bool>>,
    variant: DropdownMenuItemVariant,
    inset: bool,
    props: leptos_aria_menu::MenuItemProps,
}
pub fn dropdown_menu_item(value: impl Into<String>) -> DropdownMenuItemBuilder {
    DropdownMenuItemBuilder {
        mode: dropdown_menu_style::SelectionMode::None,
        checked: None,
        variant: DropdownMenuItemVariant::Default,
        inset: false,
        props: leptos_aria_menu::MenuItemProps::builder()
            .value(value)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl DropdownMenuItemBuilder {
    pub fn variant(mut self, v: DropdownMenuItemVariant) -> Self {
        self.variant = v;
        self
    }
    pub fn inset(mut self, v: bool) -> Self {
        self.inset = v;
        self
    }
    pub fn on_action(mut self, value: impl Fn() + Send + Sync + 'static) -> Self {
        let previous = self.props.on_action;
        self.props.on_action = Some(Callback::new(move |()| {
            if let Some(action) = previous {
                action.run(());
            }
            value();
        }));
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
        let styles = dropdown_menu_style()
            .selection_mode(self.mode)
            .variant(self.variant);
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.item().class(class.get()).classes());
        self.props.children = Children::to_children(move || {
            let child = children();
            (
                child,
                self.checked.map(|value| {
                    html::span()
                        .hidden(move || !value.get())
                        .attr("aria-hidden", "true")
                        .class(dropdown_menu_style().check().classes())
                        .child(icon(DROPDOWN_MENU_CHECK, String::new()))
                }),
            )
        });
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                super::menu_support::item(
                    self.props,
                    matches!(self.mode, dropdown_menu_style::SelectionMode::Single),
                    self.checked,
                )
                .add_any_attr(leptos::attr::custom::custom_attribute(
                    "data-slot",
                    "dropdown-menu-item",
                ))
                .add_any_attr(leptos::attr::custom::custom_attribute(
                    "data-inset",
                    self.inset.then_some(""),
                ))
                .add_any_attr(leptos::attr::custom::custom_attribute(
                    "data-variant",
                    self.variant.as_str(),
                ))
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub fn dropdown_menu_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "dropdown-menu-group")
        .class(dropdown_menu_style().group().classes())
}

pub fn dropdown_menu_label() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "dropdown-menu-label")
        .class(dropdown_menu_style().label().classes())
}

pub fn dropdown_menu_separator() -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    html::hr()
        .attr("data-slot", "dropdown-menu-separator")
        .class(dropdown_menu_style().separator().classes())
}

pub fn dropdown_menu_shortcut() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    html::span()
        .attr("data-slot", "dropdown-menu-shortcut")
        .class(dropdown_menu_style().shortcut().classes())
}

pub struct DropdownMenuBuilder {
    props: leptos_aria_menu::MenuTriggerProps,
}
pub fn dropdown_menu(label: impl Into<String>) -> DropdownMenuBuilder {
    DropdownMenuBuilder {
        props: leptos_aria_menu::MenuTriggerProps::builder()
            .label(label)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl DropdownMenuBuilder {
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
        let styles = dropdown_menu_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.trigger().class(class.get()).classes());
        self.props.children = Children::to_children(move || {
            let child = children();
            dropdown_menu_content().child(child)
        });
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                leptos_aria_menu::MenuTrigger(self.props).add_any_attr(
                    leptos::attr::custom::custom_attribute("data-slot", "dropdown-menu-trigger"),
                )
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub fn dropdown_menu_checkbox_item(
    key: impl Into<String>,
    checked: RwSignal<bool>,
) -> DropdownMenuItemBuilder {
    let mut item = dropdown_menu_item(key).on_action(move || checked.update(|v| *v = !*v));
    item.mode = dropdown_menu_style::SelectionMode::Multiple;
    item.checked = Some(checked.into());
    item
}
pub fn dropdown_menu_radio_item(
    key: impl Into<String>,
    selected: RwSignal<String>,
) -> DropdownMenuItemBuilder {
    let key = key.into();
    let value = key.clone();
    let check = key.clone();
    let mut item = dropdown_menu_item(key).on_action(move || selected.set(value.clone()));
    item.mode = dropdown_menu_style::SelectionMode::Single;
    item.checked = Some(Signal::derive(move || selected.with(|s| s == &check)));
    item
}

pub struct DropdownMenuSubBuilder {
    key: String,
    label: String,
}
pub fn dropdown_menu_sub(
    key: impl Into<String>,
    label: impl Into<String>,
) -> DropdownMenuSubBuilder {
    DropdownMenuSubBuilder {
        key: key.into(),
        label: label.into(),
    }
}
impl DropdownMenuSubBuilder {
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let styles = dropdown_menu_style();
        let label = self.label;
        super::menu_support::submenu(
            self.key,
            label.clone(),
            icon(DROPDOWN_MENU_SUBMENU, styles.submenu_arrow().classes()),
            styles.submenu().classes(),
            styles.submenu_trigger().classes(),
            styles.submenu_panel().classes(),
            move |open| dropdown_menu_content().open(open).label(label).child(child),
        )
    }
}
