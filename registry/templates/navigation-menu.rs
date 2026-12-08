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
            positioner: "{{navigation-menu.NavigationMenuPositioner.NavigationMenuPrimitive_Positioner1}} absolute top-full start-0 pt-2 group-data-[align=center]/navigation-menu:start-1/2 group-data-[align=center]/navigation-menu:-translate-x-1/2 group-data-[align=end]/navigation-menu:start-auto group-data-[align=end]/navigation-menu:end-0",
            popup: "{{navigation-menu.NavigationMenuPositioner.NavigationMenuPrimitive_Popup1}} w-max",
            indicator: "{{navigation-menu.NavigationMenuIndicator.NavigationMenuPrimitive_Icon1}}",
            indicator_arrow: "{{navigation-menu.NavigationMenuIndicator.div1}}",
        },
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavigationMenuAlign {
    #[default]
    Start,
    Center,
    End,
}

pub fn navigation_menu() -> html::HtmlElement<html::Nav, impl leptos::attr::Attribute, ()> {
    navigation_menu_aligned(NavigationMenuAlign::Start)
}

pub fn navigation_menu_aligned(
    align: NavigationMenuAlign,
) -> html::HtmlElement<html::Nav, impl leptos::attr::Attribute, ()> {
    html::nav()
        .attr("data-slot", "navigation-menu")
        .attr(
            "data-align",
            match align {
                NavigationMenuAlign::Start => "start",
                NavigationMenuAlign::Center => "center",
                NavigationMenuAlign::End => "end",
            },
        )
        .class(navigation_menu_style().base().classes())
}

pub fn navigation_menu_indicator() -> impl IntoView {
    html::span()
        .attr("data-slot", "navigation-menu-indicator")
        .attr("aria-hidden", "true")
        .class(navigation_menu_style().indicator().classes())
        .child(html::div().class(navigation_menu_style().indicator_arrow().classes()))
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
    navigation_menu_active_link(false)
}

pub fn navigation_menu_active_link(
    active: impl Into<Signal<bool>>,
) -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    let active = active.into();
    html::a()
        .attr("data-slot", "navigation-menu-link")
        .attr("data-active", move || active.get().then_some(""))
        .attr("aria-current", move || active.get().then_some("page"))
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
    let node = NodeRef::<html::Div>::new();
    let trigger = NodeRef::<html::Button>::new();
    let open = RwSignal::new(false);
    let clicked = RwSignal::new(false);
    let close = move || {
        open.set(false);
        clicked.set(false);
    };
    leptos_aria_overlay::use_overlay_dismiss(node, open.into(), Box::new(close));
    html::div()
        .node_ref(node)
        .class("relative")
        .on(leptos::ev::pointerleave, move |e| {
            if e.pointer_type() == "mouse" {
                close();
            }
        })
        .on(leptos::ev::keydown, move |e| {
            if e.key() == "Escape" && open.get_untracked() {
                close();
                if let Some(el) = trigger.get_untracked() {
                    let _ = el.focus();
                }
            }
        })
        .child((
            html::button()
                .node_ref(trigger)
                .attr("type", "button")
                .attr("data-slot", "navigation-menu-trigger")
                .attr("data-popup-open", move || open.get().then_some(""))
                .attr("aria-expanded", move || open.get().to_string())
                .on(leptos::ev::pointerenter, move |e| {
                    if e.pointer_type() == "mouse" {
                        open.set(true);
                    }
                })
                .on(leptos::ev::click, move |_| {
                    if clicked.get_untracked() {
                        close();
                    } else {
                        open.set(true);
                        clicked.set(true);
                    }
                })
                .on(leptos::ev::keydown, move |e| {
                    if e.key() == "ArrowDown" {
                        use leptos::wasm_bindgen::JsCast;
                        e.prevent_default();
                        open.set(true);
                        request_animation_frame(move || {
                            if let Some(link) = node
                                .get_untracked()
                                .and_then(|el| {
                                    el.query_selector("[data-slot=navigation-menu-content] a[href]")
                                        .ok()
                                        .flatten()
                                })
                                .and_then(|el| el.dyn_into::<leptos::web_sys::HtmlElement>().ok())
                            {
                                let _ = link.focus();
                            }
                        });
                    }
                })
                .class(navigation_menu_style().trigger().classes())
                .child((
                    label.into(),
                    icon(
                        NAVIGATION_MENU_EXPAND,
                        navigation_menu_style().arrow().classes(),
                    ),
                )),
            html::div()
                .hidden(move || !open.get())
                .class(navigation_menu_style().positioner().classes())
                .child(
                    html::div()
                        .class(navigation_menu_style().popup().classes())
                        .on(leptos::ev::click, move |_| close())
                        .child(navigation_menu_content().child(content)),
                ),
        ))
}
