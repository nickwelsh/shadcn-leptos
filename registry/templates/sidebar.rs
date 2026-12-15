use super::icons::SIDEBAR_TOGGLE;
use super::icons::icon;
use super::sheet::{SheetSide, sheet, sheet_description, sheet_header, sheet_title};
use leptos::{ev, html, prelude::*, wasm_bindgen::JsCast};
use leptos_aria_utils::{focus_safely, is_tabbable};
use tailwind_variants::tv;

tv! {
    pub sidebar_style {
        slots: {
            provider: "{{sidebar.SidebarProvider.div1}}",
            inset: "{{sidebar.SidebarInset.main1}}",
            input: "{{input.Input.InputPrimitive1}} {{sidebar.SidebarInput.Input1}}",
            header: "{{sidebar.SidebarHeader.div1}}",
            footer: "{{sidebar.SidebarFooter.div1}}",
            separator: "{{sidebar.SidebarSeparator.Separator1}}",
            content: "{{sidebar.SidebarContent.div1}}",
            group: "{{sidebar.SidebarGroup.div1}}",
            group_label: "{{sidebar.SidebarGroupLabel.Element1}}",
            group_action: "{{sidebar.SidebarGroupAction.button1}}",
            group_content: "{{sidebar.SidebarGroupContent.div1}}",
            menu: "{{sidebar.SidebarMenu.div1}}",
            menu_item: "{{sidebar.SidebarMenuItem.div1}}",
            menu_button: "{{sidebar.SidebarMenuButton.LinkPrimitive1}}",
            menu_action: "{{sidebar.SidebarMenuAction.ButtonPrimitive1}}",
            menu_badge: "{{sidebar.SidebarMenuBadge.div1}}",
            menu_skeleton: "{{sidebar.SidebarMenuSkeleton.div1}}",
            menu_skeleton_icon: "{{skeleton.Skeleton.div1}} {{sidebar.SidebarMenuSkeleton.Skeleton1}}",
            menu_skeleton_text: "{{skeleton.Skeleton.div1}} {{sidebar.SidebarMenuSkeleton.Skeleton2}}",
            menu_sub: "{{sidebar.SidebarMenuSub.ul1}}",
            menu_sub_item: "{{sidebar.SidebarMenuSubItem.li1}}",
            menu_sub_button: "{{sidebar.SidebarMenuSubButton.LinkPrimitive1}}",
            base: "{{sidebar.Sidebar.div3}}",
            static_panel: "{{sidebar.Sidebar.div1}}",
            gap: "{{sidebar.Sidebar.div4}}",
            container: "{{sidebar.Sidebar.div5}}",
            trigger: "{{button.base}} {{button.variant.ghost}} {{button.size.icon-sm}} {{sidebar.SidebarTrigger.Button1}} aria-expanded:bg-transparent aria-expanded:text-inherit aria-expanded:hover:bg-muted",
            inner: "{{sidebar.Sidebar.div6}}",
            rail: "{{sidebar.SidebarRail.button1}}",
        },
        variants: {
            variant: {
                Default => { menu_button: "{{sidebar.sidebarMenuButtonVariants.variant.default}}" },
                Outline => { menu_button: "{{sidebar.sidebarMenuButtonVariants.variant.outline}}" },
            },
            size: {
                Default => { menu_button: "{{sidebar.sidebarMenuButtonVariants.size.default}}" },
                Sm => { menu_button: "{{sidebar.sidebarMenuButtonVariants.size.sm}}" },
                Lg => { menu_button: "{{sidebar.sidebarMenuButtonVariants.size.lg}}" },
            },
            side: {
                Left => { base: "" },
                Right => { base: "" },
            },
            collapsible: {
                Offcanvas => { base: "" },
                Icon => { base: "" },
                None => { base: "" },
            },
            appearance: {
                Sidebar => { gap: "group-data-[collapsible=icon]:w-(--sidebar-width-icon)", container: "group-data-[collapsible=icon]:w-(--sidebar-width-icon) group-data-[side=left]:border-r group-data-[side=right]:border-l" },
                Floating => { gap: "group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4)))]", container: "p-2 group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4))+2px)]" },
                Inset => { gap: "group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4)))]", container: "p-2 group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4))+2px)]" },
            },
        },
        defaults: { variant: Default, size: Default, side: Left, collapsible: Offcanvas, appearance: Sidebar },
    }
}

