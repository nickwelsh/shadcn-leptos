use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub aspect_ratio_style {
        slots: {
            base: "{{aspect-ratio.AspectRatio.div1}}",
        },
    }
}

pub struct AspectRatioBuilder {
    ratio: Signal<f64>,
    class: Signal<String>,
}
pub fn aspect_ratio(ratio: impl Into<Signal<f64>>) -> AspectRatioBuilder {
    AspectRatioBuilder {
        ratio: ratio.into(),
        class: Signal::default(),
    }
}
impl AspectRatioBuilder {
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.class = value.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        let styles = aspect_ratio_style();
        html::div()
            .attr("data-slot", "aspect-ratio")
            .class(move || styles.base().class(self.class.get()).classes())
            .style(("--ratio", move || self.ratio.get().to_string()))
            .child(children())
    }
}

#[leptos::component]
pub fn AspectRatio(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] ratio: Signal<f64>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = aspect_ratio(ratio);
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}
