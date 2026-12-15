use super::icons::CODE_BLOCK_COPIED;
use super::icons::CODE_BLOCK_COPY;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub code_block_style {
        slots: {
            base: "{{code-block.CodeBlock.div1}}",
            header: "{{code-block.CodeBlockHeader.div1}}",
            title: "{{code-block.CodeBlockTitle.div1}}",
            actions: "{{code-block.CodeBlockActions.div1}}",
            content: "{{code-block.CodeBlockContent.pre1}}",
            line: "{{code-block.CodeBlockLine.span1}}",
            footer: "{{code-block.CodeBlockFooter.div1}}",
            copy: "{{code-block.CodeBlockCopyButton.Button1}} {{button.base}} {{button.size.icon-xs}} {{button.variant.ghost}}",
            copy_status: "sr-only",
        },
        variants: {
            variant: {
                Default => { base: "{{code-block.codeBlockVariants.variant.default}}" },
                Destructive => { base: "{{code-block.codeBlockVariants.variant.destructive}}" },
            },
            size: {
                Default => { base: "" },
                Sm => { base: "" },
            },
            line_variant: {
                Default => { line: "{{code-block.codeBlockLineVariants.variant.default}}" },
                Added => { line: "{{code-block.codeBlockLineVariants.variant.added}}" },
                Removed => { line: "{{code-block.codeBlockLineVariants.variant.removed}}" },
                Highlighted => { line: "{{code-block.codeBlockLineVariants.variant.highlighted}}" },
            },
        },
        defaults: { variant: Default, size: Default, line_variant: Default },
    }
}

pub use code_block_style::Size as CodeBlockSize;
pub use code_block_style::Variant as CodeBlockVariant;
pub struct CodeBlockBuilder {
    variant: CodeBlockVariant,
    size: CodeBlockSize,
}
pub fn code_block() -> CodeBlockBuilder {
    CodeBlockBuilder {
        variant: CodeBlockVariant::Default,
        size: CodeBlockSize::Default,
    }
}
impl CodeBlockBuilder {
    pub fn variant(mut self, value: CodeBlockVariant) -> Self {
        self.variant = value;
        self
    }
    pub fn size(mut self, value: CodeBlockSize) -> Self {
        self.size = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
        let base = code_block_style()
            .variant(self.variant)
            .size(self.size)
            .base()
            .classes();
        html::div()
            .attr("data-slot", "code-block")
            .attr("data-variant", self.variant.as_str())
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

pub fn code_block_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    code_block_header_with_class(None)
}

fn code_block_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = code_block_style().header().classes();
    html::div()
        .attr("data-slot", "code-block-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn code_block_title() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    code_block_title_with_class(None)
}

fn code_block_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = code_block_style().title().classes();
    html::div()
        .attr("data-slot", "code-block-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn code_block_actions() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    code_block_actions_with_class(None)
}

fn code_block_actions_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = code_block_style().actions().classes();
    html::div()
        .attr("data-slot", "code-block-actions")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn code_block_content() -> html::HtmlElement<html::Pre, impl leptos::attr::Attribute, ()> {
    code_block_content_with_class(None)
}

fn code_block_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Pre, impl leptos::attr::Attribute, ()> {
    let base = code_block_style().content().classes();
    html::pre()
        .attr("data-slot", "code-block-content")
        .attr("dir", "ltr")
        .attr("tabindex", "0")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

/// Configurable content; the original `code_block_content()` remains available
/// for callers composing an existing preformatted view themselves.
pub fn code_block_content_options() -> CodeBlockContentBuilder {
    CodeBlockContentBuilder {
        wrap: false,
        line_numbers: false,
        start_line: 1,
    }
}

pub struct CodeBlockContentBuilder {
    wrap: bool,
    line_numbers: bool,
    start_line: i32,
}
impl CodeBlockContentBuilder {
    pub fn wrap(mut self, value: bool) -> Self {
        self.wrap = value;
        self
    }
    pub fn line_numbers(mut self, value: bool) -> Self {
        self.line_numbers = value;
        self
    }
    pub fn start_line(mut self, value: i32) -> Self {
        self.start_line = value;
        self
    }

    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        code_block_content()
            .attr("data-wrap", self.wrap.then_some("true"))
            .attr("data-numbered", self.line_numbers.then_some("true"))
            .style(("counter-reset", format!("line {}", i64::from(self.start_line) - 1)))
            .child(html::code().attr("data-slot", "code-block-code")
                .class("grid min-h-lh min-w-max content-start in-data-numbered:grid-cols-[auto_1fr] in-data-wrap:min-w-0")
                .child(child))
    }

    /// Split numbered strings like upstream: remove exactly one trailing newline
    /// and retain interior empty lines (including their selectable newline).
    pub fn text(self, text: impl Into<String>) -> impl IntoView {
        let text = text.into();
        let content = if self.line_numbers {
            text.strip_suffix('\n')
                .unwrap_or(&text)
                .split('\n')
                .map(|line| {
                    code_block_line().child(if line.is_empty() {
                        "\n".to_owned()
                    } else {
                        line.to_owned()
                    })
                })
                .collect_view()
                .into_any()
        } else {
            text.into_any()
        };
        self.child(content)
    }
}

pub use code_block_style::LineVariant as CodeBlockLineVariant;
pub struct CodeBlockLineBuilder {
    variant: CodeBlockLineVariant,
}
pub fn code_block_line() -> CodeBlockLineBuilder {
    CodeBlockLineBuilder {
        variant: CodeBlockLineVariant::Default,
    }
}
impl CodeBlockLineBuilder {
    pub fn variant(mut self, value: CodeBlockLineVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn element(self) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
        self.element_with_class(None)
    }