pub fn sidebar_provider() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sidebar_provider_with_class(None)
}

fn sidebar_provider_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().provider().classes();
    html::div()
        .attr("data-slot", "sidebar-wrapper")
        .style("--sidebar-width:16rem;--sidebar-width-icon:3rem")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_inset() -> html::HtmlElement<html::Main, impl leptos::attr::Attribute, ()> {
    sidebar_inset_with_class(None)
}

fn sidebar_inset_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Main, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().inset().classes();
    html::main()
        .attr("data-slot", "sidebar-inset")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_input() -> html::HtmlElement<html::Input, impl leptos::attr::Attribute, ()> {
    sidebar_input_with_class(None)
}

fn sidebar_input_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Input, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().input().classes();
    html::input()
        .attr("data-slot", "sidebar-input")
        .attr("data-sidebar", "input")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sidebar_header_with_class(None)
}

fn sidebar_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().header().classes();
    html::div()
        .attr("data-slot", "sidebar-header")
        .attr("data-sidebar", "header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sidebar_footer_with_class(None)
}

fn sidebar_footer_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().footer().classes();
    html::div()
        .attr("data-slot", "sidebar-footer")
        .attr("data-sidebar", "footer")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_separator() -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    sidebar_separator_with_class(None)
}

fn sidebar_separator_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().separator().classes();
    html::hr()
        .attr("data-slot", "sidebar-separator")
        .attr("data-sidebar", "separator")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sidebar_content_with_class(None)
}

fn sidebar_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().content().classes();
    html::div()
        .attr("data-slot", "sidebar-content")
        .attr("data-sidebar", "content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sidebar_group_with_class(None)
}

fn sidebar_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().group().classes();
    html::div()
        .attr("data-slot", "sidebar-group")
        .attr("data-sidebar", "group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_group_label() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sidebar_group_label_with_class(None)
}

fn sidebar_group_label_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().group_label().classes();
    html::div()
        .attr("data-slot", "sidebar-group-label")
        .attr("data-sidebar", "group-label")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_group_action() -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    sidebar_group_action_with_class(None)
}

fn sidebar_group_action_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().group_action().classes();
    html::button()
        .attr("data-slot", "sidebar-group-action")
        .attr("data-sidebar", "group-action")
        .attr("type", "button")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_group_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sidebar_group_content_with_class(None)
}

fn sidebar_group_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().group_content().classes();
    html::div()
        .attr("data-slot", "sidebar-group-content")
        .attr("data-sidebar", "group-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_menu() -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    sidebar_menu_with_class(None)
}

fn sidebar_menu_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().menu().classes();
    html::ul()
        .attr("data-slot", "sidebar-menu")
        .attr("data-sidebar", "menu")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_menu_item() -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    sidebar_menu_item_with_class(None)
}

fn sidebar_menu_item_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().menu_item().classes();
    html::li()
        .attr("data-slot", "sidebar-menu-item")
        .attr("data-sidebar", "menu-item")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub use sidebar_style::Size as SidebarMenuButtonSize;
