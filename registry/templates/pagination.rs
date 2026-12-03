use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub pagination_style {
        slots: {
            base: "{{pagination.Pagination.nav1}} {{button.base|[&_button]:}} {{button.size.icon|[&_button]:}} {{button.variant.outline|[&_[aria-current=page]]:}}",
            content: "{{pagination.PaginationContent.ul1}}",
            item: "{{pagination.PaginationItem.li1}}",
            link: "{{pagination.PaginationLink.LinkButton1}}",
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
    pub fn render(mut self) -> impl IntoView {
        let styles = pagination_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        leptos_aria_pagination::Pagination(self.props).add_any_attr(
            leptos::attr::custom::custom_attribute("data-slot", "pagination"),
        )
    }
}

pub fn pagination_content() -> html::HtmlElement<html::Ul, impl leptos::attr::Attribute, ()> {
    html::ul()
        .attr("data-slot", "pagination-content")
        .class(pagination_style().content().classes())
}

pub fn pagination_item() -> html::HtmlElement<html::Li, impl leptos::attr::Attribute, ()> {
    html::li()
        .attr("data-slot", "pagination-item")
        .class(pagination_style().item().classes())
}

pub fn pagination_link() -> html::HtmlElement<html::A, impl leptos::attr::Attribute, ()> {
    html::a()
        .attr("data-slot", "pagination-link")
        .class(pagination_style().link().classes())
}
