use leptos::{html, prelude::*, wasm_bindgen::JsCast, web_sys};
use tailwind_variants::tv;

tv! {
    pub input_group_style {
        slots: {
            base: "{{input-group.InputGroup.Group1}}",
            addon: "{{input-group.InputGroupAddon.div1}}",
            button: "{{button.base}}",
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
            variant: {
                Default => { button: "{{button.variant.default}}" },
                Outline => { button: "{{button.variant.outline}}" },
                Secondary => { button: "{{button.variant.secondary}}" },
                Ghost => { button: "{{button.variant.ghost}}" },
                Destructive => { button: "{{button.variant.destructive}}" },
                Link => { button: "{{button.variant.link}}" },
            },
            size: {
                Xs => { button: "{{button.size.default}} {{input-group.InputGroupButton.Button1}} {{input-group.inputGroupButtonVariants.size.xs}}" },
                Sm => { button: "{{button.size.default}} {{input-group.InputGroupButton.Button1}} {{input-group.inputGroupButtonVariants.size.sm}}" },
                IconXs => { button: "{{button.size.default}} {{input-group.InputGroupButton.Button1}} {{input-group.inputGroupButtonVariants.size.icon-xs}}" },
                IconSm => { button: "{{button.size.default}} {{input-group.InputGroupButton.Button1}} {{input-group.inputGroupButtonVariants.size.icon-sm}}" },
            },
        },
        defaults: { align: InlineStart, variant: Ghost, size: Xs },
    }
}

pub fn input_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    input_group_with_class(None)
}

fn input_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = input_group_style().base().classes();
    html::div()
        .attr("role", "group")
        .attr("data-slot", "input-group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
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
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = input_group_style().align(self.align).addon().classes();
        html::div()
            .attr("role", "group")
            .attr("data-slot", "input-group-addon")
            .attr("data-align", self.align.as_str())
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
            .on(leptos::ev::click, |event| {
                let target = event_target::<web_sys::Element>(&event);
                if target.closest("button").ok().flatten().is_some() {
                    return;
                }
                if let Some(input) = target
                    .closest("[data-slot=input-group-addon]")
                    .ok()
                    .flatten()
                    .and_then(|addon| addon.parent_element())
                    .and_then(|group| group.query_selector("input").ok().flatten())
                    .and_then(|input| input.dyn_into::<web_sys::HtmlInputElement>().ok())
                {
                    let _ = input.focus();
                }
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub use input_group_style::Size as InputGroupButtonSize;
pub use input_group_style::Variant as InputGroupButtonVariant;
pub struct InputGroupButtonBuilder {
    size: InputGroupButtonSize,
    variant: InputGroupButtonVariant,
}
pub fn input_group_button() -> InputGroupButtonBuilder {
    InputGroupButtonBuilder {
        size: InputGroupButtonSize::Xs,
        variant: InputGroupButtonVariant::Ghost,
    }
}
impl InputGroupButtonBuilder {
    pub fn variant(mut self, value: InputGroupButtonVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn size(mut self, value: InputGroupButtonSize) -> Self {
        self.size = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Button, impl leptos::attr::Attribute, ()> {
        let base = input_group_style()
            .variant(self.variant)
            .size(self.size)
            .button()
            .classes();
        html::button()
            .attr("data-slot", "button")
            .attr("data-variant", self.variant.as_str())
            .attr("type", "button")
            .attr("data-size", self.size.as_str())
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(child)
    }
}

pub fn input_group_text() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    input_group_text_with_class(None)
}

fn input_group_text_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = input_group_style().text().classes();
    html::span().class(move || match class {
        Some(class) => tailwind_variants::cn!(&base, class.get()),
        None => base.clone(),
    })
}

pub fn input_group_input() -> html::HtmlElement<html::Input, impl leptos::attr::Attribute, ()> {
    input_group_input_with_class(None)
}

fn input_group_input_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Input, impl leptos::attr::Attribute, ()> {
    let base = input_group_style().input().classes();
    html::input()
        .attr("data-slot", "input-group-control")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn input_group_textarea() -> html::HtmlElement<html::Textarea, impl leptos::attr::Attribute, ()>
{
    input_group_textarea_with_class(None)
}

fn input_group_textarea_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Textarea, impl leptos::attr::Attribute, ()> {
    let base = input_group_style().textarea().classes();
    html::textarea()
        .attr("data-slot", "input-group-control")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn InputGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    input_group_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn InputGroupAddon(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] align: Option<InputGroupAddonAlign>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = input_group_addon();
    if let Some(align) = align {
        builder = builder.align(align);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn InputGroupButton(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<InputGroupButtonVariant>,
    #[prop(optional)] size: Option<InputGroupButtonSize>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = input_group_button();
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn InputGroupText(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    input_group_text_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn InputGroupInput(#[prop(optional, into)] class: Option<Signal<String>>) -> impl IntoView {
    input_group_input_with_class(class)
}

#[leptos::component]
pub fn InputGroupTextarea(#[prop(optional, into)] class: Option<Signal<String>>) -> impl IntoView {
    input_group_textarea_with_class(class)
}