pub use sidebar_style::Variant as SidebarMenuButtonVariant;
pub struct SidebarMenuButtonBuilder {
    variant: SidebarMenuButtonVariant,
    size: SidebarMenuButtonSize,
    active: Signal<bool>,
    tooltip: Option<(SidebarState, String)>,
    tooltip_content: Option<Children>,
}
pub fn sidebar_menu_button() -> SidebarMenuButtonBuilder {
    SidebarMenuButtonBuilder {
        variant: SidebarMenuButtonVariant::Default,
        size: SidebarMenuButtonSize::Default,
        active: false.into(),
        tooltip: None,
        tooltip_content: None,
    }
}
impl SidebarMenuButtonBuilder {
    /// Hover and keyboard-focus tooltip, only while the desktop sidebar is collapsed.
    /// Use `.child(...)` to render the trigger together with its tooltip.
    pub fn tooltip(mut self, state: SidebarState, label: impl Into<String>) -> Self {
        self.tooltip = Some((state, label.into()));
        self
    }
    /// Rich tooltip body; the label supplied to `.tooltip(...)` remains the fallback.
    pub fn tooltip_content(mut self, content: impl IntoView + 'static) -> Self {
        self.tooltip_content = Some(Children::to_children(move || content));
        self
    }
    pub fn active(mut self, active: impl Into<Signal<bool>>) -> Self {
        self.active = active.into();
        self
    }
    pub fn variant(mut self, value: SidebarMenuButtonVariant) -> Self {
        self.variant = value;
        self
    }
    pub fn size(mut self, value: SidebarMenuButtonSize) -> Self {
        self.size = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
        html::button()
            .attr("data-slot", "sidebar-menu-button")
            .attr("data-sidebar", "menu-button")
            .attr("type", "button")
            .attr("data-active", move || self.active.get().to_string())
            .attr("data-variant", self.variant.as_str())
            .attr("data-size", self.size.as_str())
            .class(
                sidebar_style()
                    .variant(self.variant)
                    .size(self.size)
                    .menu_button()
                    .classes(),
            )
    }
    pub fn child(mut self, child: impl IntoView + 'static) -> impl IntoView {
        let tooltip = self.tooltip.take();
        let content = self.tooltip_content.take();
        let button = self.element().child(child);
        if let Some((state, label)) = tooltip {
            let open = RwSignal::new(false);
            Effect::new(move |_| {
                if open.get() && (state.open.get() || state.mobile.get()) {
                    open.set(false);
                }
            });
            let mut tip = super::tooltip::tooltip(label).open(open).placement(
                super::preview_portal::PopupPlacement {
                    side: super::preview_portal::PopupSide::Right,
                    ..Default::default()
                },
            );
            if let Some(content) = content {
                tip = tip.content(content());
            }
            tip.child(button).into_any()
        } else {
            button.into_any()
        }
    }
}

pub fn sidebar_menu_action() -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    sidebar_menu_action_with_class(None)
}

fn sidebar_menu_action_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().menu_action().classes();
    html::button()
        .attr("data-slot", "sidebar-menu-action")
        .attr("data-sidebar", "menu-action")
        .attr("type", "button")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_menu_badge() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sidebar_menu_badge_with_class(None)
}

fn sidebar_menu_badge_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().menu_badge().classes();
    html::div()
        .attr("data-slot", "sidebar-menu-badge")
        .attr("data-sidebar", "menu-badge")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

/// Keeps actions available to keyboard and touch users while hiding them at rest on desktop.
pub fn sidebar_menu_hover_action()
-> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    sidebar_menu_action().class(("md:opacity-0 md:[li:hover_&]:opacity-100 md:[li:focus-within_&]:opacity-100 focus:opacity-100", true))
}

pub fn sidebar_menu_skeleton_content(show_icon: bool, width: impl Into<String>) -> impl IntoView {
    sidebar_menu_skeleton().child((
        show_icon.then(|| {
            html::div()
                .attr("data-slot", "sidebar-menu-skeleton-icon")
                .attr("data-sidebar", "menu-skeleton-icon")
                .class(sidebar_style().menu_skeleton_icon().classes())
        }),
        html::div()
            .attr("data-slot", "sidebar-menu-skeleton-text")
            .attr("data-sidebar", "menu-skeleton-text")
            .class(sidebar_style().menu_skeleton_text().class("max-w-none flex-none").classes())
            .style(format!("width:{}", width.into())),
    ))
}

pub fn sidebar_menu_skeleton() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    sidebar_menu_skeleton_with_class(None)
}

fn sidebar_menu_skeleton_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().menu_skeleton().classes();
    html::div()
        .attr("data-slot", "sidebar-menu-skeleton")
        .attr("data-sidebar", "menu-skeleton")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_menu_sub() -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    sidebar_menu_sub_with_class(None)
}

fn sidebar_menu_sub_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().menu_sub().classes();
    html::ul()
        .attr("data-slot", "sidebar-menu-sub")
        .attr("data-sidebar", "menu-sub")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_menu_sub_item() -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    sidebar_menu_sub_item_with_class(None)
}

