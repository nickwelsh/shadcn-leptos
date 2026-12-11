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

use super::dropdown_menu::{self, DropdownMenuItemBuilder};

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
    leptos::html::hr()
        .attr("data-slot", "menubar-separator")
        .style("border:0")
        .class(menubar_style().separator().classes())
}
pub fn menubar_label()
-> leptos::html::HtmlElement<leptos::html::Div, impl leptos::attr::Attribute, ()> {
    leptos::html::div()
        .attr("data-slot", "menubar-label")
        .class(menubar_style().label().classes())
}
pub fn menubar_shortcut()
-> leptos::html::HtmlElement<leptos::html::Span, impl leptos::attr::Attribute, ()> {
    leptos::html::span()
        .attr("data-slot", "menubar-shortcut")
        .class(menubar_style().shortcut().classes())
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
