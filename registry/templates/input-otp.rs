use super::icons::{INPUT_OTP_SEPARATOR, icon};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub input_otp_style {
        slots: {
            base: "pointer-events-none relative flex cursor-text items-center select-none has-disabled:cursor-default has-disabled:opacity-50",
            input: "{{input-otp.InputOTP.OTPInput1}} pointer-events-auto absolute inset-0 flex h-full w-full border-0 border-transparent bg-transparent text-left [font-family:monospace] text-[length:100cqh] leading-none tracking-[-0.5em] text-transparent tabular-nums caret-transparent shadow-none outline-0 outline-transparent selection:bg-transparent selection:text-transparent",
            group: "{{input-otp.InputOTPGroup.div1}}",
            cell: "{{input-otp.InputOTPSlot.div1}}",
            caret: "{{input-otp.InputOTPSlot.div2}}",
            line: "{{input-otp.InputOTPSlot.div3}}",
            separator: "{{input-otp.InputOTPSeparator.div1}}",
        },
    }
}

#[derive(Clone, Copy)]
pub struct InputOtpState {
    pub value: Signal<String>,
    pub selection: Signal<Option<(usize, usize)>>,
}
pub fn input_otp_group() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    input_otp_group_with_class(None)
}

fn input_otp_group_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = input_otp_style().group().classes();
    html::div()
        .attr("data-slot", "input-otp-group")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn input_otp_separator() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    input_otp_separator_with_class(None)
}

