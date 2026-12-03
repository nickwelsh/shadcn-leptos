use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub scroll_area_style {
        slots: {
            base: "{{scroll-area.ScrollArea.div1}}",
        },
    }
}

pub struct ScrollAreaBuilder {
    props: leptos_aria_primitives::ScrollAreaProps,
}
pub fn scroll_area() -> ScrollAreaBuilder {
    ScrollAreaBuilder {
        props: leptos_aria_primitives::ScrollAreaProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl ScrollAreaBuilder {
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
        let styles = scroll_area_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        leptos_aria_primitives::ScrollArea(self.props).add_any_attr(
            leptos::attr::custom::custom_attribute("data-slot", "scroll-area"),
        )
    }
}
