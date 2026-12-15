use leptos::{html, prelude::*, wasm_bindgen::JsCast, web_sys::HtmlElement};
pub use leptos_aria_toggle::ToggleGroupMode;
use tailwind_variants::tv;

tv! {
    pub toggle_group_style {
        slots: {
            base: "{{toggle-group.ToggleGroup.ToggleGroupPrimitive1}}",
            item: "{{toggle-group.ToggleGroupItem.TogglePrimitive1}} {{toggle.toggleVariants.base}} data-selected:bg-muted",
        },
        variants: {
            variant: {
                Default => { item: "{{toggle.toggleVariants.variant.default}}" },
                Outline => { item: "{{toggle.toggleVariants.variant.outline}}" },
            },
            size: {
                Default => { item: "{{toggle.toggleVariants.size.default}}" },
                Sm => { item: "{{toggle.toggleVariants.size.sm}}" },
                Lg => { item: "{{toggle.toggleVariants.size.lg}}" },
            },
            orientation: {
                Horizontal => { base: "" },
                Vertical => { base: "" },
            },
        },
        defaults: { variant: Default, size: Default, orientation: Horizontal },
    }
}

pub use toggle_group_style::{
    Orientation as ToggleGroupOrientation, Size as ToggleGroupSize, Variant as ToggleGroupVariant,
};

