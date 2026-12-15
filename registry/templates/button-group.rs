use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub button_group_style {
        slots: {
            base: "{{button-group.ButtonGroup.div1}}",
            text: "{{button-group.ButtonGroupText.div1}}",
            separator: "{{separator.Separator.SeparatorPrimitive1}} {{button-group.ButtonGroupSeparator.Separator1}}",
        },
        variants: {
            orientation: {
                Horizontal => { base: "{{button-group.buttonGroupVariants.orientation.horizontal}}" },
                Vertical => { base: "{{button-group.buttonGroupVariants.orientation.vertical}}" },
            },
        },
        defaults: { orientation: Horizontal },
    }
}

pub use button_group_style::Orientation as ButtonGroupOrientation;
pub struct ButtonGroupBuilder {
    orientation: Option<ButtonGroupOrientation>,
}
pub fn button_group() -> ButtonGroupBuilder {
    ButtonGroupBuilder { orientation: None }
}
impl ButtonGroupBuilder {
    pub fn orientation(mut self, value: ButtonGroupOrientation) -> Self {
        self.orientation = Some(value);
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = button_group_style()
            .orientation(
                self.orientation
                    .unwrap_or(ButtonGroupOrientation::Horizontal),
            )
            .base()
            .classes();
        html::div()
            .attr("role", "group")
            .attr("data-slot", "button-group")
            .attr("data-orientation", self.orientation.map(|o| o.as_str()))
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn button_group_text() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    button_group_text_with_class(None)
}

fn button_group_text_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = button_group_style().text().classes();
    html::div()
        .attr("data-slot", "button-group-text")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

/// Style a label, span, or other caller-owned text root without a wrapper.
pub fn button_group_text_on<E: leptos::html::ElementType, A: leptos::attr::Attribute>(
    root: html::HtmlElement<E, A, ()>,
) -> html::HtmlElement<E, impl leptos::attr::Attribute, ()> {
    root.attr("data-slot", "button-group-text")
        .class(button_group_style().text().classes())
}

pub fn button_group_separator() -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    button_group_separator_with_class(None)
}

fn button_group_separator_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Hr, impl leptos::attr::Attribute, ()> {
    let base = button_group_style().separator().classes();
    html::hr()
        .attr("data-slot", "button-group-separator")
        .attr("role", "separator")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

/// A vertical separator, as used between buttons in a horizontal group.
pub fn button_group_vertical_separator()
-> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    button_group_vertical_separator_with_class(None)
}

fn button_group_vertical_separator_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = button_group_style().separator().classes();
    html::div()
        .attr("data-slot", "button-group-separator")
        .attr("role", "separator")
        .attr("aria-orientation", "vertical")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn ButtonGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] orientation: Option<ButtonGroupOrientation>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = button_group();
    if let Some(orientation) = orientation {
        builder = builder.orientation(orientation);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn ButtonGroupText(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    button_group_text_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ButtonGroupSeparator(
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    button_group_separator_with_class(class)
}

#[leptos::component]
pub fn ButtonGroupVerticalSeparator(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    button_group_vertical_separator_with_class(class).child(children.map(|children| children()))
}