fn sidebar_menu_sub_item_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().menu_sub_item().classes();
    html::li()
        .attr("data-slot", "sidebar-menu-sub-item")
        .attr("data-sidebar", "menu-sub-item")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn sidebar_menu_sub_button() -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    sidebar_menu_sub_button_with_class(None)
}

fn sidebar_menu_sub_button_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    let base = sidebar_style().menu_sub_button().classes();
    html::a()
        .attr("data-slot", "sidebar-menu-sub-button")
        .attr("data-sidebar", "menu-sub-button")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[derive(Clone, Copy)]
pub struct SidebarState {
    pub open: RwSignal<bool>,
    id: StoredValue<String>,
    pub mobile: RwSignal<bool>,
    pub mobile_open: RwSignal<bool>,
}
impl SidebarState {
    pub fn new(id: impl Into<String>, initially_open: bool) -> Self {
        let state = Self {
            open: RwSignal::new(initially_open),
            id: StoredValue::new(id.into()),
            mobile: RwSignal::new(false),
            mobile_open: RwSignal::new(false),
        };
        Effect::new(move |_| {
            let open = state.open.get();
            let document = document().unchecked_into::<leptos::web_sys::HtmlDocument>();
            let _ = document.set_cookie(&format!(
                "sidebar_state={open}; path=/; max-age=604800; SameSite=Lax"
            ));
        });
        Effect::new(move |_| {
            // The physical Sheet must close (and unlock scrolling) on desktop,
            // without forgetting its open state the next time we go narrow.
            let resume_open = std::cell::Cell::new(false);
            let resize = move || {
                if let Some(width) = window().inner_width().ok().and_then(|v| v.as_f64()) {
                    let mobile = width < 768.;
                    if mobile != state.mobile.get_untracked() {
                        if mobile {
                            state.mobile_open.set(resume_open.get());
                        } else {
                            resume_open.set(state.mobile_open.get_untracked());
                            state.mobile_open.set(false);
                        }
                        state.mobile.set(mobile);
                    }
                }
            };
            resize();
            let on_resize = window_event_listener(leptos::ev::resize, move |_| resize());
            let listener = window_event_listener(leptos::ev::keydown, move |e| {
                if (e.meta_key() || e.ctrl_key()) && e.key().eq_ignore_ascii_case("b") {
                    e.prevent_default();
                    state.toggle();
                }
            });
            on_cleanup(move || {
                listener.remove();
                on_resize.remove();
            });
        });
        state
    }
    pub fn expanded(self) -> bool {
        if self.mobile.get() {
            self.mobile_open.get()
        } else {
            self.open.get()
        }
    }
    pub fn toggle_mobile(self) {
        self.mobile_open.update(|value| *value = !*value);
    }
    pub fn toggle(self) {
        let open = if self.mobile.get_untracked() {
            self.mobile_open
        } else {
            self.open
        };
        open.update(|v| *v = !*v);
    }
}
pub fn sidebar_trigger(state: SidebarState) -> impl IntoView {
    html::button()
        .attr("type", "button")
        .attr("data-slot", "sidebar-trigger")
        .attr("data-sidebar", "trigger")
        .attr("aria-label", "Toggle Sidebar")
        .attr("aria-controls", state.id.get_value())
        .attr("aria-expanded", move || state.expanded().to_string())
        .class(sidebar_style().trigger().classes())
        .on(leptos::ev::click, move |_| state.toggle())
        .child(icon(SIDEBAR_TOGGLE, String::new()))
}
pub use sidebar_style::{
    Appearance as SidebarAppearance, Collapsible as SidebarCollapsible, Side as SidebarSide,
};

