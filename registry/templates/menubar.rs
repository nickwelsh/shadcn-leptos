use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub menubar_style {
        slots: {
            base: "{{menubar.Menubar.MenubarPrimitive1}}",
            trigger: "{{menubar.MenubarTrigger.DropdownMenuTrigger1}}",
            content: "{{menubar.MenubarContent.DropdownMenuContent1}} overflow-x-hidden overflow-y-auto dark:ring-foreground/10 [&>span:first-child]:sr-only [&>[role=menu]]:outline-hidden",
            item: "{{menubar.MenubarItem.DropdownMenuItem1}}",
            checkbox: "{{menubar.MenubarCheckboxItem.MenuPrimitive_CheckboxItem1}}",
            radio: "{{menubar.MenubarRadioItem.MenuPrimitive_RadioItem1}}",
            checkbox_indicator: "{{menubar.MenubarCheckboxItem.span1}}",
            radio_indicator: "{{menubar.MenubarRadioItem.span1}}",
            separator: "{{menubar.MenubarSeparator.DropdownMenuSeparator1}}",
            label: "{{menubar.MenubarLabel.DropdownMenuLabel1}}",
            shortcut: "{{menubar.MenubarShortcut.DropdownMenuShortcut1}}",
        },
    }
}

pub struct MenubarBuilder {
    props: leptos_aria_menu::MenubarProps,
}
pub fn menubar() -> MenubarBuilder {
    MenubarBuilder {
        props: leptos_aria_menu::MenubarProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl MenubarBuilder {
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
        let styles = menubar_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                leptos_aria_menu::Menubar(self.props)
                    .add_any_attr(leptos::attr::custom::custom_attribute(
                        "data-slot",
                        "menubar",
                    ))
                    .add_any_attr(leptos::ev::on(leptos::ev::keydown, move |event| {
                        use leptos::wasm_bindgen::JsCast;
                        let Some(bar) = event
                            .target()
                            .and_then(|el| el.dyn_into::<leptos::web_sys::Element>().ok())
                            .and_then(|el| el.closest("[role=menubar]").ok().flatten())
                        else {
                            return;
                        };
                        let Ok(nodes) =
                            bar.query_selector_all("[data-slot=menubar-trigger]:not(:disabled)")
                        else {
                            return;
                        };
                        let buttons = (0..nodes.length())
                            .filter_map(|i| {
                                nodes
                                    .item(i)?
                                    .dyn_into::<leptos::web_sys::HtmlButtonElement>()
                                    .ok()
                            })
                            .collect::<Vec<_>>();
                        let Some(active) = document().active_element() else {
                            return;
                        };
                        let Some(index) = buttons.iter().position(|b| {
                            b.parent_element()
                                .is_some_and(|p| p.contains(Some(&active)))
                        }) else {
                            return;
                        };
                        let last = buttons.len() - 1;
                        let key = event.key();
                        if key == "ArrowDown" && active.is_same_node(Some(&buttons[index])) {
                            event.prevent_default();
                            if buttons[index].get_attribute("aria-expanded").as_deref()
                                != Some("true")
                            {
                                buttons[index].click();
                            }
                            return;
                        }
                        let rtl = bar.matches(":dir(rtl)").unwrap_or(false);
                        let target = match key.as_str() {
                            "ArrowRight" if !rtl => (index + 1) % buttons.len(),
                            "ArrowLeft" if rtl => (index + 1) % buttons.len(),
                            "ArrowLeft" | "ArrowRight" => (index + last) % buttons.len(),
                            "Home" if active.is_same_node(Some(&buttons[index])) => 0,
                            "End" if active.is_same_node(Some(&buttons[index])) => last,
                            _ => return,
                        };
                        event.prevent_default();
                        let was_open = buttons[index].get_attribute("aria-expanded").as_deref()
                            == Some("true");
                        if was_open {
                            buttons[index].click();
                        }
                        let _ = buttons[target].focus();
                        if was_open {
                            buttons[target].click();
                        }
                    }))
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

use super::dropdown_menu::{self, DropdownMenuItemBuilder, DropdownMenuItemVariant};

pub fn menubar_item(key: impl Into<String>) -> DropdownMenuItemBuilder {
    dropdown_menu::dropdown_menu_item(key).menubar_part(
        "menubar-item",
        menubar_style().item().classes(),
        String::new(),
    )
}
pub fn menubar_checkbox_item(
    key: impl Into<String>,
    checked: RwSignal<bool>,
) -> DropdownMenuItemBuilder {
    dropdown_menu::dropdown_menu_checkbox_item(key, checked).menubar_part(
        "menubar-checkbox-item",
        menubar_style().checkbox().classes(),
        menubar_style().checkbox_indicator().classes(),
    )
}
pub fn menubar_radio_item(
    key: impl Into<String>,
    selected: RwSignal<String>,
) -> DropdownMenuItemBuilder {
    dropdown_menu::dropdown_menu_radio_item(key, selected).menubar_part(
        "menubar-radio-item",
        menubar_style().radio().classes(),
        menubar_style().radio_indicator().classes(),
    )
}
pub fn menubar_separator()
-> leptos::html::HtmlElement<leptos::html::Hr, impl leptos::attr::Attribute, ()> {
    menubar_separator_with_class(None)
}

fn menubar_separator_with_class(
    class: Option<Signal<String>>,
) -> leptos::html::HtmlElement<leptos::html::Hr, impl leptos::attr::Attribute, ()> {
    let base = menubar_style().separator().classes();
    leptos::html::hr()
        .attr("data-slot", "menubar-separator")
        .style("border:0")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn menubar_label()
-> leptos::html::HtmlElement<leptos::html::Div, impl leptos::attr::Attribute, ()> {
    menubar_label_with_class(None)
}

fn menubar_label_with_class(
    class: Option<Signal<String>>,
) -> leptos::html::HtmlElement<leptos::html::Div, impl leptos::attr::Attribute, ()> {
    let base = menubar_style().label().classes();
    leptos::html::div()
        .attr("data-slot", "menubar-label")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn menubar_shortcut()
-> leptos::html::HtmlElement<leptos::html::Span, impl leptos::attr::Attribute, ()> {
    menubar_shortcut_with_class(None)
}

fn menubar_shortcut_with_class(
    class: Option<Signal<String>>,
) -> leptos::html::HtmlElement<leptos::html::Span, impl leptos::attr::Attribute, ()> {
    let base = menubar_style().shortcut().classes();
    leptos::html::span()
        .attr("data-slot", "menubar-shortcut")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn menubar_menu(label: impl Into<String>) -> super::dropdown_menu::DropdownMenuBuilder {
    super::dropdown_menu::dropdown_menu(label).menubar_parts(
        menubar_style().trigger().classes(),
        menubar_style().content().classes(),
    )
}

pub use super::dropdown_menu::dropdown_menu_sub as menubar_sub;

pub fn menubar_group()
-> leptos::html::HtmlElement<leptos::html::Div, impl leptos::attr::Attribute, ()> {
    leptos::html::div()
        .attr("role", "group")
        .attr("data-slot", "menubar-group")
}
pub fn menubar_radio_group(
    label: impl Into<String>,
) -> leptos::html::HtmlElement<leptos::html::Div, impl leptos::attr::Attribute, ()> {
    menubar_group().attr("aria-label", label.into())
}

#[leptos::component]
pub fn Menubar(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = menubar();
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn MenubarItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    #[prop(optional)] variant: Option<DropdownMenuItemVariant>,
    #[prop(optional)] inset: Option<bool>,
    #[prop(optional)] on_action: Option<Callback<()>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = menubar_item(key);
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
pub fn MenubarCheckboxItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    checked: RwSignal<bool>,
    #[prop(optional)] variant: Option<DropdownMenuItemVariant>,
    #[prop(optional)] inset: Option<bool>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = menubar_checkbox_item(key, checked);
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
pub fn MenubarRadioItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] key: String,
    selected: RwSignal<String>,
    #[prop(optional)] variant: Option<DropdownMenuItemVariant>,
    #[prop(optional)] inset: Option<bool>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = menubar_radio_item(key, selected);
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
pub fn MenubarSeparator(#[prop(optional, into)] class: Option<Signal<String>>) -> impl IntoView {
    menubar_separator_with_class(class)
}

#[leptos::component]
pub fn MenubarLabel(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    menubar_label_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn MenubarShortcut(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    menubar_shortcut_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn MenubarMenu(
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
    let mut builder = menubar_menu(label);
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
pub fn MenubarGroup(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    menubar_group().child(children.map(|children| children()))
}

#[leptos::component]
pub fn MenubarRadioGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] label: String,
) -> impl IntoView {
    menubar_radio_group(label).child(children.map(|children| children()))
}