fn input_otp_separator_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = input_otp_style().separator().classes();
    html::div()
        .attr("role", "separator")
        .attr("data-slot", "input-otp-separator")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn input_otp_slot(state: InputOtpState, index: usize) -> impl IntoView {
    render_otp_slot(state, index, None)
}
fn render_otp_slot(
    state: InputOtpState,
    index: usize,
    render: Option<Callback<(usize, Option<char>, bool), AnyView>>,
) -> impl IntoView {
    let active = move || {
        state
            .selection
            .get()
            .is_some_and(|(a, b)| index == a || (index > a && index < b))
    };
    let ch = move || state.value.get().chars().nth(index);
    html::div()
        .attr("data-slot", "input-otp-slot")
        .attr("data-active", move || active().to_string())
        .class(input_otp_style().cell().classes())
        .child(move || {
            render.map_or_else(
                || {
                    (
                        move || ch().map(|c| c.to_string()),
                        move || {
                            (active() && ch().is_none()).then(|| {
                                html::div()
                                    .class(input_otp_style().caret().classes())
                                    .child(html::div().class(input_otp_style().line().classes()))
                            })
                        },
                    )
                        .into_any()
                },
                |f| f.run((index, ch(), active())),
            )
        })
}
pub struct InputOtpBuilder {
    length: usize,
    split: Option<usize>,
    label: String,
    disabled: Signal<bool>,
    value: Option<Signal<String>>,
    on_change: Option<leptos_aria_text_field::BoxedTextChangeCallback>,
    groups: Option<Vec<usize>>,
    pattern: Option<String>,
    paste: Option<Callback<String, String>>,
    complete: Option<Callback<String>>,
    slot: Option<Callback<(usize, Option<char>, bool), AnyView>>,
    separator: Option<Callback<usize, AnyView>>,
    content: Option<Callback<InputOtpState, AnyView>>,
}
pub fn input_otp(label: impl Into<String>) -> InputOtpBuilder {
    InputOtpBuilder {
        length: 6,
        split: None,
        label: label.into(),
        disabled: false.into(),
        value: None,
        on_change: None,
        groups: None,
        pattern: None,
        paste: None,
        complete: None,
        slot: None,
        separator: None,
        content: None,
    }
}
impl InputOtpBuilder {
    /// Compose independently placed groups, slots and separators. The accessible
    /// input, paste handling, selection and completion remain shared.
    pub fn content<V: IntoView + 'static>(
        mut self,
        f: impl Fn(InputOtpState) -> V + Send + Sync + 'static,
    ) -> Self {
        self.content = Some(Callback::new(move |state| f(state).into_any()));
        self
    }
    /// Group lengths determine the total length. Zero-sized groups are ignored.
    pub fn groups(mut self, sizes: impl IntoIterator<Item = usize>) -> Self {
        let groups: Vec<_> = sizes.into_iter().filter(|n| *n > 0).collect();
        if !groups.is_empty() {
            self.length = groups.iter().sum();
            self.groups = Some(groups);
        }
        self
    }
    pub fn pattern(mut self, pattern: impl Into<String>) -> Self {
        self.pattern = Some(pattern.into());
        self
    }
    pub fn paste_transformer(
        mut self,
        f: impl Fn(String) -> String + Send + Sync + 'static,
    ) -> Self {
        self.paste = Some(Callback::new(f));
        self
    }
    pub fn on_complete(mut self, f: impl Fn(String) + Send + Sync + 'static) -> Self {
        self.complete = Some(Callback::new(f));
        self
    }
    pub fn slot<V: IntoView + 'static>(
        mut self,
        f: impl Fn(usize, Option<char>, bool) -> V + Send + Sync + 'static,
    ) -> Self {
        self.slot = Some(Callback::new(move |(i, c, a)| f(i, c, a).into_any()));
        self
    }
    pub fn separator<V: IntoView + 'static>(
        mut self,
        f: impl Fn(usize) -> V + Send + Sync + 'static,
    ) -> Self {
        self.separator = Some(Callback::new(move |i| f(i).into_any()));
        self
    }
    pub fn length(mut self, length: usize) -> Self {
        self.length = length;
        self.groups = None;
        self
    }
    /// Separate two groups of slots after the given number of characters.
    pub fn split_after(mut self, index: usize) -> Self {
        self.split = Some(index);
        self.groups = None;
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.disabled = value.into();
        self
    }
    pub fn value(mut self, value: impl Into<Signal<String>>) -> Self {
        self.value = Some(value.into());
        self
    }
    pub fn on_change(mut self, f: impl Fn(&str) + 'static) -> Self {
        self.on_change = Some(Box::new(f));
        self
    }
    pub fn render(self) -> impl IntoView {
        let length = self.length.max(1);
        let split = self
            .split
            .filter(|&i| i > 0 && i < length)
            .unwrap_or(length);
        let local = RwSignal::new(String::new());
        let value = self.value.unwrap_or_else(|| local.into());
        let change = StoredValue::new_local(self.on_change);
        let input = NodeRef::<html::Input>::new();
        Effect::new(move |previous: Option<String>| {
            let accepted = value.get();
            if previous.as_ref() != Some(&accepted) && accepted.chars().count() == length {
                if let Some(cb) = self.complete {
                    cb.run(accepted.clone());
                }
            }
            accepted
        });
        let accept = move |next: String| {
            if self.disabled.get_untracked() {
                return;
            }
            let next: String = next.chars().take(length).collect();
            // Use the browser's HTML pattern grammar, including Unicode sets,
            // rather than a second regular-expression implementation.
            let valid = input.get_untracked().is_some_and(|el| {
                el.set_value(&next);
                el.check_validity()
            });
            if valid || next.is_empty() {
                local.set(next.clone());
                change.with_value(|f| {
                    if let Some(f) = f {
                        f(&next);
                    }
                });
            }
            if let Some(el) = input.get_untracked() {
                el.set_value(&value.get_untracked());
            }
        };
        let selection = RwSignal::new(None::<(usize, usize)>);
        let state = InputOtpState {
            value,
            selection: selection.into(),
        };
        let sync_selection = move || {
            if let Some(el) = input.get_untracked() {
                let start = el.selection_start().ok().flatten().unwrap_or(0) as usize;
                let end = el.selection_end().ok().flatten().unwrap_or(0) as usize;
                selection.set(Some((start.min(length - 1), end)));
            }
        };
        let group = move |range: std::ops::Range<usize>| {
            html::div()
                .attr("data-slot", "input-otp-group")
                .class(input_otp_style().group().classes())
                .child(
                    range
                        .map(move |i| render_otp_slot(state, i, self.slot))
                        .collect_view(),
                )
        };
        let separator = || {
            html::div()
                .attr("role", "separator")
                .attr("data-slot", "input-otp-separator")
                .class(input_otp_style().separator().classes())
                .child(icon(INPUT_OTP_SEPARATOR, String::new()))
        };
        let field = html::input()
            .node_ref(input)
            .attr("data-slot", "input-otp")
            .attr("type", "text")
            .attr("aria-label", self.label)
            .attr("autocomplete", "one-time-code")
            .attr("inputmode", "numeric")
            .attr("spellcheck", "false")
            .attr("maxlength", length.to_string())
            .attr("pattern", self.pattern)
            .attr("value", value.get_untracked())
            .prop("value", move || value.get())
            .disabled(move || self.disabled.get())
            .class(input_otp_style().input().classes())
            .on(leptos::ev::input, move |e| {
                accept(event_target_value(&e));
                sync_selection();
            })
            .on(leptos::ev::paste, move |e| {
                e.prevent_default();
                if let Some(data) = e.clipboard_data().and_then(|d| d.get_data("text").ok()) {
                    let text = self
                        .paste
                        .map_or_else(|| data.clone(), |f| f.run(data.clone()));
                    if let Some(el) = input.get_untracked() {
                        let current = value.get_untracked();
                        let chars: Vec<_> = current.chars().collect();
                        let start = el.selection_start().ok().flatten().unwrap_or(0) as usize;
                        let end = el.selection_end().ok().flatten().unwrap_or(0) as usize;
                        let next = chars[..start.min(chars.len())].iter().collect::<String>()
                            + &text
                            + &chars[end.min(chars.len())..].iter().collect::<String>();
                        accept(next);
                        let end = (start + text.chars().count()).min(length) as u32;
                        let _ = el.set_selection_range(end, end);
                    }
                    sync_selection();
                }
            })
            .on(leptos::ev::focus, move |_| {
                if let Some(el) = input.get_untracked() {
                    let end = el.value().encode_utf16().count() as u32;
                    let _ = el.set_selection_range(end.min(length as u32 - 1), end);
                }
                sync_selection();
            })
            .on(leptos::ev::select, move |_| sync_selection())
            .on(leptos::ev::keyup, move |_| sync_selection())
            .on(leptos::ev::click, move |_| sync_selection())
            .on(leptos::ev::blur, move |_| selection.set(None));
        let groups = self.groups.unwrap_or_else(|| {
            if split < length {
                vec![split, length - split]
            } else {
                vec![length]
            }
        });
        let mut offset = 0;
        let groups = groups
            .into_iter()
            .enumerate()
            .map(|(i, size)| {
                let start = offset;
                offset += size;
                (
                    (i > 0).then(|| {
                        self.separator
                            .map_or_else(|| separator().into_any(), |f| f.run(i - 1))
                    }),
                    group(start..offset),
                )
            })
            .collect_view();
        html::div()
            .class(input_otp_style().base().classes())
            .child((
                self.content
                    .map_or_else(|| groups.into_any(), |f| f.run(state)),
                html::div()
                    .class("absolute inset-0 [container-type:size]")
                    .child(field),
            ))
    }
}

