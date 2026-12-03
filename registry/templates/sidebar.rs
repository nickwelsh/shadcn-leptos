use super::icons::SIDEBAR_TOGGLE;
use super::icons::icon;
use leptos::{html, prelude::*};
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
            menu_sub: "{{sidebar.SidebarMenuSub.ul1}}",
            menu_sub_item: "{{sidebar.SidebarMenuSubItem.li1}}",
            menu_sub_button: "{{sidebar.SidebarMenuSubButton.LinkPrimitive1}}",
            base: "{{sidebar.Sidebar.div1}} group peer [--sidebar-width:16rem] max-md:fixed max-md:inset-y-0 max-md:z-40 max-md:shadow-lg data-[side=right]:order-last data-[side=right]:end-0 data-[side=left]:start-0 data-[collapsible=icon]:w-12 data-[collapsible=offcanvas]:hidden data-[variant=floating]:p-2 data-[variant=inset]:p-2",
            trigger: "{{sidebar.SidebarTrigger.Button1}} {{button.base}} {{button.size.icon-sm}} {{button.variant.ghost}}",
            inner: "{{sidebar.Sidebar.div6}} min-h-0",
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
                Sidebar => { base: "" },
                Floating => { base: "" },
                Inset => { base: "" },
            },
        },
        defaults: { variant: Default, size: Default, side: Left, collapsible: Offcanvas, appearance: Sidebar },
    }
}

pub fn sidebar_provider() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "sidebar-wrapper")
        .class(sidebar_style().provider().classes())
}

pub fn sidebar_inset() -> html::HtmlElement<html::Main, impl leptos::attr::Attribute, ()> {
    html::main()
        .attr("data-slot", "sidebar-inset")
        .class(sidebar_style().inset().classes())
}

pub fn sidebar_input() -> html::HtmlElement<html::Input, impl leptos::attr::Attribute, ()> {
    html::input()
        .attr("data-slot", "sidebar-input")
        .attr("data-sidebar", "input")
        .class(sidebar_style().input().classes())
}

pub fn sidebar_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "sidebar-header")
        .attr("data-sidebar", "header")
        .class(sidebar_style().header().classes())
}

pub fn sidebar_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "sidebar-footer")
        .attr("data-sidebar", "footer")
        .class(sidebar_style().footer().classes())
}

pub fn sidebar_separator() -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    html::hr()
        .attr("data-slot", "sidebar-separator")
        .attr("data-sidebar", "separator")
        .class(sidebar_style().separator().classes())
}

pub fn sidebar_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "sidebar-content")
        .attr("data-sidebar", "content")
        .class(sidebar_style().content().classes())
}

pub fn sidebar_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "sidebar-group")
        .attr("data-sidebar", "group")
        .class(sidebar_style().group().classes())
}

pub fn sidebar_group_label() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "sidebar-group-label")
        .attr("data-sidebar", "group-label")
        .class(sidebar_style().group_label().classes())
}

pub fn sidebar_group_action() -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    html::button()
        .attr("data-slot", "sidebar-group-action")
        .attr("data-sidebar", "group-action")
        .attr("type", "button")
        .class(sidebar_style().group_action().classes())
}

pub fn sidebar_group_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "sidebar-group-content")
        .attr("data-sidebar", "group-content")
        .class(sidebar_style().group_content().classes())
}

pub fn sidebar_menu() -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    html::ul()
        .attr("data-slot", "sidebar-menu")
        .attr("data-sidebar", "menu")
        .class(sidebar_style().menu().classes())
}

pub fn sidebar_menu_item() -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    html::li()
        .attr("data-slot", "sidebar-menu-item")
        .attr("data-sidebar", "menu-item")
        .class(sidebar_style().menu_item().classes())
}

