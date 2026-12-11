use super::{
    collapsible::{DisclosureBuilder, auto_disclosure},
    icons::{TRACE_EXPAND, icon},
};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub trace_style {
        slots: {
            base: "{{trace.Trace.div1}}",
            line: "{{trace.TraceLine.span1}}",
            icon: "{{trace.TraceIcon.span1}}",
            title: "{{trace.TraceTitle.span1}}",
            description: "{{trace.TraceDescription.span1}}",
            collapsible: "{{trace.TraceCollapsible.Collapsible1}}",
            collapsible_trigger: "{{trace.TraceCollapsibleTrigger.ButtonPrimitive1}}",
            collapsible_content: "{{trace.TraceCollapsibleContent.CollapsibleContent1}}",
            collapsible_content_inner: "{{trace.TraceCollapsibleContent.div1}}",
        },
    }
}

pub fn trace() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "trace")
        .class(trace_style().base().classes())
}

pub fn trace_line() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    html::span()
        .attr("data-slot", "trace-line")
        .class(trace_style().line().classes())
}

pub fn trace_icon() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    trace_icon_with_class("")
}

fn trace_icon_with_class(
    class: &'static str,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    html::span()
        .attr("data-slot", "trace-icon")
        .attr("aria-hidden", "true")
        .class(trace_style().icon().class(class).classes())
}

pub fn trace_title() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    html::span()
        .attr("data-slot", "trace-title")
        .class(trace_style().title().classes())
}

pub fn trace_description() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    html::span()
        .attr("data-slot", "trace-description")
        .class(trace_style().description().classes())
}

pub struct TraceCollapsibleBuilder(DisclosureBuilder);
pub fn trace_collapsible() -> TraceCollapsibleBuilder {
    TraceCollapsibleBuilder(auto_disclosure())
}

impl TraceCollapsibleBuilder {
    pub fn expanded(self, value: impl Into<Signal<bool>>) -> Self {
        Self(self.0.expanded(value))
    }
    pub fn on_expanded_change(self, change: impl Fn(bool) + Send + Sync + 'static) -> Self {
        Self(self.0.on_expanded_change(change))
    }
    pub fn disabled(self, value: impl Into<Signal<bool>>) -> Self {
        Self(self.0.disabled(value))
    }
    pub fn open(self, open: bool) -> Self {
        Self(self.0.default_expanded(open))
    }
    pub fn child(self, (trigger, content): (impl IntoView, impl IntoView)) -> impl IntoView {
        let styles = trace_style();
        self.0.styled_parts(
            trigger,
            content,
            [
                ("trace-collapsible", styles.collapsible().classes()),
                (
                    "trace-collapsible-trigger",
                    styles.collapsible_trigger().classes(),
                ),
                (
                    "trace-collapsible-content",
                    styles.collapsible_content().classes(),
                ),
            ],
        )
    }
}

pub struct TraceCollapsibleTrigger;
pub fn trace_collapsible_trigger() -> TraceCollapsibleTrigger {
    TraceCollapsibleTrigger
}
impl TraceCollapsibleTrigger {
    pub fn child(self, child: impl IntoView) -> impl IntoView {
        (
            child,
            trace_icon_with_class(
                "transition-transform group-aria-expanded/trace-collapsible-trigger:rotate-90",
            )
            .child(icon(TRACE_EXPAND, String::new())),
        )
    }
}

pub fn trace_collapsible_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()>
{
    html::div()
        .attr("data-slot", "trace-collapsible-content-inner")
        .class(trace_style().collapsible_content_inner().classes())
}
