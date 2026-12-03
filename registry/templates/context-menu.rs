use super::icons::CONTEXT_MENU_CHECK;
use super::icons::{CONTEXT_MENU_SUBMENU, icon};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub context_menu_style {
        slots: {
            submenu: "relative",
            submenu_trigger: "{{context-menu.ContextMenuSubTrigger.MenuItemPrimitive1}}",
            submenu_arrow: "{{context-menu.ContextMenuSubTrigger.IconPlaceholder1}}",
            submenu_panel: "absolute start-full top-0 z-50",
            position: "fixed z-50",
            base: "{{context-menu.ContextMenu.PopoverPrimitive1}} z-50",
            item: "{{context-menu.ContextMenuItem.MenuItemPrimitive1}}",
            group: "{{context-menu.ContextMenuGroup.MenuSectionPrimitive1}}",
            label: "{{context-menu.ContextMenuLabel.HeaderPrimitive1}}",
            separator: "{{context-menu.ContextMenuSeparator.SeparatorPrimitive1}}",
            shortcut: "{{context-menu.ContextMenuShortcut.span1}}",
            check: "absolute end-2 inline-flex size-4 items-center justify-center [&_svg]:size-3.5",
        },
        variants: {
            selection_mode: {
                None => { item: "{{context-menu.contextMenuItemVariants.selectionMode.none}}" },
                Single => { item: "{{context-menu.contextMenuItemVariants.selectionMode.single}}" },
                Multiple => { item: "{{context-menu.contextMenuItemVariants.selectionMode.multiple}}" },
            },
            variant: {
                Default => { item: "" },
                Destructive => { item: "" },
            },
        },
        defaults: { selection_mode: None, variant: Default },
    }
}

pub use context_menu_style::Variant as ContextMenuItemVariant;

pub struct ContextMenuContentBuilder {
    props: leptos_aria_menu::MenuProps,
}
pub fn context_menu_content() -> ContextMenuContentBuilder {
    ContextMenuContentBuilder {
        props: leptos_aria_menu::MenuProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl ContextMenuContentBuilder {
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
        let styles = context_menu_style();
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
                        "context-menu-content",
                    ))
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub struct ContextMenuItemBuilder {
    mode: context_menu_style::SelectionMode,
    checked: Option<Signal<bool>>,
    variant: ContextMenuItemVariant,
    inset: bool,
    props: leptos_aria_menu::MenuItemProps,
}
pub fn context_menu_item(value: impl Into<String>) -> ContextMenuItemBuilder {
    ContextMenuItemBuilder {
        mode: context_menu_style::SelectionMode::None,
        checked: None,
        variant: ContextMenuItemVariant::Default,
        inset: false,
        props: leptos_aria_menu::MenuItemProps::builder()
            .value(value)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl ContextMenuItemBuilder {
    pub fn variant(mut self, v: ContextMenuItemVariant) -> Self {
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
        let styles = context_menu_style()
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
                        .class(context_menu_style().check().classes())
                        .child(icon(CONTEXT_MENU_CHECK, String::new()))
                }),
            )
        });
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                super::menu_support::item(
                    self.props,
                    matches!(self.mode, context_menu_style::SelectionMode::Single),
                    self.checked,
                )
                .add_any_attr(leptos::attr::custom::custom_attribute(
                    "data-slot",
                    "context-menu-item",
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

pub fn context_menu_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "context-menu-group")
        .class(context_menu_style().group().classes())
}

pub fn context_menu_label() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "context-menu-label")
        .class(context_menu_style().label().classes())
}

pub fn context_menu_separator() -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    html::hr()
        .attr("data-slot", "context-menu-separator")
        .class(context_menu_style().separator().classes())
}

pub fn context_menu_shortcut() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    html::span()
        .attr("data-slot", "context-menu-shortcut")
        .class(context_menu_style().shortcut().classes())
}

