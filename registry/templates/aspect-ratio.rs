use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub aspect_ratio_style {
        slots: {
            base: "{{aspect-ratio.AspectRatio.div1}}",
        },
    }
}

pub struct AspectRatioBuilder {
    props: leptos_aria_primitives::AspectRatioProps,
}
pub fn aspect_ratio(ratio: impl Into<Signal<f64>>) -> AspectRatioBuilder {
    AspectRatioBuilder {
        props: leptos_aria_primitives::AspectRatioProps::builder()
            .ratio(ratio)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl AspectRatioBuilder {
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.props.class = value.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        mut self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        let styles = aspect_ratio_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        leptos_aria_primitives::AspectRatio(self.props).add_any_attr(
            leptos::attr::custom::custom_attribute("data-slot", "aspect-ratio"),
        )
    }
}
