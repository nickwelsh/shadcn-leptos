use super::button::{ButtonSize, ButtonVariant, button_style};
use super::icons::{BREADCRUMB_MORE, CAROUSEL_NEXT, CAROUSEL_PREVIOUS, icon};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub pagination_style {
        slots: {
            base: "{{pagination.Pagination.nav1}}",
            content: "{{pagination.PaginationContent.ul1}}",
            item: "{{pagination.PaginationItem.li1}}",
            link: "{{pagination.PaginationLink.LinkButton1}}",
            previous: "{{pagination.PaginationPrevious.PaginationLink1}}",
            next: "{{pagination.PaginationNext.PaginationLink1}}",
            previous_text: "{{pagination.PaginationPrevious.span1}}",
            next_text: "{{pagination.PaginationNext.span1}}",
            ellipsis: "{{pagination.PaginationEllipsis.span1}}",
        },
    }
}

pub struct PaginationBuilder {
    props: leptos_aria_pagination::PaginationProps,
}
pub fn pagination(
    page: impl Into<Signal<usize>>,
    count: impl Into<Signal<usize>>,
) -> PaginationBuilder {
    PaginationBuilder {
        props: leptos_aria_pagination::PaginationProps::builder()
            .page(page)
            .count(count)
            .build(),
    }
}
impl PaginationBuilder {
    pub fn on_change(mut self, value: impl Fn(usize) + Send + Sync + 'static) -> Self {
        self.props.on_change = Some(Box::new(value));
        self
    }
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.props.label = Some(value.into());
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.props.class = value.into();
        self
    }
    pub fn render(self) -> impl IntoView {
        let page = self.props.page;
        let count = self.props.count;
        let class = self.props.class;
        let callback = StoredValue::new(self.props.on_change);
        let go = move |next: usize| {
            if (1..=count.get_untracked()).contains(&next) {
                callback.with_value(|f| {
                    if let Some(f) = f {
                        f(next);
                    }
                });
            }
        };
        let edge = move |forward: bool| {
            let disabled = move || {
                if forward {
                    page.get() >= count.get()
                } else {
                    page.get() <= 1
                }
            };
            let activate = move || {
                if !disabled() {
                    go(if forward {
                        page.get_untracked().saturating_add(1)
                    } else {
                        page.get_untracked().saturating_sub(1)
                    });
                }
            };
            pagination_item().child(
                pagination_direction(forward, if forward { "Next" } else { "Previous" })
                    .attr("role", "link")
                    .attr("tabindex", move || (!disabled()).then_some("0"))
                    .attr("aria-disabled", move || disabled().then_some("true"))
                    .on(leptos::ev::click, move |_| activate())
                    .on(leptos::ev::keydown, move |e| {
                        if e.key() == "Enter" {
                            activate()
                        }
                    }),
            )
        };
        html::nav()
            .attr(
                "aria-label",
                self.props.label.unwrap_or_else(|| "pagination".into()),
            )
            .attr("data-slot", "pagination")
            .class(move || pagination_style().base().class(class.get()).classes())
            .child(pagination_content().child((
                edge(false),
                move || {
                    (1..=count.get())
                        .map(|n| {
                            pagination_item().child(
                                pagination_page(
                                    Signal::derive(move || page.get() == n),
                                    ButtonSize::Icon,
                                )
                                .attr("role", "link")
                                .attr("tabindex", "0")
                                .attr("aria-label", format!("Page {n}"))
                                .on(leptos::ev::click, move |_| go(n))
                                .on(leptos::ev::keydown, move |e| {
                                    if e.key() == "Enter" {
                                        go(n)
                                    }
                                })
                                .child(n),
                            )
                        })
                        .collect_view()
                },
                edge(true),
            )))
    }
}

pub fn pagination_content() -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    pagination_content_with_class(None)
}

fn pagination_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    let base = pagination_style().content().classes();
    html::ul()
        .attr("data-slot", "pagination-content")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn pagination_item() -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    pagination_item_with_class(None)
}

