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
    menubar: Option<(&'static str, String, String)>,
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
    pub(super) fn menubar_part(
        mut self,
        slot: &'static str,
        class: String,
        indicator: String,
    ) -> Self {
        self.menubar = Some((slot, class, indicator));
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
        let (slot, preset, indicator) =
            self.menubar
                .unwrap_or(("dropdown-menu-item", String::new(), String::new()));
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
                            if slot == "menubar-radio-item" {
                                "menubar-radio-item-indicator"
                            } else if slot == "menubar-checkbox-item" {
                                "menubar-checkbox-item-indicator"
                            } else if self.mode == dropdown_menu_style::SelectionMode::Single {
                                "dropdown-menu-radio-item-indicator"
                            } else {
                                "dropdown-menu-checkbox-item-indicator"
                            },
                        )
                        .attr("aria-hidden", "true")
                        .class(if slot.starts_with("menubar-") {
                            indicator.clone()
                        } else {
                            dropdown_menu_style().check().classes()
                        })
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
    dropdown_menu_group_with_class(None)
}

fn dropdown_menu_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = dropdown_menu_style().group().classes();
    html::div()
        .role("group")
        .attr("data-slot", "dropdown-menu-group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn dropdown_menu_label() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    dropdown_menu_label_with_class(None)
}

fn dropdown_menu_label_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = dropdown_menu_style().label().classes();
    html::div()
        .attr("data-slot", "dropdown-menu-label")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn dropdown_menu_separator() -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    dropdown_menu_separator_with_class(None)
}

fn dropdown_menu_separator_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    let base = dropdown_menu_style().separator().classes();
    html::hr()
        .style("border:0")
        .attr("data-slot", "dropdown-menu-separator")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn dropdown_menu_shortcut() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    dropdown_menu_shortcut_with_class(None)
}

