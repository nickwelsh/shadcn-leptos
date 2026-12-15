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
    trace_with_class(None)
}

fn trace_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = trace_style().base().classes();
    html::div()
        .attr("data-slot", "trace")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn trace_line() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    trace_line_with_class(None)
}

fn trace_line_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = trace_style().line().classes();
    html::span()
        .attr("data-slot", "trace-line")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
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
    trace_title_with_class(None)
}

fn trace_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = trace_style().title().classes();
    html::span()
        .attr("data-slot", "trace-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn trace_description() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    trace_description_with_class(None)
}

fn trace_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = trace_style().description().classes();
    html::span()
        .attr("data-slot", "trace-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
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

pub struct TraceCollapsibleTrigger {}
pub fn trace_collapsible_trigger() -> TraceCollapsibleTrigger {
    TraceCollapsibleTrigger {}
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
    trace_collapsible_content_with_class(None)
}

fn trace_collapsible_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = trace_style().collapsible_content_inner().classes();
    html::div()
        .attr("data-slot", "trace-collapsible-content-inner")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Trace(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    trace_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TraceLine(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    trace_line_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TraceIcon(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    trace_icon().child(children.map(|children| children()))
}

#[leptos::component]
pub fn TraceTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    trace_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TraceDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    trace_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TraceCollapsible(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] expanded: Option<Signal<bool>>,
    #[prop(optional)] on_expanded_change: Option<Callback<bool>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional)] open: Option<bool>,
    trigger: AnyView,
) -> impl IntoView {
    let mut builder = trace_collapsible();
    if let Some(expanded) = expanded {
        builder = builder.expanded(expanded);
    }
    if let Some(on_expanded_change) = on_expanded_change {
        builder = builder.on_expanded_change(move |a| on_expanded_change.run(a));
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(open) = open {
        builder = builder.open(open);
    }
    builder.child((trigger, children.map(|children| children())))
}

#[leptos::component]
pub fn TraceCollapsibleTrigger(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    trace_collapsible_trigger().child(children.map(|children| children()))
}

#[leptos::component]
pub fn TraceCollapsibleContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    trace_collapsible_content_with_class(class).child(children.map(|children| children()))
}
