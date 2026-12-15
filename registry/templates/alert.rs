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
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = alert_style().variant(self.variant).base().classes();
        html::div()
            .attr("data-slot", "alert")
            .attr("role", "alert")
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn alert_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    alert_title_with_class(None)
}

fn alert_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = alert_style().title().classes();
    html::div()
        .attr("data-slot", "alert-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn alert_description() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    alert_description_with_class(None)
}

fn alert_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = alert_style().description().classes();
    html::div()
        .attr("data-slot", "alert-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn alert_action() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    alert_action_with_class(None)
}

fn alert_action_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = alert_style().action().classes();
    html::div()
        .attr("data-slot", "alert-action")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Alert(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<AlertVariant>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = alert();
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    alert_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    alert_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AlertAction(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    alert_action_with_class(class).child(children.map(|children| children()))
}
