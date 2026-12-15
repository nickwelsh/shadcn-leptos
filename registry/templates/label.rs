use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub label_style {
        slots: {
            base: "{{label.Label.LabelPrimitive1}}",
        },
    }
}

pub fn label() -> html::HtmlElement<html::Label, impl leptos::attr::Attribute, ()> {
    label_with_class(None)
}

fn label_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Label, impl leptos::attr::Attribute, ()> {
    let base = label_style().base().classes();
    html::label()
        .attr("data-slot", "label")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

/// A label associated with the nearest `label_scope` control ID. Use `label()`
/// instead for an explicit `for` or native input nesting: keeping those paths
/// separate avoids duplicate `for` attributes during server rendering.
pub fn contextual_label() -> html::HtmlElement<html::Label, impl leptos::attr::Attribute, ()> {
    label().r#for(use_label_for())
}

#[derive(Clone)]
struct LabelContext(String);
/// The nearest scoped control ID, also available to custom label consumers.
pub fn use_label_for() -> Option<String> {
    use_context::<LabelContext>().map(|context| context.0)
}
pub struct LabelScope(String);
pub fn label_scope(control_id: impl Into<String>) -> LabelScope {
    LabelScope(control_id.into())
}
impl LabelScope {
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        Unsuspend::new(move || {
            let owner = Owner::new();
            let view = owner.with(move || {
                provide_context(LabelContext(self.0));
                children()
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
        })
    }
}

#[leptos::component]
pub fn Label(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    label_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn ContextualLabel(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    contextual_label().child(children.map(|children| children()))
}

#[leptos::component]
pub fn LabelProvider(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] control_id: String,
) -> impl IntoView {
    label_scope(control_id).children(move || children.map(|children| children()))
}
