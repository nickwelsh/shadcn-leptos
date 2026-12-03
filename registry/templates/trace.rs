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
    html::span()
        .attr("data-slot", "trace-icon")
        .attr("aria-hidden", "true")
        .class(trace_style().icon().classes())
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

pub fn trace_collapsible() -> html::HtmlElement<html::Details, impl leptos::attr::Attribute, ()> {
    html::details()
        .attr("data-slot", "trace-collapsible")
        .class(trace_style().collapsible().classes())
}

pub fn trace_collapsible_trigger()
-> html::HtmlElement<html::Summary, impl leptos::attr::Attribute, ()> {
    html::summary()
        .attr("data-slot", "trace-collapsible-trigger")
        .class(trace_style().collapsible_trigger().classes())
}

pub fn trace_collapsible_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()>
{
    html::div()
        .attr("data-slot", "trace-collapsible-content")
        .class(trace_style().collapsible_content().classes())
}
