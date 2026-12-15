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

#[derive(Clone, Copy)]
pub struct NavigationMenuState {
    pub active: RwSignal<Option<String>>,
    viewport: NodeRef<html::Div>,
    placement: StoredValue<Option<super::preview_portal::PopupPlacement>>,
}
impl NavigationMenuState {
    pub fn new() -> Self {
        Self {
            active: RwSignal::new(None),
            viewport: NodeRef::new(),
            placement: StoredValue::new(None),
        }
    }
    pub fn placement(self, placement: super::preview_portal::PopupPlacement) -> Self {
        self.placement.set_value(Some(placement));
        self
    }
}
/// Builds disclosures in one scope and moves their panels into one shared viewport.
pub fn navigation_menu_shared<V: IntoView + 'static>(
    state: NavigationMenuState,
    align: NavigationMenuAlign,
    children: impl FnOnce() -> V + Send + 'static,
) -> impl IntoView {
    // Base UI's shared positioner follows the active item's trigger, not the
    // navigation root. Sharing the viewport must not freeze its inline origin
    // at the first item when switching to a sibling.
    if state.placement.get_value().is_none() {
        state
            .placement
            .set_value(Some(super::preview_portal::PopupPlacement {
                align: match align {
                    NavigationMenuAlign::Start => super::preview_portal::PopupAlign::Start,
                    NavigationMenuAlign::Center => super::preview_portal::PopupAlign::Center,
                    NavigationMenuAlign::End => super::preview_portal::PopupAlign::End,
                },
                side_offset: 8.,
                ..Default::default()
            }));
    }
    Unsuspend::new(move || {
        let owner = Owner::new();
        let view = owner.with(|| {
            provide_context(state);
            navigation_menu_aligned(align)
                .on(leptos::ev::pointerleave, move |event| {
                    if event.pointer_type() == "mouse" {
                        state.active.set(None);
                    }
                })
                .child((
                    children(),
                    html::div()
                        .node_ref(state.viewport)
                        .attr("data-slot", "navigation-menu-viewport")
                        .hidden(move || state.active.get().is_none())
                        // The positioner supplies the 8px offset; do not also
                        // apply the legacy inline positioner's padding. Keep a
                        // pointer bridge so entering the popup crosses no gap.
                        .style("padding-top:0;transform:none")
                        .class(
                            navigation_menu_style()
                                .positioner()
                                .class("before:absolute before:inset-x-0 before:-top-2 before:h-2")
                                .classes(),
                        ),
                ))
        });
        leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
    })
}

pub fn navigation_menu() -> html::HtmlElement<html::Nav, impl leptos::attr::Attribute, ()> {
    navigation_menu_aligned(NavigationMenuAlign::Start)
}

pub fn navigation_menu_aligned(
    align: NavigationMenuAlign,
) -> html::HtmlElement<html::Nav, impl leptos::attr::Attribute, ()> {
    navigation_menu_aligned_with_class(align, None)
}

fn navigation_menu_aligned_with_class(
    align: NavigationMenuAlign,
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Nav, impl leptos::attr::Attribute, ()> {
    let base = navigation_menu_style().base().classes();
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
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
        .on(leptos::ev::keydown, move |event| {
            use leptos::wasm_bindgen::JsCast;
            let Some(target) = event
                .target()
                .and_then(|el| el.dyn_into::<leptos::web_sys::Element>().ok())
            else {
                return;
            };
            let Some(nav) = target.closest("[data-slot=navigation-menu]").ok().flatten() else {
                return;
            };
            if target.get_attribute("data-slot").as_deref() != Some("navigation-menu-trigger") {
                return;
            }
            let Ok(nodes) =
                nav.query_selector_all("[data-slot=navigation-menu-trigger]:not(:disabled)")
            else {
                return;
            };
            let buttons = (0..nodes.length())
                .filter_map(|i| {
                    nodes
                        .item(i)?
                        .dyn_into::<leptos::web_sys::HtmlElement>()
                        .ok()
                })
                .collect::<Vec<_>>();
            let Some(index) = buttons.iter().position(|el| el.is_same_node(Some(&target))) else {
                return;
            };
            let rtl = nav.matches(":dir(rtl)").unwrap_or(false);
            let next = match event.key().as_str() {
                "ArrowRight" if !rtl => (index + 1) % buttons.len(),
                "ArrowLeft" if rtl => (index + 1) % buttons.len(),
                "ArrowLeft" | "ArrowRight" => (index + buttons.len() - 1) % buttons.len(),
                "Home" => 0,
                "End" => buttons.len() - 1,
                _ => return,
            };
            event.prevent_default();
            let was_open = target.get_attribute("aria-expanded").as_deref() == Some("true");
            let _ = buttons[next].focus();
            if was_open && next != index {
                buttons[next].click();
            }
        })
}

pub fn navigation_menu_indicator() -> impl IntoView {
    html::span()
        .attr("data-slot", "navigation-menu-indicator")
        .attr("aria-hidden", "true")
        .class(navigation_menu_style().indicator().classes())
        .child(html::div().class(navigation_menu_style().indicator_arrow().classes()))
}

pub fn navigation_menu_list() -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    navigation_menu_list_with_class(None)
}

