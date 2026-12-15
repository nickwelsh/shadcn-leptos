use leptos::{either::Either, html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub field_style {
        slots: {
            set: "{{field.FieldSet.fieldset1}}",
            legend: "{{field.FieldLegend.legend1}}",
            group: "{{field.FieldGroup.div1}}",
            base: "{{field.Field.div1}}",
            content: "{{field.FieldContent.div1}}",
            label: "{{label.Label.LabelPrimitive1}} {{field.FieldLabel.Label1}}",
            title: "{{field.FieldTitle.div1}}",
            description: "{{field.FieldDescription.p1}}",
            separator: "{{field.FieldSeparator.div1}}",
            separator_line: "{{separator.Separator.SeparatorPrimitive1}} absolute inset-0 top-1/2",
            separator_content: "relative mx-auto block w-fit bg-background px-2 text-muted-foreground",
            error: "{{field.FieldError.div1}}",
        },
        variants: {
            variant: {
                Legend => { legend: "" },
                Label => { legend: "" },
            },
            orientation: {
                Vertical => { base: "{{field.fieldVariants.orientation.vertical}}" },
                Horizontal => { base: "{{field.fieldVariants.orientation.horizontal}}" },
                Responsive => { base: "{{field.fieldVariants.orientation.responsive}}" },
            },
        },
        defaults: { variant: Legend, orientation: Vertical },
    }
}

pub fn field_set() -> html::HtmlElement<html::Fieldset, impl leptos::attr::Attribute, ()> {
    field_set_with_class(None)
}

fn field_set_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Fieldset, impl leptos::attr::Attribute, ()> {
    let base = field_style().set().classes();
    html::fieldset()
        .attr("data-slot", "field-set")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub use field_style::Variant as FieldLegendVariant;
pub struct FieldLegendBuilder {
    variant: FieldLegendVariant,
}
pub fn field_legend() -> FieldLegendBuilder {
    FieldLegendBuilder {
        variant: FieldLegendVariant::Legend,
    }
}
impl FieldLegendBuilder {
    pub fn variant(mut self, value: FieldLegendVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Legend, impl leptos::attr::Attribute, ()> {
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Legend, impl leptos::attr::Attribute, ()> {
        let base = field_style().variant(self.variant).legend().classes();
        html::legend()
            .attr("data-slot", "field-legend")
            .attr("data-variant", self.variant.as_str())
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn field_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    field_group_with_class(None)
}

fn field_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = field_style().group().classes();
    html::div()
        .attr("data-slot", "field-group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub use field_style::Orientation as FieldOrientation;
pub struct FieldBuilder {
    orientation: FieldOrientation,
}
pub fn field() -> FieldBuilder {
    FieldBuilder {
        orientation: FieldOrientation::Vertical,
    }
}
impl FieldBuilder {
    pub fn orientation(mut self, value: FieldOrientation) -> Self {
        self.orientation = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = field_style().orientation(self.orientation).base().classes();
        html::div()
            .attr("role", "group")
            .attr("data-slot", "field")
            .attr("data-orientation", self.orientation.as_str())
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn field_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    field_content_with_class(None)
}

fn field_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = field_style().content().classes();
    html::div()
        .attr("data-slot", "field-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn field_label() -> html::HtmlElement<html::Label, impl leptos::attr::Attribute, ()> {
    field_label_with_class(None)
}

fn field_label_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Label, impl leptos::attr::Attribute, ()> {
    let base = field_style().label().classes();
    html::label()
        .attr("data-slot", "field-label")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn field_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    field_title_with_class(None)
}

fn field_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = field_style().title().classes();
    html::div()
        .attr("data-slot", "field-label")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn field_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    field_description_with_class(None)
}

fn field_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    let base = field_style().description().classes();
    html::p()
        .attr("data-slot", "field-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn field_separator() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    field_separator_with_class(None)
}

fn field_separator_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = field_style().separator().classes();
    html::div()
        .attr("data-slot", "field-separator")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

/// The complete separator with its rule and optional centered label.
pub fn field_separator_with_content(content: Option<impl IntoView>) -> impl IntoView {
    let styles = field_style();
    field_separator()
        .attr("data-content", if content.is_some() { "true" } else { "false" })
        .child((
            html::hr()
                .attr("data-slot", "separator")
                .attr("role", "separator")
                .class(styles.separator_line().classes()),
            content.map(|child| {
                html::span()
                    .attr("data-slot", "field-separator-content")
                    .class(styles.separator_content().classes())
                    .child(child)
            }),
        ))
}

pub fn field_error() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    field_error_with_class(None)
}

fn field_error_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = field_style().error().classes();
    html::div()
        .attr("role", "alert")
        .attr("data-slot", "field-error")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn field_errors(errors: impl IntoIterator<Item = String>) -> impl IntoView {
    let mut unique = Vec::new();
    for message in errors {
        if !unique.contains(&message) {
            unique.push(message);
        }
    }
    let content = match unique.len() {
        0 | 1 => unique.pop().filter(|s| !s.is_empty()).map(Either::Left),
        _ => {
            let items = unique
                .into_iter()
                .filter(|s| !s.is_empty())
                .map(|s| html::li().child(s))
                .collect_view();
            Some(Either::Right(
                html::ul().class("ml-4 flex list-disc flex-col gap-1").child(items),
            ))
        }
    };
    content.map(|content| field_error().child(content))
}

#[leptos::component]
pub fn FieldSet(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    field_set_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn FieldLegend(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<FieldLegendVariant>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = field_legend();
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn FieldGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    field_group_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Field(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] orientation: Option<FieldOrientation>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = field();
    if let Some(orientation) = orientation {
        builder = builder.orientation(orientation);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn FieldContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    field_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn FieldLabel(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    field_label_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn FieldTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    field_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn FieldDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    field_description_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn FieldSeparator(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    field_separator_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn FieldSeparatorWithContent(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    field_separator_with_content(children.map(|children| children()))
}

#[leptos::component]
pub fn FieldError(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    field_error_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn FieldErrors(errors: Vec<String>) -> impl IntoView {
    field_errors(errors)
}
