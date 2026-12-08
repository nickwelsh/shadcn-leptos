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
    html::fieldset()
        .attr("data-slot", "field-set")
        .class(field_style().set().classes())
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
        html::legend()
            .attr("data-slot", "field-legend")
            .attr("data-variant", self.variant.as_str())
            .class(field_style().variant(self.variant).legend().classes())
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn field_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "field-group")
        .class(field_style().group().classes())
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
        html::div()
            .attr("role", "group")
            .attr("data-slot", "field")
            .attr("data-orientation", self.orientation.as_str())
            .class(field_style().orientation(self.orientation).base().classes())
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn field_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "field-content")
        .class(field_style().content().classes())
}

pub fn field_label() -> html::HtmlElement<html::Label, impl leptos::attr::Attribute, ()> {
    html::label()
        .attr("data-slot", "field-label")
        .class(field_style().label().classes())
}

pub fn field_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "field-label")
        .class(field_style().title().classes())
}

pub fn field_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    html::p()
        .attr("data-slot", "field-description")
        .class(field_style().description().classes())
}

pub fn field_separator() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "field-separator")
        .class(field_style().separator().classes())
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
    html::div()
        .attr("role", "alert")
        .attr("data-slot", "field-error")
        .class(field_style().error().classes())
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