pub use sidebar_style::Size as SidebarMenuButtonSize;
pub use sidebar_style::Variant as SidebarMenuButtonVariant;
pub struct SidebarMenuButtonBuilder {
    variant: SidebarMenuButtonVariant,
    size: SidebarMenuButtonSize,
}
pub fn sidebar_menu_button() -> SidebarMenuButtonBuilder {
    SidebarMenuButtonBuilder {
        variant: SidebarMenuButtonVariant::Default,
        size: SidebarMenuButtonSize::Default,
    }
}
impl SidebarMenuButtonBuilder {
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
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn sidebar_menu_action() -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
    html::button()
        .attr("data-slot", "sidebar-menu-action")
        .attr("data-sidebar", "menu-action")
        .attr("type", "button")
        .class(sidebar_style().menu_action().classes())
}

pub fn sidebar_menu_badge() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "sidebar-menu-badge")
        .attr("data-sidebar", "menu-badge")
        .class(sidebar_style().menu_badge().classes())
}

pub fn sidebar_menu_skeleton() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "sidebar-menu-skeleton")
        .attr("data-sidebar", "menu-skeleton")
        .class(sidebar_style().menu_skeleton().classes())
}

pub fn sidebar_menu_sub() -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    html::ul()
        .attr("data-slot", "sidebar-menu-sub")
        .attr("data-sidebar", "menu-sub")
        .class(sidebar_style().menu_sub().classes())
}

pub fn sidebar_menu_sub_item() -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    html::li()
        .attr("data-slot", "sidebar-menu-sub-item")
        .attr("data-sidebar", "menu-sub-item")
        .class(sidebar_style().menu_sub_item().classes())
}

pub fn sidebar_menu_sub_button() -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    html::a()
        .attr("data-slot", "sidebar-menu-sub-button")
        .attr("data-sidebar", "menu-sub-button")
        .class(sidebar_style().menu_sub_button().classes())
}

#[derive(Clone, Copy)]
pub struct SidebarState {
    pub open: RwSignal<bool>,
    id: StoredValue<String>,
}
impl SidebarState {
    pub fn new(id: impl Into<String>, initially_open: bool) -> Self {
        let open = RwSignal::new(initially_open);
        Effect::new(move |_| {
            let listener = window_event_listener(leptos::ev::keydown, move |e| {
                if (e.meta_key() || e.ctrl_key()) && e.key().eq_ignore_ascii_case("b") {
                    e.prevent_default();
                    open.update(|v| *v = !*v);
                }
            });
            on_cleanup(move || listener.remove());
        });
        Self {
            open,
            id: StoredValue::new(id.into()),
        }
    }
}
pub fn sidebar_trigger(state: SidebarState) -> impl IntoView {
    html::button()
        .attr("type", "button")
        .attr("data-slot", "sidebar-trigger")
        .attr("aria-label", "Toggle sidebar")
        .attr("aria-controls", state.id.get_value())
        .attr("aria-expanded", move || state.open.get().to_string())
        .class(sidebar_style().trigger().classes())
        .on(leptos::ev::click, move |_| state.open.update(|v| *v = !*v))
        .child(icon(SIDEBAR_TOGGLE, String::new()))
}
pub use sidebar_style::{
    Appearance as SidebarAppearance, Collapsible as SidebarCollapsible, Side as SidebarSide,
};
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
        let open = self.state.open;
        let mode = self.collapsible;
        html::aside()
            .id(self.state.id.get_value())
            .attr("data-slot", "sidebar")
            .attr("data-side", self.side.as_str())
            .attr("data-variant", self.variant.as_str())
            .attr("data-state", move || {
                if open.get() || matches!(mode, SidebarCollapsible::None) {
                    "expanded"
                } else {
                    "collapsed"
                }
            })
            .attr("data-collapsible", move || {
                if open.get() { "" } else { mode.as_str() }
            })
            .class(sidebar_style().base().classes())
            .child(
                html::div()
                    .attr("data-sidebar", "sidebar")
                    .attr("data-slot", "sidebar-inner")
                    .class(sidebar_style().inner().classes())
                    .child(child),
            )
    }
}
pub fn sidebar_rail(state: SidebarState) -> impl IntoView {
    html::button()
        .attr("type", "button")
        .attr("aria-label", "Toggle sidebar")
        .attr("aria-controls", state.id.get_value())
        .attr("data-slot", "sidebar-rail")
        .class(sidebar_style().rail().classes())
        .on(leptos::ev::click, move |_| state.open.update(|v| *v = !*v))
}
