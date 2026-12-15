use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub popover_style {
        slots: {
            base: "{{popover.Popover.PopoverPrimitive1}} fixed [position-anchor:--popover-trigger] [position-try-fallbacks:flip-block] data-[placement=bottom]:top-[round(down,anchor(bottom),1px)] data-[placement=top]:bottom-[round(down,anchor(top),1px)] left-[anchor(center)] right-[anchor(center)] justify-self-center mx-[12px] my-1",
            trigger: "{{popover.PopoverTrigger.DialogTrigger1}} {{button.base}} {{button.variant.outline}} {{button.size.default}}",
            header: "{{popover.PopoverHeader.div1}}",
            title: "{{popover.PopoverTitle.Heading1}}",
            description: "{{popover.PopoverDescription.div1}}",
            group: "contents [anchor-scope:--popover-trigger]",
        },
    }
}

pub fn popover_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    popover_header_with_class(None)
}

fn popover_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = popover_style().header().classes();
    html::div()
        .attr("data-slot", "popover-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn popover_title() -> html::HtmlElement<html::H3, impl leptos::attr::Attribute, ()> {
    popover_title_with_class(None)
}

fn popover_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::H3, impl leptos::attr::Attribute, ()> {
    let base = popover_style().title().classes();
    html::h3()
        .attr("data-slot", "popover-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn popover_description() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    popover_description_with_class(None)
}

fn popover_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = popover_style().description().classes();
    html::div()
        .attr("data-slot", "popover-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub use leptos_aria_overlay::PopoverPlacement;
pub struct PopoverBuilder {
    label: String,
    placement: PopoverPlacement,
    open: Option<RwSignal<bool>>,
    trigger: Option<Children>,
    position: Option<super::preview_portal::PopupPlacement>,
    portal_target: Option<String>,
    custom_trigger: bool,
    anchor: Option<String>,
    content_class: String,
}
pub fn popover(label: impl Into<String>) -> PopoverBuilder {
    PopoverBuilder {
        label: label.into(),
        placement: PopoverPlacement::Bottom,
        open: None,
        trigger: None,
        position: None,
        portal_target: None,
        custom_trigger: false,
        anchor: None,
        content_class: String::new(),
    }
}
impl PopoverBuilder {
    pub fn content_class(mut self, class: impl Into<String>) -> Self {
        self.content_class = class.into();
        self
    }
    pub fn anchor(mut self, selector: impl Into<String>) -> Self {
        self.anchor = Some(selector.into());
        self
    }
    /// Replace the button itself, rather than only its contents. The supplied
    /// element must provide keyboard button semantics (for example a button).
    pub fn custom_trigger(mut self, child: impl IntoView + 'static) -> Self {
        self.trigger = Some(Children::to_children(move || child));
        self.custom_trigger = true;
        self
    }
    pub fn position(mut self, placement: super::preview_portal::PopupPlacement) -> Self {
        self.position = Some(placement);
        self
    }
    pub fn portal_target(mut self, selector: impl Into<String>) -> Self {
        self.portal_target = Some(selector.into());
        self
    }
    pub fn placement(mut self, placement: PopoverPlacement) -> Self {
        self.placement = placement;
        self
    }
    pub fn open(mut self, open: RwSignal<bool>) -> Self {
        self.open = Some(open);
        self
    }
    pub fn trigger(mut self, child: impl IntoView + 'static) -> Self {
        self.trigger = Some(Children::to_children(move || child));
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let open = self.open.unwrap_or_else(|| RwSignal::new(false));
        let anchor = NodeRef::<html::Button>::new();
        let root = NodeRef::<html::Div>::new();
        let panel_ref = NodeRef::<html::Div>::new();
        leptos_aria_overlay::use_popup_focus(root, anchor, open.into(), "[role=dialog]");
        super::preview_portal::preview_portal_with_anchor(
            root,
            panel_ref,
            open,
            move || open.set(false),
            Some(
                self.position
                    .unwrap_or(super::preview_portal::PopupPlacement {
                        side: match self.placement {
                            PopoverPlacement::Top => super::preview_portal::PopupSide::Top,
                            PopoverPlacement::Bottom => super::preview_portal::PopupSide::Bottom,
                        },
                        side_offset: if {{intent_ui}} { 8.0 } else { 4.0 },
                        ..Default::default()
                    }),
            ),
            self.portal_target,
            self.anchor,
        );
        let trigger = self
            .trigger
            .map(|f| f())
            .unwrap_or_else(|| self.label.clone().into_any());
        let trigger = if self.custom_trigger {
            trigger
                .add_any_attr(leptos::attr::aria_haspopup("dialog"))
                .add_any_attr(leptos::attr::aria_expanded(move || open.get().to_string()))
                .add_any_attr(leptos::ev::on(leptos::ev::click, move |_| {
                    open.update(|v| *v = !*v)
                }))
                .into_any()
        } else {
            html::button()
                .node_ref(anchor)
                .attr("type", "button")
                .attr("aria-haspopup", "dialog")
                .attr("data-slot", "button")
                .attr("data-variant", "outline")
                .attr("data-size", "default")
                .style("anchor-name: --popover-trigger")
                .attr("aria-expanded", move || open.get().to_string())
                .class(popover_style().trigger().classes())
                .on(leptos::ev::click, move |_| open.update(|v| *v = !*v))
                .child(trigger)
                .into_any()
        };
        // RAC makes the trigger inert while its modal popover is open. Merely
        // disabling pointer events leaves a stationary :hover active in WebKit.
        let trigger = trigger
            .add_any_attr(leptos::attr::custom::custom_attribute("inert", move || {
                open.get().then_some("")
            }));
        let panel = html::div()
            .node_ref(panel_ref)
            .attr("role", "dialog")
            .attr("aria-label", self.label)
            .attr("tabindex", "-1")
            .attr("data-slot", "popover-content")
            .attr(
                "data-placement",
                match self.placement {
                    PopoverPlacement::Top => "top",
                    PopoverPlacement::Bottom => "bottom",
                },
            )
            .hidden(move || !open.get())
            .class(popover_style().base().class(self.content_class).classes())
            .child(child);
        html::div()
            .node_ref(root)
            .class(popover_style().group().classes())
            .child((trigger, panel))
    }
}

#[leptos::component]
pub fn PopoverHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    popover_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn PopoverTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    popover_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn PopoverDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    popover_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Popover(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] label: String,
    #[prop(optional, into)] content_class: Option<String>,
    #[prop(optional, into)] anchor: Option<String>,
    #[prop(optional)] custom_trigger: Option<AnyView>,
    #[prop(optional)] position: Option<super::preview_portal::PopupPlacement>,
    #[prop(optional, into)] portal_target: Option<String>,
    #[prop(optional)] placement: Option<PopoverPlacement>,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(optional)] trigger: Option<AnyView>,
) -> impl IntoView {
    let mut builder = popover(label);
    if let Some(content_class) = content_class {
        builder = builder.content_class(content_class);
    }
    if let Some(anchor) = anchor {
        builder = builder.anchor(anchor);
    }
    if let Some(custom_trigger) = custom_trigger {
        builder = builder.custom_trigger(custom_trigger);
    }
    if let Some(position) = position {
        builder = builder.position(position);
    }
    if let Some(portal_target) = portal_target {
        builder = builder.portal_target(portal_target);
    }
    if let Some(placement) = placement {
        builder = builder.placement(placement);
    }
    if let Some(open) = open {
        builder = builder.open(open);
    }
    if let Some(trigger) = trigger {
        builder = builder.trigger(trigger);
    }
    builder.child(children.map(|children| children()))
}
