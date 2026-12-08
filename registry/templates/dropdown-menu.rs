use super::icons::DROPDOWN_MENU_CHECK;
use super::icons::{DROPDOWN_MENU_SUBMENU, icon};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub dropdown_menu_style {
        slots: {
            submenu: "[anchor-scope:--submenu-trigger]",
            submenu_trigger: "{{dropdown-menu.DropdownMenuSubTrigger.MenuItemPrimitive1}} w-full",
            submenu_arrow: "{{dropdown-menu.DropdownMenuSubTrigger.IconPlaceholder1}}",
            submenu_content: "{{dropdown-menu.DropdownMenuSubContent.DropdownMenu1}}",
            submenu_panel: "fixed z-50 -mt-[3px] [position-anchor:--submenu-trigger] [position-area:inline-end_span-block-end] [align-self:start] [position-try-fallbacks:flip-inline]",
            base: "{{dropdown-menu.DropdownMenu.PopoverPrimitive1}} [&>span:first-child]:sr-only [&>[role=menu]]:overflow-x-hidden [&>[role=menu]]:overflow-y-auto [&>[role=menu]]:outline-hidden",
            item: "{{dropdown-menu.DropdownMenuItem.MenuItemPrimitive1}}",
            group: "{{dropdown-menu.DropdownMenuGroup.MenuSectionPrimitive1}}",
            label: "{{dropdown-menu.DropdownMenuLabel.HeaderPrimitive1}}",
            separator: "{{dropdown-menu.DropdownMenuSeparator.SeparatorPrimitive1}}",
            shortcut: "{{dropdown-menu.DropdownMenuShortcut.span1}}",
            trigger: "{{button.base}} {{button.size.default}} {{button.variant.outline}}",
            check: "{{dropdown-menu.DropdownMenuItem.span1}}",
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
    menubar: Option<String>,
}
pub fn dropdown_menu_content() -> DropdownMenuContentBuilder {
    DropdownMenuContentBuilder {
        menubar: None,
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
        let class = self.props.class;
        let (slot, base) = match self.menubar {
            Some(base) => ("menubar-content", base),
            None => (
                "dropdown-menu-content",
                dropdown_menu_style().base().classes(),
            ),
        };
        self.props.class =
            Signal::derive(move || tailwind_variants::cn!(base.clone(), class.get()));
        self.props.children = Children::to_children(children);
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                super::menu_support::menu(self.props)
                    .add_any_attr(leptos::ev::on(
                        leptos::ev::capture(leptos::ev::keydown),
                        super::menu_support::submenu_keys,
                    ))
                    .add_any_attr(leptos::attr::custom::custom_attribute("data-slot", slot))
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub struct DropdownMenuItemBuilder {
    menubar: Option<(&'static str, String)>,
    mode: dropdown_menu_style::SelectionMode,
    checked: Option<Signal<bool>>,
    variant: DropdownMenuItemVariant,
    inset: bool,
    props: leptos_aria_menu::MenuItemProps,
}
pub fn dropdown_menu_item(value: impl Into<String>) -> DropdownMenuItemBuilder {
    DropdownMenuItemBuilder {
        menubar: None,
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
    pub(super) fn menubar_part(mut self, slot: &'static str, class: String) -> Self {
        self.menubar = Some((slot, class));
        self
    }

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
        let (slot, preset) = self
            .menubar
            .unwrap_or(("dropdown-menu-item", String::new()));
        self.props.class = Signal::derive(move || {
            styles
                .item()
                .class(tailwind_variants::cn!(preset.clone(), class.get()))
                .classes()
        });
        self.props.children = Children::to_children(move || {
            let child = children();
            (
                self.checked.map(|value| {
                    html::span()
                        .attr(
                            "data-slot",
                            if self.mode == dropdown_menu_style::SelectionMode::Single {
                                "dropdown-menu-radio-item-indicator"
                            } else {
                                "dropdown-menu-checkbox-item-indicator"
                            },
                        )
                        .attr("aria-hidden", "true")
                        .class(dropdown_menu_style().check().classes())
                        .child(move || {
                            value
                                .get()
                                .then(|| icon(DROPDOWN_MENU_CHECK, String::new()))
                        })
                }),
                child,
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
                .add_any_attr(leptos::attr::custom::custom_attribute("data-slot", slot))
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
        .role("group")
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
        .style("border:0")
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
    menubar: Option<(String, String)>,
}
pub fn dropdown_menu(label: impl Into<String>) -> DropdownMenuBuilder {
    DropdownMenuBuilder {
        menubar: None,
        props: leptos_aria_menu::MenuTriggerProps::builder()
            .label(label)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl DropdownMenuBuilder {
    pub(super) fn menubar_parts(mut self, trigger: String, content: String) -> Self {
        self.menubar = Some((trigger, content));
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
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        use leptos::{ev, wasm_bindgen::JsCast, web_sys};
        let class = self.props.class;
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                let open = RwSignal::new(false);
                let root = NodeRef::<html::Div>::new();
                let anchor = NodeRef::<html::Button>::new();
                let collection = super::menu_support::InitialFocus(StoredValue::new(None));
                provide_context(collection);
                provide_context(leptos_aria_menu::MenuTriggerContext { is_open: open });
                let disabled = self.props.is_disabled;
                let bar = self.menubar.is_some();
                let (trigger_class, content_class) = self.menubar.unwrap_or_else(|| (dropdown_menu_style().trigger().classes(),String::new()));
                Effect::new(move |was_open: Option<bool>| {
                    let shown = open.get();
                    if let Some(root) = root.get() {
                        if shown {
                            if bar {
                                // Base UI snaps the final popup position to a physical pixel.
                                let root = root.clone();
                                let update = move || {
                                    let step = 1.0 / window().device_pixel_ratio();
                                    let _ = web_sys::HtmlElement::style(&root).set_property("--menu-pixel", &format!("{step}px"));
                                };
                                update();
                                let resize = window_event_listener(ev::resize, move |_| update());
                                on_cleanup(move || resize.remove());
                            }
                            if let Some(menu) = root.query_selector("[role=menu]").ok().flatten().and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok()) { let _ = menu.focus(); }
                            let outside = window_event_listener(ev::pointerdown, move |event| {
                                let target = event.target().and_then(|el| el.dyn_into::<web_sys::Node>().ok());
                                if !root.contains(target.as_ref()) { open.set(false); }
                            });
                            on_cleanup(move || outside.remove());
                        } else if was_open == Some(true) && document().active_element().is_some_and(|el| el.tag_name() == "BODY" || root.contains(Some(&el))) {
                            if let Some(button) = anchor.get_untracked() { let _ = button.focus(); }
                        }
                    }
                    shown
                });
                let trigger = html::button().r#type("button").node_ref(anchor)
                    .role(bar.then_some("menuitem"))
                    .attr("data-slot", if bar { "menubar-trigger" } else { "button" })
                    .attr("data-variant", (!bar).then_some("outline"))
                    .attr("data-size", (!bar).then_some("default"))
                    .aria_haspopup("menu").aria_expanded(move || open.get().to_string())
                    .disabled(move || disabled.get()).style("anchor-name: --menu-trigger").class(trigger_class)
                    .on(ev::click, move |_| {
                        collection.selected_or_none();
                        open.update(|v| *v = !*v);
                    })
                    .on(ev::keydown, move |e| {
                        if matches!(e.key().as_str(), "ArrowDown" | "ArrowUp" | "Enter" | " ") {
                            e.prevent_default(); e.stop_propagation();
                            collection.0.with_value(|ctx| if let Some(ctx) = ctx {
                                if e.key() == "ArrowUp" { ctx.focus_last(); } else { ctx.focus_first(); }
                            });
                            open.set(true);
                        }
                    })
                    .child(self.props.label.clone());
                let mut menu = dropdown_menu_content().label(self.props.label);
                menu.menubar = bar.then_some(content_class);
                let panel = html::div().hidden(move || !open.get())
                    .class("fixed z-50 [position-anchor:--menu-trigger] [position-try-fallbacks:flip-block]")
                    .style(if bar {
                        concat!("inset-block-start:round(nearest,anchor(end) + 8px,var(--menu-pixel));",
                            "inset-inline-start:round(nearest,anchor(start) - 4px,var(--menu-pixel));",
                            "inset-inline-end:round(nearest,anchor(end) + 4px,var(--menu-pixel));justify-self:stretch")
                    } else { "position-area:block-end span-inline-end;margin-top:4px;justify-self:start;min-width:anchor-size(width)" })
                    .child(menu.child(children()));
                html::div().node_ref(root).class(move || format!("contents [anchor-scope:--menu-trigger] {}", class.get())).child((trigger,panel))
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
            move |open| {
                dropdown_menu_content()
                    .open(open)
                    .label(label)
                    .class(styles.submenu_content().classes())
                    .child(child)
            },
        )
    }
}
