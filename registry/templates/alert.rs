use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub alert_style {
        slots: {
            base: "{{alert.Alert.div1}}",
            title: "{{alert.AlertTitle.div1}}",
            description: "{{alert.AlertDescription.div1}}",
            action: "{{alert.AlertAction.div1}}",
        },
        variants: {
            variant: {
                Default => { base: "{{alert.alertVariants.variant.default}}" },
                Destructive => { base: "{{alert.alertVariants.variant.destructive}}" },
            },
        },
        defaults: { variant: Default },
    }
}

pub use alert_style::Variant as AlertVariant;
pub struct AlertBuilder {
    variant: AlertVariant,
}
pub fn alert() -> AlertBuilder {
    AlertBuilder {
        variant: AlertVariant::Default,
    }
}
impl AlertBuilder {
    pub fn variant(mut self, value: AlertVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        html::div()
            .attr("data-slot", "alert")
            .attr("role", "alert")
            .attr("data-variant", self.variant.as_str())
            .class(alert_style().variant(self.variant).base().classes())
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn alert_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "alert-title")
        .class(alert_style().title().classes())
}

pub fn alert_description() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "alert-description")
        .class(alert_style().description().classes())
}

pub fn alert_action() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "alert-action")
        .class(alert_style().action().classes())
}