    fn element_with_class(
        self,
        class: Option<Signal<String>>,
    ) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
        let base = code_block_style()
            .line_variant(self.variant)
            .line()
            .classes();
        html::span()
            .attr("data-slot", "code-block-line")
            .attr("data-variant", self.variant.as_str())
            .class(move || match class {
                Some(class) => tailwind_variants::cn!(&base, class.get()),
                None => base.clone(),
            })
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.element().child(
            html::span()
                .attr("data-slot", "code-block-line-content")
                .class("min-w-0")
                .child(child),
        )
    }
}

pub fn code_block_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    code_block_footer_with_class(None)
}

fn code_block_footer_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = code_block_style().footer().classes();
    html::div()
        .attr("data-slot", "code-block-footer")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn code_block_copy_button(text: impl Into<String>) -> impl IntoView {
    let text = text.into();
    let copied = RwSignal::new(false);
    let button = html::button()
        .attr("type", "button")
        .attr(
            "aria-label",
            move || if copied.get() { "Copied" } else { "Copy" },
        )
        .attr("data-copied", move || copied.get().then_some("true"))
        .attr("data-slot", "code-block-copy-button")
        .class(code_block_style().copy().classes())
        .on(leptos::ev::click, move |_| {
            let clipboard = window().navigator().clipboard();
            use leptos::wasm_bindgen::JsValue;
            if JsValue::from(clipboard.clone()).is_undefined() {
                return;
            }
            let pending = clipboard.write_text(&text);
            leptos::task::spawn_local(async move {
                if wasm_bindgen_futures::JsFuture::from(pending).await.is_ok()
                    && copied.try_get_untracked() == Some(false)
                {
                    copied.set(true);
                    set_timeout(
                        move || {
                            copied.try_set(false);
                        },
                        std::time::Duration::from_secs(2),
                    );
                }
            });
        })
        .child(move || {
            icon(
                if copied.get() {
                    CODE_BLOCK_COPIED
                } else {
                    CODE_BLOCK_COPY
                },
                String::new(),
            )
        });
    (
        button,
        html::span()
            .attr("aria-live", "polite")
            .class(code_block_style().copy_status().classes())
            .child(move || if copied.get() { "Copied" } else { "" }),
    )
}

#[leptos::component]
pub fn CodeBlock(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<CodeBlockVariant>,
    #[prop(optional)] size: Option<CodeBlockSize>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = code_block();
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
pub fn CodeBlockHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    code_block_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CodeBlockTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    code_block_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CodeBlockActions(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    code_block_actions_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CodeBlockContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    code_block_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CodeBlockContentOptions(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] wrap: Option<bool>,
    #[prop(optional)] line_numbers: Option<bool>,
    #[prop(optional)] start_line: Option<i32>,
) -> impl IntoView {
    let mut builder = code_block_content_options();
    if let Some(wrap) = wrap {
        builder = builder.wrap(wrap);
    }
    if let Some(line_numbers) = line_numbers {
        builder = builder.line_numbers(line_numbers);
    }
    if let Some(start_line) = start_line {
        builder = builder.start_line(start_line);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn CodeBlockLine(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] variant: Option<CodeBlockLineVariant>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = code_block_line();
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn CodeBlockFooter(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    code_block_footer_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CodeBlockCopyButton(#[prop(into)] text: String) -> impl IntoView {
    code_block_copy_button(text)
}
