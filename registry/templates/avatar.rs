use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub avatar_style {
        slots: {
            base: "{{avatar.Avatar.div1}}",
            fallback: "{{avatar.AvatarFallback.div1}}",
            badge: "{{avatar.AvatarBadge.span1}}",
            group: "{{avatar.AvatarGroup.div1}}",
            group_count: "{{avatar.AvatarGroupCount.div1}}",
            image: "{{avatar.AvatarImage.img1}}",
        },
        variants: {
            size: {
                Default => { base: "" },
                Sm => { base: "" },
                Lg => { base: "" },
            },
        },
        defaults: { size: Default },
    }
}

pub use avatar_style::Size as AvatarSize;
pub struct AvatarBuilder {
    size: AvatarSize,
}
pub fn avatar() -> AvatarBuilder {
    AvatarBuilder {
        size: AvatarSize::Default,
    }
}
impl AvatarBuilder {
    pub fn size(mut self, value: AvatarSize) -> Self {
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
        let base = avatar_style().size(self.size).base().classes();
        html::div()
            .attr("data-slot", "avatar")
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

pub fn avatar_fallback() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    avatar_fallback_with_class(None)
}

fn avatar_fallback_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = avatar_style().fallback().classes();
    html::div()
        .attr("data-slot", "avatar-fallback")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

/// Delay fallback visibility from mount. The image peer rules still suppress it
/// after a successful load and while an image is loading.
pub fn avatar_fallback_delayed(
    delay: std::time::Duration,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let ready = RwSignal::new(delay.is_zero());
    Effect::new(move |_| {
        if !delay.is_zero() {
            set_timeout(
                move || {
                    ready.try_set(true);
                },
                delay,
            );
        }
    });
    avatar_fallback().style((
        "visibility",
        move || if ready.get() { "" } else { "hidden" },
    ))
}

pub fn avatar_badge() -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    avatar_badge_with_class(None)
}

fn avatar_badge_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Span, impl leptos::attr::Attribute, ()> {
    let base = avatar_style().badge().classes();
    html::span()
        .attr("data-slot", "avatar-badge")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn avatar_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    avatar_group_with_class(None)
}

fn avatar_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = avatar_style().group().classes();
    html::div()
        .attr("data-slot", "avatar-group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn avatar_group_count() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    avatar_group_count_with_class(None)
}

fn avatar_group_count_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = avatar_style().group_count().classes();
    html::div()
        .attr("data-slot", "avatar-group-count")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn avatar_image(src: impl Into<String>, alt: impl Into<String>) -> impl IntoView {
    let src = src.into();
    let state = RwSignal::new(if src.is_empty() { "error" } else { "loading" });
    let node = NodeRef::<html::Img>::new();
    node.on_load(move |image| {
        if image.complete() {
            state.set(if image.natural_width() > 0 {
                "loaded"
            } else {
                "error"
            });
        }
    });
    html::img()
        .node_ref(node)
        .attr("data-slot", "avatar-image")
        .attr("src", (!src.is_empty()).then_some(src))
        .attr("alt", alt.into())
        .attr("data-state", move || state.get())
        .class(avatar_style().image().classes())
        .on(leptos::ev::load, move |_| state.set("loaded"))
        .on(leptos::ev::error, move |_| state.set("error"))
}

#[leptos::component]
pub fn Avatar(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] size: Option<AvatarSize>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = avatar();
    if let Some(size) = size {
        builder = builder.size(size);
    }
    builder
        .element_with_class(class)
        .child(children.map(|children| children()))
}

#[leptos::component]
pub fn AvatarFallback(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    avatar_fallback_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AvatarFallbackDelayed(
    #[prop(optional)] children: Option<Children>,
    delay: std::time::Duration,
) -> impl IntoView {
    avatar_fallback_delayed(delay).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AvatarBadge(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    avatar_badge_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AvatarGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    avatar_group_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AvatarGroupCount(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    avatar_group_count_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn AvatarImage(#[prop(into)] src: String, #[prop(into)] alt: String) -> impl IntoView {
    avatar_image(src, alt)
}
