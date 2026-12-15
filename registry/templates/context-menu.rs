use super::icons::CONTEXT_MENU_CHECK;
use super::icons::{CONTEXT_MENU_SUBMENU, icon};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub context_menu_style {
        slots: {
            submenu: "[anchor-scope:--submenu-trigger]",
            submenu_trigger: "{{context-menu.ContextMenuSubTrigger.MenuItemPrimitive1}} w-full",
            submenu_arrow: "{{context-menu.ContextMenuSubTrigger.IconPlaceholder1}}",
            submenu_content: "{{context-menu.ContextMenuSubContent.ContextMenu1}}",
            submenu_panel: "fixed z-50 -mt-[3px] [position-anchor:--submenu-trigger] [position-area:inline-end_span-block-end] [align-self:start] [position-try-fallbacks:flip-inline]",
            position: "pointer-events-auto absolute z-50",
            base: "{{context-menu.ContextMenu.PopoverPrimitive1}} [&>span:first-child]:sr-only [&>[role=menu]]:overflow-x-hidden [&>[role=menu]]:overflow-y-auto [&>[role=menu]]:outline-hidden",
            item: "{{context-menu.ContextMenuItem.MenuItemPrimitive1}}",
            group: "{{context-menu.ContextMenuGroup.MenuSectionPrimitive1}}",
            label: "{{context-menu.ContextMenuLabel.HeaderPrimitive1}}",
            separator: "{{context-menu.ContextMenuSeparator.SeparatorPrimitive1}}",
            shortcut: "{{context-menu.ContextMenuShortcut.span1}}",
            check: "{{context-menu.ContextMenuItem.span1}}",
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
                self.checked.map(|value| {
                    html::span()
                        .attr(
                            "data-slot",
                            if self.mode == context_menu_style::SelectionMode::Single {
                                "context-menu-radio-item-indicator"
                            } else {
                                "context-menu-checkbox-item-indicator"
                            },
                        )
                        .attr("aria-hidden", "true")
                        .class(context_menu_style().check().classes())
                        .child(move || value.get().then(|| icon(CONTEXT_MENU_CHECK, String::new())))
                }),
                child,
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
    context_menu_group_with_class(None)
}

fn context_menu_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = context_menu_style().group().classes();
    html::div()
        .role("group")
        .attr("data-slot", "context-menu-group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn context_menu_label() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    context_menu_label_with_class(None)
}

fn context_menu_label_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = context_menu_style().label().classes();
    html::div()
        .attr("data-slot", "context-menu-label")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn context_menu_separator() -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    context_menu_separator_with_class(None)
}

fn context_menu_separator_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    let base = context_menu_style().separator().classes();
    html::hr()
        .style("border:0")
        .attr("data-slot", "context-menu-separator")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn context_menu_shortcut() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    context_menu_shortcut_with_class(None)
}