fn navigation_menu_list_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    let base = navigation_menu_style().list().classes();
    html::ul()
        .attr("data-slot", "navigation-menu-list")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn navigation_menu_item() -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    navigation_menu_item_with_class(None)
}

fn navigation_menu_item_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    let base = navigation_menu_style().item().classes();
    html::li()
        .attr("data-slot", "navigation-menu-item")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn navigation_menu_link() -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    navigation_menu_active_link(false)
}

pub fn navigation_menu_active_link(
    active: impl Into<Signal<bool>>,
) -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    navigation_menu_active_link_with_class(active, None)
}

fn navigation_menu_active_link_with_class(
    active: impl Into<Signal<bool>>,
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    let base = navigation_menu_style().link().classes();
    let active = active.into();
    html::a()
        .attr("data-slot", "navigation-menu-link")
        .attr("data-active", move || active.get().then_some(""))
        .attr("aria-current", move || active.get().then_some("page"))
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn navigation_menu_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    navigation_menu_content_with_class(None)
}

fn navigation_menu_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = navigation_menu_style().content().classes();
    html::div()
        .attr("data-slot", "navigation-menu-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn navigation_menu_disclosure(
    label: impl Into<String>,
    content: impl IntoView + 'static,
) -> impl IntoView {
    let label = label.into();
    let key = StoredValue::new(label.clone());
    let shared = use_context::<NavigationMenuState>();
    let node = NodeRef::<html::Div>::new();
    let trigger = NodeRef::<html::Button>::new();
    let panel = NodeRef::<html::Div>::new();
    let open = RwSignal::new(false);
    let clicked = RwSignal::new(false);
    let close = move || {
        open.set(false);
        clicked.set(false);
        if let Some(state) = shared {
            if state.active.get_untracked().as_ref() == Some(&key.get_value()) {
                state.active.set(None);
            }
        }
    };
    let show = move || {
        if let Some(state) = shared {
            state.active.set(Some(key.get_value()));
        }
        open.set(true);
    };
    if let Some(state) = shared {
        Effect::new(move |_| {
            let active = state.active.get();
            let selected = active.as_ref() == Some(&key.get_value());
            open.set(selected);
            if !selected {
                clicked.set(false);
            }
        });
        Effect::new(move |_| {
            if let (Some(viewport), Some(panel)) = (state.viewport.get(), panel.get()) {
                let home = panel.parent_node();
                let _ = viewport.append_child(&panel);
                let nodes = StoredValue::new_local((home, panel));
                on_cleanup(move || {
                    nodes.with_value(|(home, panel)| {
                        if let Some(home) = home {
                            let _ = home.append_child(panel);
                        }
                    })
                });
            }
        });
        Effect::new(move |_| {
            if !open.get() {
                return;
            }
            let Some(placement) = state.placement.get_value() else {
                return;
            };
            let update = move || {
                use leptos::wasm_bindgen::JsCast;
                if let (Some(trigger), Some(viewport), Some(panel)) = (
                    trigger.get_untracked(),
                    state.viewport.get_untracked(),
                    panel.get_untracked(),
                ) {
                    // Measure intrinsic content, then constrain the shared
                    // positioner and let the popup fill it, as Base UI does.
                    // Leaving both at max-content changes fractional layout
                    // by one layout unit and visibly shifts the popup ring.
                    let viewport_style = leptos::web_sys::HtmlElement::style(&viewport);
                    let _ = viewport_style.set_property("width", "auto");
                    if let Some(popup) = panel
                        .first_element_child()
                        .and_then(|el| el.dyn_into::<leptos::web_sys::HtmlElement>().ok())
                    {
                        let _ = popup.style().set_property("width", "max-content");
                        if let Ok(Some(computed)) = window().get_computed_style(&popup) {
                            if let Ok(width) = computed.get_property_value("width") {
                                let _ = viewport_style.set_property("width", &width);
                            }
                        }
                        let _ = popup.style().set_property("width", "auto");
                    }
                    // Base UI enables adaptive-origin positioning here, which
                    // publishes raw left/top rather than Floating UI's rounded
                    // transform coordinates. Preserve the active trigger's
                    // fractional origin for the popup ring and shadow.
                    super::preview_portal::position_popup(&trigger, &viewport, placement);
                }
            };
            request_animation_frame(update);
            let resize = window_event_listener(leptos::ev::resize, move |_| update());
            let scroll = window_event_listener(leptos::ev::scroll, move |_| update());
            on_cleanup(move || {
                resize.remove();
                scroll.remove();
            });
        });
        // The shared viewport remains inside the nav, so one outside boundary includes all panels.
        Effect::new(move |_| {
            if !open.get() {
                return;
            }
            let listener = window_event_listener(leptos::ev::pointerdown, move |event| {
                use leptos::wasm_bindgen::JsCast;
                let target = event
                    .target()
                    .and_then(|el| el.dyn_into::<leptos::web_sys::Node>().ok());
                if let Some(nav) = node
                    .get_untracked()
                    .and_then(|node| node.closest("nav").ok().flatten())
                {
                    if !nav.contains(target.as_ref()) {
                        close();
                    }
                }
            });
            on_cleanup(move || listener.remove());
        });
    } else {
        leptos_aria_overlay::use_overlay_dismiss(node, open.into(), Box::new(close));
    }
    html::div()
        .node_ref(node)
        .class("relative")
        .on(leptos::ev::pointerleave, move |e| {
            if e.pointer_type() == "mouse" && shared.is_none() {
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
                        show();
                    }
                })
                .on(leptos::ev::click, move |_| {
                    if open.get_untracked() && clicked.get_untracked() {
                        close();
                    } else {
                        show();
                        clicked.set(true);
                    }
                })
                .on(leptos::ev::keydown, move |e| {
                    if e.key() == "ArrowDown" {
                        use leptos::wasm_bindgen::JsCast;
                        e.prevent_default();
                        show();
                        request_animation_frame(move || {
                            if let Some(link) = panel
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
                    label,
                    icon(
                        NAVIGATION_MENU_EXPAND,
                        navigation_menu_style().arrow().classes(),
                    ),
                )),
            html::div()
                .node_ref(panel)
                .hidden(move || !open.get())
                .class(if shared.is_some() {
                    String::new()
                } else {
                    navigation_menu_style().positioner().classes()
                })
                .on(leptos::ev::keydown, move |event| {
                    if event.key() == "Escape" {
                        close();
                        if let Some(trigger) = trigger.get_untracked() {
                            let _ = trigger.focus();
                        }
                    }
                })
                .child(
                    html::div()
                        .class(navigation_menu_style().popup().classes())
                        .on(leptos::ev::click, move |_| close())
                        .child(navigation_menu_content().child(content)),
                ),
        ))
}

#[leptos::component]
pub fn NavigationMenu(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    navigation_menu().child(children.map(|children| children()))
}

#[leptos::component]
pub fn NavigationMenuAligned(
    #[prop(optional)] children: Option<Children>,
    align: NavigationMenuAlign,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    navigation_menu_aligned_with_class(align, class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn NavigationMenuIndicator() -> impl IntoView {
    navigation_menu_indicator()
}

#[leptos::component]
pub fn NavigationMenuList(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    navigation_menu_list_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn NavigationMenuItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    navigation_menu_item_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn NavigationMenuLink(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    navigation_menu_link().child(children.map(|children| children()))
}

#[leptos::component]
pub fn NavigationMenuActiveLink(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] active: Signal<bool>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    navigation_menu_active_link_with_class(active, class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn NavigationMenuContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    navigation_menu_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn NavigationMenuDisclosure(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] label: String,
) -> impl IntoView {
    navigation_menu_disclosure(label, children.map(|children| children()))
}