fn pagination_item_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    let base = pagination_style().item().classes();
    html::li()
        .attr("data-slot", "pagination-item")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn pagination_link() -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    pagination_page(false, ButtonSize::Icon)
}

pub fn pagination_page(
    active: impl Into<Signal<bool>>,
    size: ButtonSize,
) -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    let active = active.into();
    html::a()
        .attr("data-slot", "pagination-link")
        .attr("data-active", move || active.get().to_string())
        .attr("aria-current", move || active.get().then_some("page"))
        .class(move || {
            button_style()
                .variant(if active.get() {
                    ButtonVariant::Outline
                } else {
                    ButtonVariant::Ghost
                })
                .size(size)
                .base()
                .class(pagination_style().link().classes())
                .classes()
        })
}

fn pagination_direction(
    forward: bool,
    label: impl Into<String>,
) -> html::HtmlElement<html::A, impl leptos::attr::Attribute, impl RenderHtml> {
    let styles = pagination_style();
    let (glyph, side, class, text) = if forward {
        (
            CAROUSEL_NEXT,
            "inline-end",
            styles.next().classes(),
            styles.next_text().classes(),
        )
    } else {
        (
            CAROUSEL_PREVIOUS,
            "inline-start",
            styles.previous().classes(),
            styles.previous_text().classes(),
        )
    };
    let arrow = || {
        html::span()
            .attr("data-icon", side)
            .class("contents")
            .child(icon(glyph, "rtl:rotate-180".into()))
    };
    html::a()
        .attr("data-slot", "pagination-link")
        .attr(
            "aria-label",
            if forward {
                "Go to next page"
            } else {
                "Go to previous page"
            },
        )
        .class(
            button_style()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Default)
                .base()
                .class(class)
                .classes(),
        )
        .child((
            (!forward).then(arrow),
            html::span().class(text).child(label.into()),
            forward.then(arrow),
        ))
}

pub fn pagination_previous(
    label: impl Into<String>,
) -> html::HtmlElement<html::A, impl leptos::attr::Attribute, impl RenderHtml> {
    pagination_direction(false, label)
}

pub fn pagination_next(
    label: impl Into<String>,
) -> html::HtmlElement<html::A, impl leptos::attr::Attribute, impl RenderHtml> {
    pagination_direction(true, label)
}

pub fn pagination_ellipsis() -> impl IntoView {
    html::span()
        .attr("data-slot", "pagination-ellipsis")
        .attr("aria-hidden", "true")
        .class(pagination_style().ellipsis().classes())
        .child((
            icon(BREADCRUMB_MORE, String::new()),
            html::span().class("sr-only").child("More pages"),
        ))
}

#[leptos::component]
pub fn Pagination(
    #[prop(into)] page: Signal<usize>,
    #[prop(into)] count: Signal<usize>,
    #[prop(optional)] on_change: Option<Callback<usize>>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = pagination(page, count);
    if let Some(on_change) = on_change {
        builder = builder.on_change(move |a| on_change.run(a));
    }
    if let Some(label) = label {
        builder = builder.label(label);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.render()
}

#[leptos::component]
pub fn PaginationContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    pagination_content_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn PaginationItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    pagination_item_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn PaginationLink(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    pagination_link().child(children.map(|children| children()))
}

#[leptos::component]
pub fn PaginationPage(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] active: Signal<bool>,
    size: ButtonSize,
) -> impl IntoView {
    pagination_page(active, size).child(children.map(|children| children()))
}

#[leptos::component]
pub fn PaginationPrevious(#[prop(into)] label: String) -> impl IntoView {
    pagination_previous(label)
}

#[leptos::component]
pub fn PaginationNext(#[prop(into)] label: String) -> impl IntoView {
    pagination_next(label)
}

#[leptos::component]
pub fn PaginationEllipsis() -> impl IntoView {
    pagination_ellipsis()
}
