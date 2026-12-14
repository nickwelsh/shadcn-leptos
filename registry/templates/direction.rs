use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub direction_style {
        slots: {
            base: "",
        },
    }
}

pub fn direction(
    direction: &'static str,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    html::div()
        .attr("dir", direction)
        .class(direction_style().base().classes())
}

/// The nearest direction/locale scope, including reactive updates.
#[derive(Clone, Copy)]
pub struct DirectionContext {
    pub direction: Signal<String>,
    pub locale: Signal<String>,
}
pub fn use_direction() -> DirectionContext {
    use_context().unwrap_or_else(|| DirectionContext {
        direction: "ltr".to_owned().into(),
        locale: "en-US".to_owned().into(),
    })
}
pub struct DirectionProvider {
    direction: Signal<String>,
    locale: Option<Signal<String>>,
}
/// Unlike the DOM-only `direction` shortcut, this also provides consumer context.
pub fn direction_provider(direction: impl Into<Signal<String>>) -> DirectionProvider {
    DirectionProvider {
        direction: direction.into(),
        locale: None,
    }
}
impl DirectionProvider {
    pub fn locale(mut self, locale: impl Into<Signal<String>>) -> Self {
        self.locale = Some(locale.into());
        self
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        Unsuspend::new(move || {
            let owner = Owner::new();
            let view = owner.with(move || {
                let inherited = use_direction();
                let scope = DirectionContext {
                    direction: self.direction,
                    locale: self.locale.unwrap_or(inherited.locale),
                };
                provide_context(scope);
                html::div()
                    .attr("dir", move || scope.direction.get())
                    .attr("lang", move || scope.locale.get())
                    .class(direction_style().base().classes())
                    .child(children())
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
        })
    }
}