fn context_menu_shortcut_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = context_menu_style().shortcut().classes();
    html::span()
        .attr("data-slot", "context-menu-shortcut")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub struct ContextMenuBuilder {
    label: String,
    trigger: Children,
    portal: Option<String>,
    placement: Option<super::preview_portal::PopupPlacement>,
}
pub fn context_menu(
    label: impl Into<String>,
    trigger: impl IntoView + 'static,
) -> ContextMenuBuilder {
    ContextMenuBuilder {
        label: label.into(),
        trigger: Children::to_children(move || trigger),
        portal: None,
        placement: None,
    }
}
impl ContextMenuBuilder {
    pub fn portal_target(mut self, selector: impl Into<String>) -> Self {
        self.portal = Some(selector.into());
        self
    }
    pub fn placement(mut self, placement: super::preview_portal::PopupPlacement) -> Self {
        self.placement = Some(placement);
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        use leptos_aria_overlay::use_overlay_dismiss;
        let open = RwSignal::new(false);
        let point = RwSignal::new((0, 0));
        let panel = NodeRef::<html::Div>::new();
        let panel_ref = panel;
        let trigger = NodeRef::<html::Div>::new();
        let layer = NodeRef::<html::Div>::new();
        let cursor = NodeRef::<html::Div>::new();
        let configured = self.placement;
        let positioned = RwSignal::new(configured.is_none());
        let portal = self.portal;
        let position = RwSignal::new((0., 0.));
        let placement = RwSignal::new("bottom");
        let entering = RwSignal::new(false);
        let collection = super::menu_support::InitialFocus(StoredValue::new(None));
        let return_to = StoredValue::new_local(None::<leptos::web_sys::HtmlElement>);
        use_overlay_dismiss(panel, open.into(), Box::new(move || open.set(false)));
        Effect::new(move |_| {
            if !open.get() {
                positioned.set(configured.is_none());
                return;
            }
            let (Some(layer), Some(target), Some(panel)) =
                (layer.get(), trigger.get(), panel.get())
            else {
                return;
            };
            let Some(home) = layer.parent_node() else {
                return;
            };
            let mount = super::preview_portal::portal_target(&target, portal.as_deref());
            let _ = mount.append_child(&layer);
            let (x, y) = point.get();
            let origin = layer.get_bounding_client_rect();
            let popup = panel.get_bounding_client_rect();
            let viewport = document().document_element().expect("document element");
            let x = (x as f64)
                .min(viewport.client_width() as f64 - popup.width() - 12.)
                .max(12.);
            let below = y as f64 + 4.;
            let above = below + popup.height() > viewport.client_height() as f64 - 12.;
            placement.set(if above { "top" } else { "bottom" });
            entering.set(true);
            let y = if above {
                (y as f64 - popup.height() - 4.).max(12.)
            } else {
                below
            };
            position.set((x - origin.x(), y - origin.y()));
            if let Some(configured) = configured {
                let update = move || {
                    if !open.get_untracked() {
                        return;
                    }
                    if let (Some(cursor), Some(panel)) =
                        (cursor.get_untracked(), panel_ref.get_untracked())
                    {
                        super::preview_portal::position_popup(&cursor, &panel, configured);
                        if !positioned.get_untracked() {
                            positioned.set(true);
                        }
                    }
                };
                request_animation_frame(update);
                let resize = window_event_listener(leptos::ev::resize, move |_| update());
                let scroll = window_event_listener(leptos::ev::scroll, move |_| update());
                on_cleanup(move || {
                    resize.remove();
                    scroll.remove();
                });
            }
            let nodes = StoredValue::new_local((home, layer));
            on_cleanup(move || {
                nodes.with_value(|(home, layer)| {
                    let _ = home.append_child(layer);
                })
            });
        });
        Effect::new(move |previous: Option<bool>| {
            let showing = open.get();
            if showing {
                if !positioned.get() {
                    return showing;
                }
                collection.selected_or_none();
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
                if let Some(el) = return_to.get_value() {
                    let _ = el.focus();
                }
            }
            showing
        });
        let content = html::div()
            .node_ref(panel)
            .attr("hidden", move || !open.get())
            .class(context_menu_style().position().classes())
            // Unlike inherited visibility, opacity does not start a visibility
            // transition on the inner content that prevents initial focus.
            .style(("opacity", move || {
                if positioned.get() {
                    "1"
                } else {
                    "0"
                }
            }))
            .style(move || {
                format!(
                    "left:{}px;top:{}px;--trigger-anchor-point:0px {}",
                    position.get().0,
                    position.get().1,
                    if placement.get() == "top" {
                        "100%"
                    } else {
                        "0px"
                    }
                )
            })
            .child({
                let owner = Owner::new();
                let content = owner.with(|| {
                    provide_context(collection);
                    provide_context(leptos_aria_menu::MenuTriggerContext { is_open: open });
                    context_menu_content()
                        .open(open)
                        .label(self.label.clone())
                        .child(child)
                        .add_any_attr(leptos::attr::custom::custom_attribute(
                            "data-placement",
                            move || placement.get(),
                        ))
                        .add_any_attr(leptos::attr::custom::custom_attribute(
                            "data-entering",
                            move || (open.get() && entering.get()).then_some(""),
                        ))
                        .add_any_attr(leptos::ev::on(leptos::ev::animationend, move |e| {
                            if e.target() == e.current_target() {
                                entering.set(false);
                            }
                        }))
                });
                leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
            });
        let target = html::div()
            .node_ref(trigger)
            .class(move || {
                if trigger.get().is_some_and(|el| {
                    el.query_selector("button,a[href],input,select,textarea,[tabindex]")
                        .ok()
                        .flatten()
                        .is_some()
                }) {
                    "contents"
                } else {
                    "inline-block"
                }
            })
            .attr("tabindex", move || {
                if trigger.get().is_some_and(|el| {
                    el.query_selector("button,a[href],input,select,textarea,[tabindex]")
                        .ok()
                        .flatten()
                        .is_some()
                }) {
                    "-1"
                } else {
                    "0"
                }
            })
            .attr("aria-label", self.label)
            .on(leptos::ev::contextmenu, move |e| {
                use leptos::wasm_bindgen::JsCast;
                e.prevent_default();
                e.stop_propagation();
                return_to.set_value(
                    e.target()
                        .and_then(|el| el.dyn_into::<leptos::web_sys::Element>().ok())
                        .and_then(|el| el.closest("button,a[href],[tabindex]").ok().flatten())
                        .and_then(|el| el.dyn_into().ok()),
                );
                point.set((e.client_x(), e.client_y()));
                open.set(true);
            })
            .on(leptos::ev::keydown, move |e| {
                if e.key() == "ContextMenu" || (e.shift_key() && e.key() == "F10") {
                    e.prevent_default();
                    use leptos::wasm_bindgen::JsCast;
                    if let Some(el) = e
                        .target()
                        .and_then(|el| el.dyn_into::<leptos::web_sys::HtmlElement>().ok())
                    {
                        let r = el.get_bounding_client_rect();
                        return_to.set_value(Some(el));
                        point.set((
                            (r.left() + r.width() / 2.) as i32,
                            (r.top() + r.height() / 2.) as i32,
                        ));
                    }
                    open.set(true);
                }
            })
            .child((self.trigger)());
        // RAC's modal popover intercepts outside presses (and pointer hover)
        // rather than activating controls behind the open context menu.
        let underlay = html::div()
            .aria_hidden("true")
            .hidden(move || !open.get())
            .class("pointer-events-auto fixed inset-0");
        (
            target,
            html::div().class("contents").child(
                html::div()
                    .node_ref(layer)
                    .class("pointer-events-none absolute inset-0 z-50")
                    .hidden(move || !open.get())
                    .child((
                        underlay,
                        html::div()
                            .node_ref(cursor)
                            .aria_hidden("true")
                            .style(move || {
                                format!(
                                    "position:fixed;left:{}px;top:{}px;width:0;height:0",
                                    point.get().0,
                                    point.get().1
                                )
                            }),
                        content,
                    )),
            ),
        )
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
            move |open| {
                context_menu_content()
                    .open(open)
                    .label(label)
                    .class(styles.submenu_content().classes())
                    .child(child)
            },
        )
    }
}