// A native modal makes the background inert, but at the ends of its tab order
// Chromium moves focus to browser chrome. The reference Sheet wraps instead.
fn wrap_sheet_tab(e: ev::KeyboardEvent) {
    if e.key() != "Tab" || e.default_prevented() || e.ctrl_key() || e.alt_key() || e.meta_key() {
        return;
    }
    let Some(active) = document().active_element() else {
        return;
    };
    let Some(dialog) = active.closest("dialog").ok().flatten() else {
        return;
    };
    if !dialog.has_attribute("data-mobile") {
        return;
    }
    let Ok(elements) = dialog.query_selector_all("*") else {
        return;
    };
    let mut stops = (0..elements.length())
        .filter_map(|i| {
            elements
                .item(i)?
                .dyn_into::<leptos::web_sys::Element>()
                .ok()
        })
        .filter(is_tabbable);
    let Some(first) = stops.next() else { return };
    let last = stops.next_back().unwrap_or_else(|| first.clone());
    let target = if e.shift_key()
        && (active == first || active.get_attribute("data-slot").as_deref() == Some("sheet"))
    {
        last
    } else if !e.shift_key() && active == last {
        first
    } else {
        return;
    };
    e.prevent_default();
    focus_safely(target);
}

pub struct SidebarBuilder {
    state: SidebarState,
    side: SidebarSide,
    variant: SidebarAppearance,
    collapsible: SidebarCollapsible,
}
pub fn sidebar(state: SidebarState) -> SidebarBuilder {
    SidebarBuilder {
        state,
        side: SidebarSide::Left,
        variant: SidebarAppearance::Sidebar,
        collapsible: SidebarCollapsible::Offcanvas,
    }
}
impl SidebarBuilder {
    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }
    pub fn variant(mut self, variant: SidebarAppearance) -> Self {
        self.variant = variant;
        self
    }
    pub fn collapsible(mut self, mode: SidebarCollapsible) -> Self {
        self.collapsible = mode;
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let state = self.state;
        let mode = self.collapsible;
        // Standalone sidebars need the same widths as a provider. Otherwise
        // the offcanvas offset is invalid and a collapsed panel still intercepts clicks.
        const STANDALONE: &str = "[&:not([data-slot=sidebar-wrapper]_*)]:[--sidebar-width:16rem] [&:not([data-slot=sidebar-wrapper]_*)]:[--sidebar-width-icon:3rem]";
        if matches!(mode, SidebarCollapsible::None) {
            return html::aside()
                .id(self.state.id.get_value())
                .attr("data-slot", "sidebar")
                .class(sidebar_style().static_panel().class(STANDALONE).classes())
                .child(child)
                .into_any();
        }
        let desktop_host = NodeRef::<html::Div>::new();
        let mobile_host = NodeRef::<html::Div>::new();
        let inner = NodeRef::<html::Div>::new();
        // `child` is a view, not a factory. Move its hydrated root rather than
        // duplicating ids/listeners or asking callers to rebuild it on resize.
        Effect::new(move |_| {
            let host = if state.mobile.get() {
                mobile_host
            } else {
                desktop_host
            };
            if let (Some(host), Some(inner)) = (host.get(), inner.get()) {
                if inner.parent_element().as_ref() != Some(host.as_ref()) {
                    let _ = host.append_child(&inner);
                }
            }
        });
        let mobile = sheet(state.mobile_open, "Sidebar")
            .side(match self.side {
                SidebarSide::Left => SheetSide::Left,
                SidebarSide::Right => SheetSide::Right,
            })
            .child((
                sheet_header().class(("sr-only", true)).child((
                    sheet_title().child("Sidebar"),
                    sheet_description().child("Displays the mobile sidebar."),
                )),
                html::div()
                    .node_ref(mobile_host)
                    // The sheet supplies the surface. Keep the moved child, not
                    // the desktop sidebar's additional opaque box.
                    .class("flex h-full w-full flex-col [&>[data-slot=sidebar-inner]]:contents"),
            ))
            .attr("id", move || {
                state.mobile.get().then(|| state.id.get_value())
            })
            .attr("data-sidebar", "sidebar")
            .attr("data-mobile", "true")
            .attr("style", "--sidebar-width:18rem")
            .add_any_attr(ev::on(ev::keydown, wrap_sheet_tab))
            .add_any_attr(leptos::tachys::html::class::class((
                "[&>[data-slot=sheet-content]]:bg-sidebar",
                true,
            )))
            .add_any_attr(leptos::tachys::html::class::class((
                "[&>[data-slot=sheet-content]]:text-sidebar-foreground",
                true,
            )));
        let style = sidebar_style().appearance(self.variant);
        let desktop = html::aside()
            .id(move || (!state.mobile.get()).then(|| state.id.get_value()))
            .attr("data-slot", "sidebar")
            .attr("data-side", self.side.as_str())
            .attr("data-variant", self.variant.as_str())
            .attr("data-state", move || {
                if state.open.get() {
                    "expanded"
                } else {
                    "collapsed"
                }
            })
            .attr("data-collapsible", move || {
                if state.open.get() { "" } else { mode.as_str() }
            })
            .class(style.base().class(STANDALONE).classes())
            .child((
                html::div()
                    .attr("data-slot", "sidebar-gap")
                    .class(style.gap().classes()),
                html::div()
                    .node_ref(desktop_host)
                    .attr("data-slot", "sidebar-container")
                    .attr("data-side", self.side.as_str())
                    .class(style.container().classes())
                    .child(
                        html::div()
                            .node_ref(inner)
                            .attr("data-sidebar", "sidebar")
                            .attr("data-slot", "sidebar-inner")
                            .class(style.inner().classes())
                            .child(child),
                    ),
            ));
        (desktop, mobile).into_any()
    }
}
pub fn sidebar_rail(state: SidebarState) -> impl IntoView {
    html::button()
        .attr("type", "button")
        .attr("aria-label", "Toggle Sidebar")
        .attr("title", "Toggle Sidebar")
        .attr("tabindex", "-1")
        .attr("data-sidebar", "rail")
        .attr("aria-controls", state.id.get_value())
        .attr("data-slot", "sidebar-rail")
        .class(sidebar_style().rail().classes())
        .on(leptos::ev::click, move |_| state.toggle())
}

