use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub radio_group_style {
        slots: {
            base: "{{radio-group.RadioGroup.RadioGroupPrimitive1}}",
            indicator: "{{radio-group.RadioGroupItem.span1}}",
            dot: "{{radio-group.RadioGroupItem.span2}} hidden group-has-checked/radio-group-item:block",
            item: "{{radio-group.RadioGroupItem.RadioPrimitive1}} [&>input]:sr-only",
        },
    }
}

pub struct RadioGroupBuilder {
    props: leptos_aria_radio::RadioGroupProps,
    horizontal: bool,
    required: Signal<bool>,
    focus_loop: bool,
}
pub fn radio_group() -> RadioGroupBuilder {
    RadioGroupBuilder {
        horizontal: false,
        required: false.into(),
        focus_loop: true,
        props: leptos_aria_radio::RadioGroupProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl RadioGroupBuilder {
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }
    pub fn required(mut self, required: impl Into<Signal<bool>>) -> Self {
        self.required = required.into();
        self
    }
    pub fn read_only(mut self, read_only: impl Into<Signal<bool>>) -> Self {
        self.props.is_read_only = read_only.into();
        self
    }
    pub fn focus_loop(mut self, focus_loop: bool) -> Self {
        self.focus_loop = focus_loop;
        self
    }
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.props.name = Some(value.into());
        self
    }
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.props.label = Some(value.into());
        self
    }
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.props.default_value = Some(value.into());
        self
    }
    pub fn value(mut self, value: impl Into<Signal<Option<String>>>) -> Self {
        self.props.value = Some(value.into());
        self
    }
    pub fn on_change(mut self, value: impl Fn(Option<String>) + Send + Sync + 'static) -> Self {
        self.props.on_change = Some(Box::new(value));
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
        mut self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        let styles = radio_group_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                let disabled = self.props.is_disabled;
                let read_only = self.props.is_read_only;
                // Native :focus-visible does not always switch on when Space is
                // pressed on an already pointer/programmatically focused radio
                // (notably in Firefox). Track modality independently of focus.
                let keyboard = RwSignal::new(false);
                Effect::new(move |_| {
                    let keydown = window_event_listener(leptos::ev::keydown, move |e| {
                        if !e.ctrl_key()
                            && !e.meta_key()
                            && !e.alt_key()
                            && !matches!(e.key().as_str(), "Shift" | "Control" | "Alt" | "Meta")
                        {
                            keyboard.set(true);
                        }
                    });
                    let pointerdown = window_event_listener(leptos::ev::pointerdown, move |_| {
                        keyboard.set(false);
                    });
                    on_cleanup(move || {
                        keydown.remove();
                        pointerdown.remove();
                    });
                });
                let local = RwSignal::new(self.props.default_value);
                let selected = self.props.value.unwrap_or_else(|| local.into());
                let context = RadioContext {
                    keyboard,
                    name: StoredValue::new(self.props.name.unwrap_or_else(|| {
                        static NEXT: std::sync::atomic::AtomicUsize =
                            std::sync::atomic::AtomicUsize::new(0);
                        format!(
                            "radio-group-{}",
                            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                        )
                    })),
                    selected,
                    disabled,
                    read_only,
                    required: self.required,
                    change: Callback::new(move |next: Option<String>| {
                        if disabled.get_untracked()
                            || read_only.get_untracked()
                            || selected.get_untracked() == next
                        {
                            return;
                        }
                        if self.props.value.is_none() {
                            local.set(next.clone());
                        }
                        if let Some(change) = &self.props.on_change {
                            change(next);
                        }
                    }),
                };
                provide_context(context);
                let orientation = if self.horizontal {
                    "horizontal"
                } else {
                    "vertical"
                };
                html::div()
                    .role("radiogroup")
                    .aria_label(self.props.label.clone())
                    .attr("data-slot", "radio-group")
                    .aria_orientation(orientation)
                    .attr("data-orientation", orientation)
                    .aria_disabled(move || disabled.get().then_some("true"))
                    .aria_readonly(move || read_only.get().to_string())
                    .aria_required(move || self.required.get().to_string())
                    .class(move || self.props.class.get())
                    .on(leptos::ev::keydown, move |e| {
                        use leptos::wasm_bindgen::JsCast;
                        let Some(current) = e
                            .target()
                            .and_then(|n| n.dyn_into::<leptos::web_sys::HtmlInputElement>().ok())
                        else {
                            return;
                        };
                        let Some(group) = current.closest("[role=radiogroup]").ok().flatten()
                        else {
                            return;
                        };
                        let rtl = group.matches(":dir(rtl)").unwrap_or(false);
                        let forward = match e.key().as_str() {
                            "ArrowRight" => !rtl,
                            "ArrowLeft" => rtl,
                            "ArrowDown" => true,
                            "ArrowUp" => false,
                            _ => return,
                        };
                        e.prevent_default();
                        e.stop_propagation();
                        let Ok(nodes) =
                            group.query_selector_all("input[type=radio]:not(:disabled)")
                        else {
                            return;
                        };
                        let radios: Vec<_> = (0..nodes.length())
                            .filter_map(|i| {
                                nodes
                                    .item(i)?
                                    .dyn_into::<leptos::web_sys::HtmlInputElement>()
                                    .ok()
                            })
                            .filter(|r| r.name() == current.name())
                            .collect();
                        let Some(i) = radios.iter().position(|r| r == &current) else {
                            return;
                        };
                        let next = if forward {
                            if i + 1 == radios.len() {
                                self.focus_loop.then_some(0)
                            } else {
                                Some(i + 1)
                            }
                        } else if i == 0 {
                            self.focus_loop.then_some(radios.len() - 1)
                        } else {
                            Some(i - 1)
                        };
                        if let Some(next) = next {
                            let _ = radios[next].focus();
                            radios[next].click();
                        }
                    })
                    .child((
                        self.props.label.map(|label| html::span().child(label)),
                        (self.props.children)(),
                    ))
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

pub struct RadioGroupItemBuilder {
    props: leptos_aria_radio::RadioProps,
}
pub fn radio_group_item(value: impl Into<String>) -> RadioGroupItemBuilder {
    RadioGroupItemBuilder {
        props: leptos_aria_radio::RadioProps::builder()
            .value(value)
            .children(Children::to_children(|| ()))
            .build(),
    }
}
impl RadioGroupItemBuilder {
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
        mut self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        let styles = radio_group_style();
        let class = self.props.class;
        self.props.class = Signal::derive(move || styles.item().class(class.get()).classes());
        self.props.children = Children::to_children(move || {
            (
                html::span()
                    .attr("data-slot", "radio-group-indicator")
                    .class(radio_group_style().indicator().classes())
                    .child(html::span().class(radio_group_style().dot().classes())),
                children(),
            )
        });
        Unsuspend::new(move || {
            let owner = Owner::new();
            let content = owner.with(move || {
                let group = expect_context::<RadioContext>();
                let key = StoredValue::new(self.props.value);
                let focused = RwSignal::new(false);
                let checked = move || {
                    group
                        .selected
                        .with(|value| value.as_ref() == Some(&key.get_value()))
                };
                let disabled = move || group.disabled.get() || self.props.is_disabled.get();
                html::label()
                    .attr("data-slot", "radio-group-item")
                    .attr("data-focus-visible", move || {
                        (focused.get() && group.keyboard.get() && !disabled()).then_some("true")
                    })
                    .class(move || self.props.class.get())
                    .on(leptos::ev::mousedown, |e| e.prevent_default())
                    .on(leptos::ev::pointerdown, move |_| group.keyboard.set(false))
                    .child((
                        html::input()
                            .r#type("radio")
                            .name(group.name.get_value())
                            .value(key.get_value())
                            .checked(checked)
                            .prop("checked", checked)
                            .disabled(disabled)
                            .required(move || group.required.get())
                            .aria_readonly(move || group.read_only.get().to_string())
                            .on(leptos::ev::focus, move |e| {
                                focused.set(true);
                                let input = event_target::<leptos::web_sys::HtmlInputElement>(&e);
                                if input.matches(":focus-visible").unwrap_or(false) {
                                    group.keyboard.set(true);
                                }
                            })
                            .on(leptos::ev::blur, move |_| focused.set(false))
                            .on(leptos::ev::keydown, move |e| {
                                // Run before the group's arrow handler moves focus;
                                // the window listener also covers keys outside it.
                                if !e.ctrl_key()
                                    && !e.meta_key()
                                    && !e.alt_key()
                                    && !matches!(
                                        e.key().as_str(),
                                        "Shift" | "Control" | "Alt" | "Meta"
                                    )
                                {
                                    group.keyboard.set(true);
                                }
                            })
                            .on(leptos::ev::click, move |e| {
                                if group.read_only.get_untracked() || disabled() {
                                    e.prevent_default();
                                }
                            })
                            .on(leptos::ev::change, move |e| {
                                group.change.run(Some(key.get_value()));
                                // Native radios optimistically check before change. Restore every
                                // input from the accepted state, including a rejected controlled request.
                                use leptos::wasm_bindgen::JsCast;
                                let current = event_target::<leptos::web_sys::HtmlInputElement>(&e);
                                if let Some(root) =
                                    current.closest("[role=radiogroup]").ok().flatten()
                                    && let Ok(nodes) = root.query_selector_all("input[type=radio]")
                                {
                                    for i in 0..nodes.length() {
                                        if let Some(radio) = nodes.item(i).and_then(|n| {
                                            n.dyn_into::<leptos::web_sys::HtmlInputElement>().ok()
                                        }) {
                                            if radio.name() != current.name()
                                                || radio
                                                    .closest("[role=radiogroup]")
                                                    .ok()
                                                    .flatten()
                                                    .as_ref()
                                                    != Some(&root)
                                            {
                                                continue;
                                            }
                                            radio.set_checked(
                                                group.selected.get_untracked().as_deref()
                                                    == Some(radio.value().as_str()),
                                            );
                                        }
                                    }
                                }
                            }),
                        (self.props.children)(),
                    ))
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(content, owner)
        })
    }
}

#[derive(Clone, Copy)]
struct RadioContext {
    keyboard: RwSignal<bool>,
    name: StoredValue<String>,
    selected: Signal<Option<String>>,
    change: Callback<Option<String>>,
    disabled: Signal<bool>,
    read_only: Signal<bool>,
    required: Signal<bool>,
}

#[leptos::component]
pub fn RadioGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] horizontal: Option<bool>,
    #[prop(optional, into)] required: Option<Signal<bool>>,
    #[prop(optional, into)] read_only: Option<Signal<bool>>,
    #[prop(optional)] focus_loop: Option<bool>,
    #[prop(optional, into)] name: Option<String>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] default_value: Option<String>,
    #[prop(optional, into)] value: Option<Signal<Option<String>>>,
    #[prop(optional)] on_change: Option<Callback<Option<String>>>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = radio_group();
    if let Some(horizontal) = horizontal {
        builder = builder.horizontal(horizontal);
    }
    if let Some(required) = required {
        builder = builder.required(required);
    }
    if let Some(read_only) = read_only {
        builder = builder.read_only(read_only);
    }
    if let Some(focus_loop) = focus_loop {
        builder = builder.focus_loop(focus_loop);
    }
    if let Some(name) = name {
        builder = builder.name(name);
    }
    if let Some(label) = label {
        builder = builder.label(label);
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
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}

#[leptos::component]
pub fn RadioGroupItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] value: String,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = radio_group_item(value);
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}
