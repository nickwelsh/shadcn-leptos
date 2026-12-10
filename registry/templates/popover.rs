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
    html::div()
        .attr("data-slot", "popover-header")
        .class(popover_style().header().classes())
}

pub fn popover_title() -> html::HtmlElement<html::H3, impl leptos::attr::Attribute, ()> {
    html::h3()
        .attr("data-slot", "popover-title")
        .class(popover_style().title().classes())
}

pub fn popover_description() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "popover-description")
        .class(popover_style().description().classes())
}

pub use leptos_aria_overlay::PopoverPlacement;
pub struct PopoverBuilder {
    label: String,
    placement: PopoverPlacement,
    open: Option<RwSignal<bool>>,
    trigger: Option<Children>,
}
pub fn popover(label: impl Into<String>) -> PopoverBuilder {
    PopoverBuilder {
        label: label.into(),
        placement: PopoverPlacement::Bottom,
        open: None,
        trigger: None,
    }
}
impl PopoverBuilder {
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
        leptos_aria_overlay::use_popup_focus(root, anchor, open.into(), "[role=dialog]");
        leptos_aria_overlay::use_overlay_dismiss(
            root,
            open.into(),
            Box::new(move || open.set(false)),
        );
        let trigger = self
            .trigger
            .map(|f| f())
            .unwrap_or_else(|| self.label.clone().into_any());
        let trigger = html::button()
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
            .child(trigger);
        let panel = html::div()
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
            .class(popover_style().base().classes())
            .child(child);
        html::div()
            .node_ref(root)
            .class(popover_style().group().classes())
            .child((trigger, panel))
    }
}