#[leptos::component]
pub fn SidebarProvider(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_provider_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarInset(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_inset_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarInput(#[prop(optional, into)] class: Option<Signal<String>>) -> impl IntoView {
    sidebar_input_with_class(class)
}

#[leptos::component]
pub fn SidebarHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarFooter(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_footer_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarSeparator(#[prop(optional, into)] class: Option<Signal<String>>) -> impl IntoView {
    sidebar_separator_with_class(class)
}

#[leptos::component]
pub fn SidebarContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_group_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarGroupLabel(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_group_label_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarGroupAction(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_group_action_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarGroupContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_group_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarMenu(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_menu_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarMenuItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_menu_item_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarMenuButton(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] tooltip_content: Option<AnyView>,
    #[prop(optional, into)] active: Option<Signal<bool>>,
    #[prop(optional)] variant: Option<SidebarMenuButtonVariant>,
    #[prop(optional)] size: Option<SidebarMenuButtonSize>,
) -> impl IntoView {
    let mut builder = sidebar_menu_button();
    if let Some(tooltip_content) = tooltip_content {
        builder = builder.tooltip_content(tooltip_content);
    }
    if let Some(active) = active {
        builder = builder.active(active);
    }
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarMenuAction(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_menu_action_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarMenuBadge(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_menu_badge_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarMenuHoverAction(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    sidebar_menu_hover_action().child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarMenuSkeletonContent(show_icon: bool, #[prop(into)] width: String) -> impl IntoView {
    sidebar_menu_skeleton_content(show_icon, width)
}

#[leptos::component]
pub fn SidebarMenuSkeleton(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_menu_skeleton_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarMenuSub(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_menu_sub_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarMenuSubItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_menu_sub_item_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarMenuSubButton(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    sidebar_menu_sub_button_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarTrigger(state: SidebarState) -> impl IntoView {
    sidebar_trigger(state)
}

#[leptos::component]
pub fn Sidebar(
    #[prop(optional)] children: Option<Children>,
    state: SidebarState,
    #[prop(optional)] side: Option<SidebarSide>,
    #[prop(optional)] variant: Option<SidebarAppearance>,
    #[prop(optional)] collapsible: Option<SidebarCollapsible>,
) -> impl IntoView {
    let mut builder = sidebar(state);
    if let Some(side) = side {
        builder = builder.side(side);
    }
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(collapsible) = collapsible {
        builder = builder.collapsible(collapsible);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn SidebarRail(state: SidebarState) -> impl IntoView {
    sidebar_rail(state)
}