fn dropdown_menu_shortcut_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = dropdown_menu_style().shortcut().classes();
    html::span()
        .attr("data-slot", "dropdown-menu-shortcut")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub struct DropdownMenuBuilder {
    props: leptos_aria_menu::MenuTriggerProps,
    menubar: Option<(String, String)>,
    open: Option<RwSignal<bool>>,
    on_open_change: Option<Callback<bool>>,
    trigger: Option<Children>,
    trigger_root: Option<Children>,
    placement: Option<super::preview_portal::PopupPlacement>,
    portal: Option<String>,
}
pub fn dropdown_menu(label: impl Into<String>) -> DropdownMenuBuilder {
    DropdownMenuBuilder {
        menubar: None,
        open: None,
        on_open_change: None,
        trigger: None,
        trigger_root: None,
        placement: None,
        portal: None,
        props: leptos_aria_menu::MenuTriggerProps::builder()
            .label(label)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl DropdownMenuBuilder {
    pub fn open(mut self, open: RwSignal<bool>) -> Self {
        self.open = Some(open);
        self
    }
    pub fn on_open_change(mut self, callback: impl Fn(bool) + Send + Sync + 'static) -> Self {
        self.on_open_change = Some(Callback::new(callback));
        self
    }
    /// Replaces the contents of the semantic trigger button.
    pub fn trigger(mut self, trigger: impl IntoView + 'static) -> Self {
        self.trigger = Some(Children::to_children(move || trigger));
        self
    }
    /// Supply one semantic trigger root (usually a button). Menu attributes and
    /// listeners compose onto that root; no additional button is rendered.
    /// Caller classes and listeners are retained. This takes precedence over `.trigger`.
    pub fn trigger_root<V: IntoView + 'static>(
        mut self,
        trigger: impl FnOnce() -> V + Send + 'static,
    ) -> Self {
        self.trigger_root = Some(Children::to_children(trigger));
        self
    }
    pub fn placement(mut self, placement: super::preview_portal::PopupPlacement) -> Self {
        self.placement = Some(placement);
        self
    }
    pub fn portal_target(mut self, selector: impl Into<String>) -> Self {
        self.portal = Some(selector.into());
        self
    }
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
                let open = self.open.unwrap_or_else(|| RwSignal::new(false));
                let root = NodeRef::<html::Div>::new();
                let anchor = NodeRef::<html::Custom<&'static str>>::new();
                let popup = NodeRef::<html::Div>::new();
                let return_focus = StoredValue::new_local(None::<web_sys::HtmlElement>);
                let placement = self.placement;
                let portal = self.portal;
                let portaled = portal.is_some();
                let bar = self.menubar.is_some();
                Effect::new(move |previous: Option<bool>| {
                    let shown = open.get();
                    if previous.is_some_and(|previous| previous != shown) {
                        if let Some(callback) = self.on_open_change { callback.run(shown); }
                    }
                    shown
                });
                Effect::new(move |_| {
                    if !open.get() { return; }
                    let (Some(root), Some(_anchor), Some(panel)) = (root.get(), anchor.get(), popup.get()) else { return };
                    if portal.is_some() {
                        let home = panel.parent_node();
                        let target = super::preview_portal::portal_target(&root, portal.as_deref());
                        let _ = target.append_child(&panel);
                        let nodes = StoredValue::new_local((home, panel.clone()));
                        on_cleanup(move || nodes.with_value(|(home, panel)| { if let Some(home) = home { let _ = home.append_child(panel); } }));
                    }
                    if placement.is_some() || portal.is_some() {
                        let placement = placement.unwrap_or(super::preview_portal::PopupPlacement {
                            align: super::preview_portal::PopupAlign::Start, ..Default::default()
                        });
                        let update = move || {
                            if let (Some(anchor), Some(panel)) = (anchor.get_untracked(), popup.get_untracked()) {
                                if bar {
                                    super::preview_portal::position_popup_device_pixels(&anchor, &panel, placement);
                                } else {
                                    super::preview_portal::position_popup(&anchor, &panel, placement);
                                }
                            }
                        };
                        update();
                        request_animation_frame(update);
                        let resize = window_event_listener(ev::resize, move |_| update());
                        let scroll = window_event_listener(ev::scroll, move |_| update());
                        let callback = leptos::wasm_bindgen::closure::Closure::<dyn FnMut()>::new(update);
                        let observer = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()).ok();
                        if let Some(observer) = &observer { observer.observe(&panel); observer.observe(&_anchor); }
                        let observer = StoredValue::new_local((observer, callback));
                        on_cleanup(move || { resize.remove(); scroll.remove(); observer.with_value(|(observer, _)| { if let Some(observer) = observer { observer.disconnect(); } }); });
                    }
                });
                let collection = super::menu_support::InitialFocus(StoredValue::new(None));
                provide_context(collection);
                provide_context(leptos_aria_menu::MenuTriggerContext { is_open: open });
                let disabled = self.props.is_disabled;
                let (trigger_class, content_class) = self.menubar.unwrap_or_else(|| (dropdown_menu_style().trigger().classes(),String::new()));
                Effect::new(move |was_open: Option<bool>| {
                    let shown = open.get();
                    if let Some(root) = root.get() {
                        if shown {
                            if was_open != Some(true) {
                                return_focus.set_value(document().active_element().and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok()));
                            }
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
                            if let Some(menu) = popup.get().and_then(|p| p.query_selector("[role=menu]").ok().flatten()).and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok()) { let _ = menu.focus(); }
                            let outside = window_event_listener(ev::pointerdown, move |event| {
                                let target = event.target().and_then(|el| el.dyn_into::<web_sys::Node>().ok());
                                if !root.contains(target.as_ref()) && !popup.get_untracked().is_some_and(|p| p.contains(target.as_ref())) { open.set(false); }
                            });
                            on_cleanup(move || outside.remove());
                        } else if was_open == Some(true) {
                            if let Some(anchor) = anchor.get_untracked() { let _ = anchor.remove_attribute("inert"); }
                            if document().active_element().is_some_and(|el| el.tag_name() == "BODY" || root.contains(Some(&el))) {
                                if let Some(button) = return_focus.get_value().or_else(|| anchor.get_untracked()) {
                                    request_animation_frame(move || {
                                        if !open.get_untracked() && document().active_element().is_some_and(|el| el.tag_name() == "BODY" || root.contains(Some(&el))) {
                                            let options = web_sys::FocusOptions::new();
                                            options.set_prevent_scroll(true);
                                            // Aria's trigger press establishes a visible focus cue
                                            // before the menu opens. External controllers keep
                                            // their own native focus modality on restoration.
                                            if !bar && anchor.get_untracked().is_some_and(|anchor| anchor.is_same_node(Some(&button))) {
                                                options.set_focus_visible(true);
                                            }
                                            let _ = button.focus_with_options(&options);
                                        }
                                    });
                                }
                            }
                        }
                    }
                    shown
                });
                use leptos::tachys::html::{attribute::custom::custom_attribute as attr, node_ref::node_ref};
                let trigger = if let Some(trigger) = self.trigger_root {
                    trigger()
                } else {
                    html::button().r#type("button")
                        .attr("data-variant", (!bar).then_some("outline"))
                        .attr("data-size", (!bar).then_some("default"))
                        .class(trigger_class)
                        .child(self.trigger.map(|trigger| trigger()).unwrap_or_else(|| self.props.label.clone().into_any()))
                        .into_any()
                };
                let trigger = trigger
                    .add_any_attr(node_ref(anchor))
                    .add_any_attr(attr("role", bar.then_some("menuitem")))
                    .add_any_attr(attr("data-slot", if bar { "menubar-trigger" } else { "button" }))
                    .add_any_attr(attr("aria-haspopup", "menu"))
                    .add_any_attr(attr("aria-expanded", move || open.get().to_string()))
                    .add_any_attr(attr("inert", move || (!bar && open.get()).then_some("")))
                    .add_any_attr(attr("disabled", move || disabled.get().then_some("")))
                    .add_any_attr(leptos::tachys::html::style::style(("anchor-name", "--menu-trigger")))
                    .add_any_attr(ev::on(ev::click, move |event| {
                        if event.default_prevented() || disabled.get_untracked() { return; }
                        collection.selected_or_none();
                        open.update(|v| *v = !*v);
                    }))
                    .add_any_attr(ev::on(ev::keydown, move |e| {
                        if e.default_prevented() || disabled.get_untracked() { return; }
                        if matches!(e.key().as_str(), "ArrowDown" | "ArrowUp" | "Enter" | " ") {
                            e.prevent_default(); e.stop_propagation();
                            collection.0.with_value(|ctx| if let Some(ctx) = ctx {
                                if e.key() == "ArrowUp" { ctx.focus_last(); } else { ctx.focus_first(); }
                            });
                            open.set(true);
                        }
                    }))
                    .add_any_attr(ev::on(ev::pointerenter, move |event| {
                        if !bar || event.pointer_type() == "touch" || disabled.get_untracked() { return; }
                        if let Some(bar) = root.get_untracked().and_then(|root| root.closest("[role=menubar]").ok().flatten()) {
                            if let Ok(Some(other)) = bar.query_selector("[data-slot=menubar-trigger][aria-expanded=true]") {
                                if anchor.get_untracked().is_some_and(|anchor| !anchor.is_same_node(Some(&other))) {
                                    if let Some(other) = other.dyn_ref::<web_sys::HtmlElement>() { other.click(); }
                                    open.set(true);
                                }
                            }
                        }
                    }));
                let mut menu = dropdown_menu_content().label(self.props.label);
                menu.menubar = bar.then_some(content_class);
                let panel = html::div().node_ref(popup).hidden(move || !open.get())
                    .on(ev::keydown, move |event| {
                        if !portaled || !bar || !matches!(event.key().as_str(), "ArrowLeft" | "ArrowRight") { return; }
                        let Some(bar) = root.get_untracked().and_then(|root| root.closest("[role=menubar]").ok().flatten()) else { return };
                        let Ok(nodes) = bar.query_selector_all("[data-slot=menubar-trigger]:not(:disabled)") else { return };
                        let buttons = (0..nodes.length()).filter_map(|i| nodes.item(i)?.dyn_into::<web_sys::HtmlElement>().ok()).collect::<Vec<_>>();
                        let Some(index) = buttons.iter().position(|button| anchor.get_untracked().is_some_and(|anchor| anchor.is_same_node(Some(button)))) else { return };
                        let forward = (event.key() == "ArrowRight") != bar.matches(":dir(rtl)").unwrap_or(false);
                        let next = if forward { (index + 1) % buttons.len() } else { (index + buttons.len() - 1) % buttons.len() };
                        event.prevent_default(); event.stop_propagation();
                        open.set(false);
                        let _ = buttons[next].focus(); buttons[next].click();
                    })
                    .class("fixed z-50 [position-anchor:--menu-trigger] [position-try-fallbacks:flip-block]")
                    .style(if bar {
                        concat!("inset-block-start:round(nearest,anchor(end) + 8px,var(--menu-pixel));",
                            "inset-inline-start:round(nearest,anchor(start) - 4px,var(--menu-pixel));",
                            "inset-inline-end:round(nearest,anchor(end) + 4px,var(--menu-pixel));justify-self:stretch")
                    } else { "position-area:block-end span-inline-end;margin-top:4px;justify-self:start;min-width:anchor-size(width)" })
                    .child(menu.child(children()));
                let underlay = move || (!bar && open.get()).then(|| {
                    html::div().attr("aria-hidden", "true").class("fixed inset-0 z-40")
                        .on(ev::pointerdown, move |event| { event.prevent_default(); open.set(false); })
                });
                html::div().node_ref(root).class(move || format!("contents [anchor-scope:--menu-trigger] {}", class.get())).child((trigger,underlay,panel))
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