#[leptos::component]
pub fn InputOTPGroup(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    input_otp_group_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn InputOTPSeparator(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    input_otp_separator_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn InputOTPSlot(#[prop(optional)] state: Option<InputOtpState>, index: usize) -> impl IntoView {
    input_otp_slot(state.unwrap_or_else(expect_context::<InputOtpState>), index)
}

#[leptos::component]
pub fn InputOTP(
    #[prop(optional)] children: Option<ChildrenFn>,
    #[prop(into)] label: String,
    #[prop(optional)] groups: Option<Vec<usize>>,
    #[prop(optional, into)] pattern: Option<String>,
    #[prop(optional)] paste_transformer: Option<Callback<String, String>>,
    #[prop(optional)] on_complete: Option<Callback<String>>,
    #[prop(optional)] length: Option<usize>,
    #[prop(optional)] split_after: Option<usize>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] value: Option<Signal<String>>,
    #[prop(optional)] on_change: Option<Box<dyn Fn(&str)>>,
) -> impl IntoView {
    let mut builder = input_otp(label);
    if let Some(groups) = groups {
        builder = builder.groups(groups);
    }
    if let Some(pattern) = pattern {
        builder = builder.pattern(pattern);
    }
    if let Some(paste_transformer) = paste_transformer {
        builder = builder.paste_transformer(move |a| paste_transformer.run(a));
    }
    if let Some(on_complete) = on_complete {
        builder = builder.on_complete(move |a| on_complete.run(a));
    }
    if let Some(length) = length {
        builder = builder.length(length);
    }
    if let Some(split_after) = split_after {
        builder = builder.split_after(split_after);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(value) = value {
        builder = builder.value(value);
    }
    if let Some(on_change) = on_change {
        builder = builder.on_change(on_change);
    }
    if let Some(children) = children {
        builder = builder.content(move |state| {
            let owner = Owner::new();
            let view = owner.with(|| {
                provide_context(state);
                children()
            });
            leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
        });
    }
    builder.render()
}
