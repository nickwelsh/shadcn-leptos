use super::icons::NAVIGATION_MENU_EXPAND;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub navigation_menu_style {
        slots: {
            base: "{{navigation-menu.NavigationMenu.NavigationMenuPrimitive_Root1}}",
            list: "{{navigation-menu.NavigationMenuList.NavigationMenuPrimitive_List1}}",
            item: "{{navigation-menu.NavigationMenuItem.NavigationMenuPrimitive_Item1}}",
            link: "{{navigation-menu.NavigationMenuLink.NavigationMenuPrimitive_Link1}}",
            content: "{{navigation-menu.NavigationMenuContent.NavigationMenuPrimitive_Content1}}",
            trigger: "{{navigation-menu.NavigationMenuTrigger.NavigationMenuPrimitive_Trigger1}}",
            arrow: "{{navigation-menu.NavigationMenuTrigger.IconPlaceholder1}}",
        },
    }
}

pub fn navigation_menu() -> html::HtmlElement<html::Nav, impl leptos::attr::Attribute, ()> {
    html::nav()
        .attr("data-slot", "navigation-menu")
        .class(navigation_menu_style().base().classes())
}

pub fn navigation_menu_list() -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    html::ul()
        .attr("data-slot", "navigation-menu-list")
        .class(navigation_menu_style().list().classes())
}

pub fn navigation_menu_item() -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    html::li()
        .attr("data-slot", "navigation-menu-item")
        .class(navigation_menu_style().item().classes())
}

pub fn navigation_menu_link() -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    html::a()
        .attr("data-slot", "navigation-menu-link")
        .class(navigation_menu_style().link().classes())
}

pub fn navigation_menu_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "navigation-menu-content")
        .class(navigation_menu_style().content().classes())
}

pub fn navigation_menu_disclosure(
    label: impl Into<String>,
    content: impl IntoView + 'static,
) -> impl IntoView {
    let node = NodeRef::<html::Details>::new();
    let trigger = NodeRef::<html::Summary>::new();
    html::details()
        .node_ref(node)
        .on(leptos::ev::keydown, move |e| {
            if e.key() == "Escape" {
                if let Some(el) = node.get_untracked() {
                    el.set_open(false);
                }
                if let Some(el) = trigger.get_untracked() {
                    let _ = el.focus();
                }
            }
        })
        .child((
            html::summary()
                .node_ref(trigger)
                .class(navigation_menu_style().trigger().classes())
                .child((
                    label.into(),
                    icon(
                        NAVIGATION_MENU_EXPAND,
                        navigation_menu_style().arrow().classes(),
                    ),
                )),
            navigation_menu_content().child(content),
        ))
}