#[leptos::component]
pub fn ContextMenuContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional)] on_action: Option<Callback<String>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = context_menu_content();
    if let Some(open) = open {
        builder = builder.open(open);
    }
    if let Some(label) = label {
        builder = builder.label(label);
    }
    if let Some(on_action) = on_action {
        builder = builder.on_action(move |a| on_action.run(a));
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn ContextMenuItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] value: String,
    #[prop(optional)] variant: Option<ContextMenuItemVariant>,
    #[prop(optional)] inset: Option<bool>,
    #[prop(optional)] on_action: Option<Callback<()>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = context_menu_item(value);
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(inset) = inset {
        builder = builder.inset(inset);
    }
    if let Some(on_action) = on_action {
        builder = builder.on_action(move || on_action.run(()));
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn ContextMenuGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    context_menu_group_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ContextMenuLabel(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    context_menu_label_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ContextMenuSeparator(
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    context_menu_separator_with_class(class)
}

#[leptos::component]
pub fn ContextMenuShortcut(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    context_menu_shortcut_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ContextMenu(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] label: String,
    trigger: AnyView,
    #[prop(optional, into)] portal_target: Option<String>,
    #[prop(optional)] placement: Option<super::preview_portal::PopupPlacement>,
) -> impl IntoView {
    let mut builder = context_menu(label, trigger);
    if let Some(portal_target) = portal_target {
        builder = builder.portal_target(portal_target);
    }
    if let Some(placement) = placement {
        builder = builder.placement(placement);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn ContextMenuCheckboxItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    checked: RwSignal<bool>,
    #[prop(optional)] variant: Option<ContextMenuItemVariant>,
    #[prop(optional)] inset: Option<bool>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = context_menu_checkbox_item(key, checked);
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(inset) = inset {
        builder = builder.inset(inset);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn ContextMenuRadioItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    selected: RwSignal<String>,
    #[prop(optional)] variant: Option<ContextMenuItemVariant>,
    #[prop(optional)] inset: Option<bool>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = context_menu_radio_item(key, selected);
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(inset) = inset {
        builder = builder.inset(inset);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn ContextMenuSub(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    #[prop(into)] label: String,
) -> impl IntoView {
    context_menu_sub(key, label).child(children.map(|children| children()))
}
