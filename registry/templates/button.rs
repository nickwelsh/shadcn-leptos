use leptos::{attr::custom::custom_attribute, prelude::*};
pub use leptos_aria_button::ButtonType;
use leptos_aria_button::{
    BoxedPressEventCallback, Button as AriaButton, ButtonProps as AriaButtonProps,
};
pub use leptos_aria_interactions::PressEvent;
use tailwind_variants::tv;

tv! {
    pub button_style {
        slots: { base: "{{button.base}}" },
        variants: {
            variant: {
                Default => "{{button.variant.default}}",
                Outline => "{{button.variant.outline}}",
                Secondary => "{{button.variant.secondary}}",
                Ghost => "{{button.variant.ghost}}",
                Destructive => "{{button.variant.destructive}}",
                Link => "{{button.variant.link}}",
            },
            size: {
                Default => "{{button.size.default}}",
                Xs => "{{button.size.xs}}",
                Sm => "{{button.size.sm}}",
                Lg => "{{button.size.lg}}",
                Icon => "{{button.size.icon}}",
                IconXs => "{{button.size.icon-xs}}",
                IconSm => "{{button.size.icon-sm}}",
                IconLg => "{{button.size.icon-lg}}",
            },
        },
        defaults: { variant: Default, size: Default },
    }
}

pub use button_style::{Size as ButtonSize, Variant as ButtonVariant};

/// Start a Button. Supply its content with `.child(...)` after configuring it.
pub fn button() -> ButtonProps {
    ButtonProps::builder()
        .children(Children::to_children(|| ()))
        .build()
}

impl ButtonProps {
    /// Render navigation as a native anchor, retaining the button recipe.
    pub fn href(
        self,
        href: impl Into<String>,
    ) -> leptos::html::HtmlElement<leptos::html::A, impl leptos::attr::Attribute, ()> {
        let styles = button_style().variant(self.variant).size(self.size);
        let class = self.class;
        let disabled = self.disabled;
        let href = href.into();
        leptos::html::a()
            .attr("href", move || (!disabled.get()).then(|| href.clone()))
            .attr("aria-disabled", move || disabled.get().then_some("true"))
            .attr("data-slot", "button")
            .attr("data-variant", self.variant.as_str())
            .attr("data-size", self.size.as_str())
            .class(move || styles.base().class(class.get()).classes())
    }
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }

    pub fn class(mut self, class: impl Into<Signal<String>>) -> Self {
        self.class = class.into();
        self
    }

    pub fn kind(mut self, kind: ButtonType) -> Self {
        self.kind = kind;
        self
    }

    pub fn on_press(mut self, handler: impl Fn(&PressEvent) + 'static) -> Self {
        self.on_press = Some(Box::new(handler));
        self
    }

    /// Finish the view with text, an element, a reactive closure, or a tuple of children.
    pub fn child(mut self, child: impl IntoView + 'static) -> impl IntoView {
        self.children = Children::to_children(move || child);
        Button(self)
    }
}

#[component]
pub fn Button(
    children: Children,
    #[prop(default = ButtonVariant::Default)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Default)] size: ButtonSize,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: Signal<String>,
    #[prop(optional)] on_press: Option<BoxedPressEventCallback>,
    #[prop(optional)] kind: ButtonType,
) -> impl IntoView {
    let styles = button_style().variant(variant).size(size);
    let props = AriaButtonProps::builder()
        .children(children)
        .r#type(kind)
        .is_disabled(disabled)
        .class(Signal::derive(move || {
            styles.base().class(class.get()).classes()
        }))
        .build();
    AriaButton(AriaButtonProps { on_press, ..props })
        // The press primitive focuses programmatically before the browser's
        // default mousedown. Keep keyboard rings off pointer-initiated focus.
        .add_any_attr(leptos::ev::on(
            leptos::ev::capture(leptos::ev::pointerdown),
            |event| {
                use leptos::{
                    wasm_bindgen::JsCast,
                    web_sys::{FocusOptions, HtmlElement},
                };
                if event.button() == 0 && event.pointer_type() != "touch" {
                    if let Some(button) = event
                        .current_target()
                        .and_then(|t| t.dyn_into::<HtmlElement>().ok())
                    {
                        let options = FocusOptions::new();
                        options.set_prevent_scroll(true);
                        options.set_focus_visible(false);
                        let _ = button.focus_with_options(&options);
                    }
                }
            },
        ))
        .add_any_attr(custom_attribute("data-slot", "button"))
        .add_any_attr(custom_attribute("data-variant", variant.as_str()))
        .add_any_attr(custom_attribute("data-size", size.as_str()))
}