pub struct ToggleGroupBuilder {
    variant: Option<ToggleGroupVariant>,
    size: Option<ToggleGroupSize>,
    orientation: ToggleGroupOrientation,
    spacing: f64,
    label: Option<String>,
    disabled: Signal<bool>,
    focus_loop: bool,
    roving_focus: bool,
    props: leptos_aria_toggle::ToggleGroupProps,
}
pub fn toggle_group() -> ToggleGroupBuilder {
    ToggleGroupBuilder {
        variant: None,
        size: None,
        orientation: ToggleGroupOrientation::Horizontal,
        spacing: 2.,
        label: None,
        disabled: false.into(),
        focus_loop: false,
        roving_focus: true,
        props: leptos_aria_toggle::ToggleGroupProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl ToggleGroupBuilder {
    pub fn focus_loop(mut self, value: bool) -> Self {
        self.focus_loop = value;
        self
    }
    pub fn roving_focus(mut self, value: bool) -> Self {
        self.roving_focus = value;
        self
    }
    pub fn variant(mut self, v: ToggleGroupVariant) -> Self {
        self.variant = Some(v);
        self
    }
    pub fn size(mut self, v: ToggleGroupSize) -> Self {
        self.size = Some(v);
        self
    }
    pub fn spacing(mut self, spacing: impl Into<f64>) -> Self {
        self.spacing = spacing.into();
        self
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }
    pub fn orientation(mut self, v: ToggleGroupOrientation) -> Self {
        self.orientation = v;
        self
    }
    pub fn mode(mut self, value: impl Into<Signal<ToggleGroupMode>>) -> Self {
        self.props.mode = value.into();
        self
    }
    pub fn default_value(mut self, value: impl Into<Vec<String>>) -> Self {
        self.props.default_value = value.into();
        self
    }
    pub fn value(mut self, value: impl Into<Signal<Vec<String>>>) -> Self {
        self.props.value = Some(value.into());
        self
    }
    pub fn on_change(mut self, value: impl Fn(Vec<String>) + Send + Sync + 'static) -> Self {
        self.props.on_change = Some(Box::new(value));
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.props.class = value.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        let class = self.props.class;
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                // The primitive hardcodes role=group and aria-pressed buttons.
                // RAC uses radios in single mode and a toolbar in multiple mode.
                let mode = self.props.mode;
                let local = self
                    .props
                    .value
                    .is_none()
                    .then(|| RwSignal::new(self.props.default_value));
                let selected = self.props.value.unwrap_or_else(|| local.unwrap().into());
                let toggle = Callback::new(move |key: String| {
                    let mut next = selected.get_untracked();
                    if next.contains(&key) {
                        next.retain(|k| k != &key);
                    } else {
                        if mode.get_untracked() == ToggleGroupMode::Single {
                            next.clear();
                        }
                        next.push(key);
                    }
                    if let Some(local) = local {
                        local.set(next.clone());
                    }
                    if let Some(change) = &self.props.on_change {
                        change(next);
                    }
                });
                provide_context(GroupContext {
                    variant: self.variant,
                    size: self.size,
                    spacing: self.spacing,
                    disabled: self.disabled,
                    mode,
                    selected,
                    toggle,
                    roving_focus: self.roving_focus,
                    focus: RwSignal::new(None),
                });
                let last_focus = StoredValue::new_local(None::<HtmlElement>);
                html::div()
                    .attr("data-slot", "toggle-group")
                    .attr("data-variant", self.variant.map(|v| v.as_str()))
                    .attr("data-size", self.size.map(|v| v.as_str()))
                    .attr("data-spacing", self.spacing.to_string())
                    .attr("data-orientation", self.orientation.as_str())
                    .attr("data-disabled", move || {
                        self.disabled.get().then_some("true")
                    })
                    .style(("--gap", format!("calc(var(--spacing) * {})", self.spacing)))
                    .role(move || {
                        if mode.get() == ToggleGroupMode::Single {
                            "radiogroup"
                        } else {
                            "toolbar"
                        }
                    })
                    .aria_label(self.label)
                    .aria_orientation(self.orientation.as_str())
                    .aria_disabled(move || self.disabled.get().then_some("true"))
                    .class(move || toggle_group_style().base().class(class.get()).classes())
                    .on(leptos::ev::keydown, move |e| {
                        if !self.roving_focus {
                            return;
                        }
                        let Some(active) =
                            e.target().and_then(|n| n.dyn_into::<HtmlElement>().ok())
                        else {
                            return;
                        };
                        let Some(group) = active.closest("[data-slot=toggle-group]").ok().flatten()
                        else {
                            return;
                        };
                        let Ok(nodes) = group
                            .query_selector_all("[data-slot=toggle-group-item]:not(:disabled)")
                        else {
                            return;
                        };
                        let buttons = (0..nodes.length())
                            .filter_map(|i| nodes.item(i)?.dyn_into::<HtmlElement>().ok())
                            .collect::<Vec<_>>();
                        let Some(i) = buttons.iter().position(|b| b == &active) else {
                            return;
                        };
                        let vertical = self.orientation == ToggleGroupOrientation::Vertical;
                        let rtl = group.matches(":dir(rtl)").unwrap_or(false);
                        let target = match e.key().as_str() {
                            "Home" => buttons.first(),
                            "End" => buttons.last(),
                            "ArrowDown" if vertical => buttons
                                .get(i + 1)
                                .or_else(|| self.focus_loop.then(|| &buttons[0])),
                            "ArrowUp" if vertical => i
                                .checked_sub(1)
                                .and_then(|i| buttons.get(i))
                                .or_else(|| self.focus_loop.then(|| buttons.last()).flatten()),
                            "ArrowRight" | "ArrowLeft" if !vertical => {
                                if (e.key() == "ArrowRight") != rtl {
                                    buttons
                                        .get(i + 1)
                                        .or_else(|| self.focus_loop.then(|| &buttons[0]))
                                } else {
                                    i.checked_sub(1).and_then(|i| buttons.get(i)).or_else(|| {
                                        self.focus_loop.then(|| buttons.last()).flatten()
                                    })
                                }
                            }
                            _ => return,
                        };
                        if e.key() != "Tab" {
                            e.prevent_default();
                            e.stop_propagation();
                        }
                        if let Some(target) = target {
                            let _ = target.focus();
                        }
                    })
                    .on(leptos::ev::focusout, move |e| {
                        if !self.roving_focus {
                            return;
                        }
                        let Some(active) =
                            e.target().and_then(|n| n.dyn_into::<HtmlElement>().ok())
                        else {
                            return;
                        };
                        let Some(group) = active.closest("[data-slot=toggle-group]").ok().flatten()
                        else {
                            return;
                        };
                        let related = e
                            .related_target()
                            .and_then(|n| n.dyn_into::<leptos::web_sys::Node>().ok());
                        if !group.contains(related.as_ref()) && last_focus.get_value().is_none() {
                            last_focus.set_value(Some(active));
                        }
                    })
                    .on(leptos::ev::focusin, move |e| {
                        if !self.roving_focus {
                            return;
                        }
                        let Some(active) =
                            e.target().and_then(|n| n.dyn_into::<HtmlElement>().ok())
                        else {
                            return;
                        };
                        let Some(group) = active.closest("[data-slot=toggle-group]").ok().flatten()
                        else {
                            return;
                        };
                        let related = e
                            .related_target()
                            .and_then(|n| n.dyn_into::<leptos::web_sys::Node>().ok());
                        if !group.contains(related.as_ref())
                            && let Some(last) = last_focus.get_value()
                        {
                            last_focus.set_value(None);
                            if group.contains(Some(&last)) {
                                let _ = last.focus();
                            }
                        }
                    })
                    .child(children())
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub struct ToggleGroupItemBuilder {
    props: leptos_aria_toggle::ToggleGroupItemProps,
    variant: ToggleGroupVariant,
    size: ToggleGroupSize,
}
pub fn toggle_group_item(value: impl Into<String>) -> ToggleGroupItemBuilder {
    ToggleGroupItemBuilder {
        variant: ToggleGroupVariant::Default,
        size: ToggleGroupSize::Default,
        props: leptos_aria_toggle::ToggleGroupItemProps::builder()
            .value(value)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl ToggleGroupItemBuilder {
    pub fn variant(mut self, variant: ToggleGroupVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn size(mut self, size: ToggleGroupSize) -> Self {
        self.size = size;
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.props.is_disabled = value.into();
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.props.class = value.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        Unsuspend::new(move || {
            let group = expect_context::<GroupContext>();
            let variant = group.variant.unwrap_or(self.variant);
            let size = group.size.unwrap_or(self.size);
            let key = self.props.value;
            let selected = Signal::derive({
                let key = key.clone();
                move || group.selected.with(|values| values.contains(&key))
            });
            let disabled =
                Signal::derive(move || group.disabled.get() || self.props.is_disabled.get());
            let focus_key = StoredValue::new(key.clone());
            if group.focus.get_untracked().is_none() && !disabled.get_untracked() {
                group.focus.set(Some(key.clone()));
            }
            let single = move || group.mode.get() == ToggleGroupMode::Single;
            html::button()
                .r#type("button")
                .attr("data-slot", "toggle-group-item")
                .attr("data-variant", variant.as_str())
                .attr("data-size", size.as_str())
                .attr("data-spacing", group.spacing.to_string())
                .attr("data-selected", move || selected.get().then_some("true"))
                .attr("data-disabled", move || disabled.get().then_some("true"))
                .role(move || single().then_some("radio"))
                .aria_checked(move || single().then(|| selected.get().to_string()))
                .aria_pressed(move || (!single()).then(|| selected.get().to_string()))
                .disabled(move || disabled.get())
                .tabindex(move || {
                    if !group.roving_focus
                        || group.focus.get().as_ref() == Some(&focus_key.get_value())
                    {
                        0
                    } else {
                        -1
                    }
                })
                .on(leptos::ev::focus, move |_| {
                    group.focus.set(Some(focus_key.get_value()))
                })
                .class(move || {
                    toggle_group_style()
                        .variant(variant)
                        .size(size)
                        .item()
                        .class(self.props.class.get())
                        .classes()
                })
                .on(leptos::ev::click, move |_| {
                    if !disabled.get_untracked() {
                        group.toggle.run(key.clone());
                    }
                })
                .child(children())
        })
    }
}

#[derive(Clone, Copy)]
struct GroupContext {
    variant: Option<ToggleGroupVariant>,
    size: Option<ToggleGroupSize>,
    spacing: f64,
    disabled: Signal<bool>,
    mode: Signal<ToggleGroupMode>,
    selected: Signal<Vec<String>>,
    toggle: Callback<String>,
    roving_focus: bool,
    focus: RwSignal<Option<String>>,
}

#[leptos::component]
pub fn ToggleGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] focus_loop: Option<bool>,
    #[prop(optional)] roving_focus: Option<bool>,
    #[prop(optional)] variant: Option<ToggleGroupVariant>,
    #[prop(optional)] size: Option<ToggleGroupSize>,
    #[prop(optional, into)] spacing: Option<f64>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional)] orientation: Option<ToggleGroupOrientation>,
    #[prop(optional, into)] mode: Option<Signal<ToggleGroupMode>>,
    #[prop(optional, into)] default_value: Option<Vec<String>>,
    #[prop(optional, into)] value: Option<Signal<Vec<String>>>,
    #[prop(optional)] on_change: Option<Callback<Vec<String>>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = toggle_group();
    if let Some(focus_loop) = focus_loop {
        builder = builder.focus_loop(focus_loop);
    }
    if let Some(roving_focus) = roving_focus {
        builder = builder.roving_focus(roving_focus);
    }
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(spacing) = spacing {
        builder = builder.spacing(spacing);
    }
    if let Some(label) = label {
        builder = builder.label(label);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(orientation) = orientation {
        builder = builder.orientation(orientation);
    }
    if let Some(mode) = mode {
        builder = builder.mode(mode);
    }
    if let Some(default_value) = default_value {
        builder = builder.default_value(default_value);
    }
    if let Some(value) = value {
        builder = builder.value(value);
    }
    if let Some(on_change) = on_change {
        builder = builder.on_change(move |a| on_change.run(a));
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn ToggleGroupItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] value: String,
    #[prop(optional)] variant: Option<ToggleGroupVariant>,
    #[prop(optional)] size: Option<ToggleGroupSize>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = toggle_group_item(value);
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}
