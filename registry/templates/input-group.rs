use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub input_group_style {
        slots: {
            base: "{{input-group.InputGroup.Group1}}",
            addon: "{{input-group.InputGroupAddon.div1}}",
            button: "{{button.base}} {{button.variant.ghost}} {{input-group.InputGroupButton.Button1}}",
            text: "{{input-group.InputGroupText.span1}}",
            input: "{{input.Input.InputPrimitive1}} {{input-group.InputGroupInput.Input1}}",
            textarea: "{{textarea.Textarea.TextareaPrimitive1}} {{input-group.InputGroupTextarea.Textarea1}}",
        },
        variants: {
            align: {
                InlineStart => { addon: "{{input-group.inputGroupAddonVariants.align.inline-start}}" },
                InlineEnd => { addon: "{{input-group.inputGroupAddonVariants.align.inline-end}}" },
                BlockStart => { addon: "{{input-group.inputGroupAddonVariants.align.block-start}}" },
                BlockEnd => { addon: "{{input-group.inputGroupAddonVariants.align.block-end}}" },
            },
            size: {
                Xs => { button: "{{input-group.inputGroupButtonVariants.size.xs}}" },
                Sm => { button: "{{input-group.inputGroupButtonVariants.size.sm}}" },
                IconXs => { button: "{{input-group.inputGroupButtonVariants.size.icon-xs}}" },
                IconSm => { button: "{{input-group.inputGroupButtonVariants.size.icon-sm}}" },
            },
        },
        defaults: { align: InlineStart, size: Xs },
    }
}

pub fn input_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("data-slot", "input-group")
        .class(input_group_style().base().classes())
}

pub use input_group_style::Align as InputGroupAddonAlign;
pub struct InputGroupAddonBuilder {
    align: InputGroupAddonAlign,
}
pub fn input_group_addon() -> InputGroupAddonBuilder {
    InputGroupAddonBuilder {
        align: InputGroupAddonAlign::InlineStart,
    }
}
impl InputGroupAddonBuilder {
    pub fn align(mut self, value: InputGroupAddonAlign) -> Self {
        self.align = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        html::div()
            .attr("role", "group")
            .attr("data-slot", "input-group-addon")
            .attr("data-align", self.align.as_str())
            .class(input_group_style().align(self.align).addon().classes())
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub use input_group_style::Size as InputGroupButtonSize;
pub struct InputGroupButtonBuilder {
    size: InputGroupButtonSize,
}
pub fn input_group_button() -> InputGroupButtonBuilder {
    InputGroupButtonBuilder {
        size: InputGroupButtonSize::Xs,
    }
}
impl InputGroupButtonBuilder {
    pub fn size(mut self, value: InputGroupButtonSize) -> Self {
        self.size = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
        html::button()
            .attr("data-slot", "input-group-button")
            .attr("type", "button")
            .attr("data-size", self.size.as_str())
            .class(input_group_style().size(self.size).button().classes())
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn input_group_text() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    html::span()
        .attr("data-slot", "input-group-text")
        .class(input_group_style().text().classes())
}

pub fn input_group_input() -> html::HtmlElement<html::Input, impl leptos::attr::Attribute, ()> {
    html::input()
        .attr("data-slot", "input-group-control")
        .class(input_group_style().input().classes())
}

pub fn input_group_textarea() -> html::HtmlElement<html::Textarea, impl leptos::attr::Attribute, ()>
{
    html::textarea()
        .attr("data-slot", "input-group-control")
        .class(input_group_style().textarea().classes())
}