#[leptos::component]
pub fn DropdownMenuContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional)] on_action: Option<Callback<String>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = dropdown_menu_content();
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
pub fn DropdownMenuItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] value: String,
    #[prop(optional)] variant: Option<DropdownMenuItemVariant>,
    #[prop(optional)] inset: Option<bool>,
    #[prop(optional)] on_action: Option<Callback<()>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = dropdown_menu_item(value);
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
pub fn DropdownMenuGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    dropdown_menu_group_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DropdownMenuLabel(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    dropdown_menu_label_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DropdownMenuSeparator(
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    dropdown_menu_separator_with_class(class)
}

#[leptos::component]
pub fn DropdownMenuShortcut(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    dropdown_menu_shortcut_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DropdownMenu(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] label: String,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(optional)] on_open_change: Option<Callback<bool>>,
    #[prop(optional)] trigger: Option<AnyView>,
    #[prop(optional)] placement: Option<super::preview_portal::PopupPlacement>,
    #[prop(optional, into)] portal_target: Option<String>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = dropdown_menu(label);
    if let Some(open) = open {
        builder = builder.open(open);
    }
    if let Some(on_open_change) = on_open_change {
        builder = builder.on_open_change(move |a| on_open_change.run(a));
    }
    if let Some(trigger) = trigger {
        builder = builder.trigger(trigger);
    }
    if let Some(placement) = placement {
        builder = builder.placement(placement);
    }
    if let Some(portal_target) = portal_target {
        builder = builder.portal_target(portal_target);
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
pub fn DropdownMenuCheckboxItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    checked: RwSignal<bool>,
    #[prop(optional)] variant: Option<DropdownMenuItemVariant>,
    #[prop(optional)] inset: Option<bool>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = dropdown_menu_checkbox_item(key, checked);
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
pub fn DropdownMenuRadioItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    selected: RwSignal<String>,
    #[prop(optional)] variant: Option<DropdownMenuItemVariant>,
    #[prop(optional)] inset: Option<bool>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = dropdown_menu_radio_item(key, selected);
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
pub fn DropdownMenuSub(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    #[prop(into)] label: String,
) -> impl IntoView {
    dropdown_menu_sub(key, label).child(children.map(|children| children()))
}