pub struct ContextMenuBuilder {
    label: String,
    trigger: Children,
}
pub fn context_menu(
    label: impl Into<String>,
    trigger: impl IntoView + 'static,
) -> ContextMenuBuilder {
    ContextMenuBuilder {
        label: label.into(),
        trigger: Children::to_children(move || trigger),
    }
}
impl ContextMenuBuilder {
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        use leptos_aria_overlay::use_overlay_dismiss;
        let open = RwSignal::new(false);
        let point = RwSignal::new((0, 0));
        let panel = NodeRef::<html::Div>::new();
        let trigger = NodeRef::<html::Div>::new();
        use_overlay_dismiss(panel, open.into(), Box::new(move || open.set(false)));
        Effect::new(move |previous: Option<bool>| {
            let showing = open.get();
            if showing {
                if let Some(menu) = panel
                    .get()
                    .and_then(|e| e.query_selector("[role=menu]").ok().flatten())
                {
                    use leptos::wasm_bindgen::JsCast;
                    if let Some(el) = menu.dyn_ref::<leptos::web_sys::HtmlElement>() {
                        let _ = el.focus();
                    }
                }
            } else if previous == Some(true) {
                if let Some(el) = trigger.get() {
                    let _ = el.focus();
                }
            }
            showing
        });
        let content = html::div()
            .node_ref(panel)
            .attr("hidden", move || !open.get())
            .class(context_menu_style().position().classes())
            .style(move || format!("left:{}px;top:{}px", point.get().0, point.get().1))
            .child(
                context_menu_content()
                    .open(open)
                    .label(self.label.clone())
                    .child(child),
            );
        let target = html::div()
            .node_ref(trigger)
            .attr("tabindex", "0")
            .attr("aria-label", self.label)
            .attr("aria-haspopup", "menu")
            .on(leptos::ev::contextmenu, move |e| {
                e.prevent_default();
                point.set((e.client_x(), e.client_y()));
                open.set(true);
            })
            .on(leptos::ev::keydown, move |e| {
                if e.key() == "ContextMenu" || (e.shift_key() && e.key() == "F10") {
                    e.prevent_default();
                    if let Some(el) = trigger.get_untracked() {
                        let r = el.get_bounding_client_rect();
                        point.set((r.left() as i32, r.bottom() as i32));
                    }
                    open.set(true);
                }
            })
            .child((self.trigger)());
        (target, content)
    }
}

pub fn context_menu_checkbox_item(
    key: impl Into<String>,
    checked: RwSignal<bool>,
) -> ContextMenuItemBuilder {
    let mut item = context_menu_item(key).on_action(move || checked.update(|v| *v = !*v));
    item.mode = context_menu_style::SelectionMode::Multiple;
    item.checked = Some(checked.into());
    item
}
pub fn context_menu_radio_item(
    key: impl Into<String>,
    selected: RwSignal<String>,
) -> ContextMenuItemBuilder {
    let key = key.into();
    let value = key.clone();
    let check = key.clone();
    let mut item = context_menu_item(key).on_action(move || selected.set(value.clone()));
    item.mode = context_menu_style::SelectionMode::Single;
    item.checked = Some(Signal::derive(move || selected.with(|s| s == &check)));
    item
}

pub struct ContextMenuSubBuilder {
    key: String,
    label: String,
}
pub fn context_menu_sub(key: impl Into<String>, label: impl Into<String>) -> ContextMenuSubBuilder {
    ContextMenuSubBuilder {
        key: key.into(),
        label: label.into(),
    }
}
impl ContextMenuSubBuilder {
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let styles = context_menu_style();
        let label = self.label;
        super::menu_support::submenu(
            self.key,
            label.clone(),
            icon(CONTEXT_MENU_SUBMENU, styles.submenu_arrow().classes()),
            styles.submenu().classes(),
            styles.submenu_trigger().classes(),
            styles.submenu_panel().classes(),
            move |open| context_menu_content().open(open).label(label).child(child),
        )
    }
}
