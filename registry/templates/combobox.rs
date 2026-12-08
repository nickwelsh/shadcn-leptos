use super::icons::{COMBOBOX_CHECK, COMBOBOX_REMOVE, COMBOBOX_TRIGGER, icon};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub combobox_style {
        slots: {
            base: "relative",
            group: "{{input-group.InputGroup.Group1}} {{combobox.ComboboxInput.InputGroup1}}",
            input: "{{input.Input.InputPrimitive1}} {{input-group.InputGroupInput.Input1}}",
            addon: "{{input-group.InputGroupAddon.div1}} {{input-group.inputGroupAddonVariants.align.inline-end}}",
            trigger: "{{button.base}} {{button.variant.ghost}} {{button.size.default}} {{input-group.InputGroupButton.Button1}} {{input-group.inputGroupButtonVariants.size.icon-xs}} {{combobox.ComboboxInput.InputGroupButton1}}",
            trigger_icon: "{{combobox.ComboboxInput.IconPlaceholder1}}",
            list: "{{combobox.ComboboxContent.PopoverPrimitive1}} absolute start-0 top-full mt-1.5 w-full",
            options: "{{combobox.ComboboxList.ListBoxPrimitive1}}",
            item: "{{combobox.ComboboxItem.ListBoxItemPrimitive1}}",
            indicator: "{{combobox.ComboboxItem.span1}}",
            check: "{{combobox.ComboboxItem.IconPlaceholder1}}",
            empty: "{{combobox.ComboboxEmpty.div1}}",
            chips: "{{combobox.ComboboxChipList.TagGroupPrimitive1}}",
            chip_group: "{{combobox.ComboboxChips.Group1}}",
            chip_input: "{{combobox.ComboboxChipsInput.InputPrimitive1}}",
            chip: "{{combobox.ComboboxChip.TagPrimitive1}}",
            chip_remove: "{{button.base}} {{button.variant.ghost}} {{button.size.icon-xs}} {{combobox.ComboboxChip.Button1}}",
            chip_icon: "{{combobox.ComboboxChip.IconPlaceholder1}}",
        },
    }
}

#[derive(Clone)]
pub struct ComboBoxItem {
    pub value: String,
    pub label: String,
}
impl ComboBoxItem {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}
pub struct ComboboxBuilder {
    id: String,
    label: String,
    multiple: bool,
    disabled: Signal<bool>,
    initial: Vec<String>,
    value: Option<Signal<Vec<String>>>,
    change: Option<Callback<Vec<String>>>,
}
pub fn combobox(id: impl Into<String>, label: impl Into<String>) -> ComboboxBuilder {
    ComboboxBuilder {
        id: id.into(),
        label: label.into(),
        multiple: false,
        disabled: false.into(),
        initial: Vec::new(),
        value: None,
        change: None,
    }
}
impl ComboboxBuilder {
    pub fn multiple(mut self, enabled: bool) -> Self {
        self.multiple = enabled;
        self
    }
    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }
    pub fn default_value(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.initial = keys.into_iter().map(Into::into).collect();
        self
    }
    pub fn value(mut self, keys: impl Into<Signal<Vec<String>>>) -> Self {
        self.value = Some(keys.into());
        self
    }
    pub fn on_change(mut self, f: impl Fn(Vec<String>) + Send + Sync + 'static) -> Self {
        self.change = Some(Callback::new(f));
        self
    }
    pub fn options(self, options: impl IntoIterator<Item = ComboBoxItem>) -> impl IntoView {
        let options = StoredValue::new(options.into_iter().collect::<Vec<_>>());
        let local = RwSignal::new(self.initial);
        let selected = self.value.unwrap_or_else(|| local.into());
        let root = NodeRef::<html::Div>::new();
        let input = NodeRef::<html::Input>::new();
        let open = RwSignal::new(false);
        let query = RwSignal::new(None::<String>);
        let active = RwSignal::new(None::<usize>);
        Effect::new(move |previous: Option<Vec<String>>| {
            let keys = selected.get();
            if previous.as_ref().is_some_and(|last| *last != keys) {
                query.set(None);
                active.set(None);
                if !self.multiple {
                    open.set(false);
                }
            }
            keys
        });
        let list_id = StoredValue::new(format!("{}-options", self.id));
        let label = StoredValue::new(self.label);
        let filtered = Memo::new(move |_| {
            let q = query.get().unwrap_or_default().to_lowercase();
            options.with_value(|items| {
                items
                    .iter()
                    .enumerate()
                    .filter_map(|(i, v)| v.label.to_lowercase().contains(&q).then_some(i))
                    .collect::<Vec<_>>()
            })
        });
        let commit = move |key: String| {
            if self.disabled.get_untracked() {
                return;
            }
            let mut keys = selected.get_untracked();
            if self.multiple {
                if keys.contains(&key) {
                    keys.retain(|v| v != &key);
                } else {
                    keys.push(key);
                }
            } else {
                if keys.first() == Some(&key) {
                    open.set(false);
                    query.set(None);
                    return;
                }
                keys = vec![key];
            }
            if self.value.is_none() {
                local.set(keys.clone());
            }
            if let Some(cb) = self.change {
                cb.run(keys);
            }
            if let Some(el) = input.get_untracked() {
                let _ = el.focus();
            }
        };
        let close = move || {
            open.set(false);
            query.set(None);
        };
        leptos_aria_overlay::use_overlay_dismiss(root, open.into(), Box::new(close));
        let text = move || {
            query.get().unwrap_or_else(|| {
                if self.multiple {
                    return String::new();
                }
                selected.with(|keys| {
                    options.with_value(|all| {
                        all.iter()
                            .find(|item| keys.first() == Some(&item.value))
                            .map(|item| item.label.clone())
                            .unwrap_or_default()
                    })
                })
            })
        };
        let field = html::input()
            .node_ref(input)
            .id(self.id)
            .attr(
                "data-slot",
                if self.multiple {
                    "combobox-chip-input"
                } else {
                    "input-group-control"
                },
            )
            .attr("type", "text")
            .attr("role", "combobox")
            .attr("aria-label", label.get_value())
            .attr("aria-autocomplete", "list")
            .attr("aria-expanded", move || open.get().to_string())
            .attr("aria-controls", move || {
                open.get().then(|| list_id.get_value())
            })
            .attr("aria-activedescendant", move || {
                open.get()
                    .then(|| {
                        filtered.with(|v| {
                            active
                                .get()
                                .and_then(|pos| v.get(pos))
                                .map(|idx| format!("{}-{idx}", list_id.get_value()))
                        })
                    })
                    .flatten()
            })
            .disabled(move || self.disabled.get())
            .attr("value", text)
            .prop("value", text)
            .class(if self.multiple {
                combobox_style().chip_input().classes()
            } else {
                combobox_style().input().classes()
            })
            .on(leptos::ev::input, move |e| {
                query.set(Some(event_target_value(&e)));
                active.set(None);
                open.set(true);
            })
            .on(leptos::ev::keydown, move |e| {
                let len = filtered.with_untracked(Vec::len);
                let shown = open.get_untracked();
                let i = active.get_untracked();
                match e.key().as_str() {
                    "Backspace" if self.multiple && event_target_value(&e).is_empty() => {
                        if let Some(key) = selected.get_untracked().last() {
                            commit(key.clone());
                        }
                    }
                    "ArrowDown" | "ArrowUp" => {
                        let down = e.key() == "ArrowDown";
                        open.set(true);
                        active.set((len > 0).then(|| match (shown, i, down) {
                            (true, Some(pos), true) => (pos + 1).min(len - 1),
                            (true, Some(pos), false) => pos.saturating_sub(1),
                            (_, _, true) => 0,
                            (_, _, false) => len - 1,
                        }));
                    }
                    "Enter" if shown => {
                        // Preserve the builder's Enter shortcut for a sole match.
                        let pos = i.or((len == 1).then_some(0));
                        if let Some(idx) =
                            filtered.with_untracked(|v| pos.and_then(|p| v.get(p).copied()))
                        {
                            commit(options.with_value(|v| v[idx].value.clone()));
                        } else {
                            close();
                        }
                    }
                    "Escape" if shown => close(),
                    "Tab" => {
                        close();
                        return;
                    }
                    _ => return,
                }
                e.prevent_default();
            });
        let popup = move || {
            open.get().then(|| {
                let indices = filtered.get();
                let empty = indices.is_empty();
                let list = html::div()
                    .id(list_id.get_value())
                    .attr("role", "listbox")
                    .attr("data-slot", "combobox-list")
                    .attr("aria-label", label.get_value())
                    .attr("aria-multiselectable", self.multiple.then_some("true"))
                    .attr("data-empty", empty.then_some("true"))
                    .class(combobox_style().options().classes())
                    .child(
                        indices
                            .into_iter()
                            .enumerate()
                            .map(|(pos, i)| {
                                let item = options.with_value(|v| v[i].clone());
                                let chosen = selected.with(|keys| keys.contains(&item.value));
                                html::div()
                                    .id(format!("{}-{i}", list_id.get_value()))
                                    .attr("role", "option")
                                    .attr("data-slot", "combobox-item")
                                    .attr("aria-selected", chosen.to_string())
                                    .attr("data-focused", move || {
                                        (active.get() == Some(pos)).then_some("true")
                                    })
                                    .class(combobox_style().item().classes())
                                    .on(leptos::ev::mousedown, |e| e.prevent_default())
                                    .on(leptos::ev::pointermove, move |_| active.set(Some(pos)))
                                    .on(leptos::ev::click, move |_| commit(item.value.clone()))
                                    .child((
                                        item.label,
                                        html::span()
                                            .class(combobox_style().indicator().classes())
                                            .child(chosen.then(|| {
                                                icon(
                                                    COMBOBOX_CHECK,
                                                    combobox_style().check().classes(),
                                                )
                                            })),
                                    ))
                            })
                            .collect_view(),
                    )
                    .child(empty.then(|| {
                        html::div()
                            .attr("data-slot", "combobox-empty")
                            .attr("role", "status")
                            .class(combobox_style().empty().classes())
                            .child("No results found.")
                    }));
                html::div()
                    .attr("data-slot", "combobox-content")
                    .class(combobox_style().list().classes())
                    .child(list)
            })
        };
        let chips = move || {
            self.multiple.then(|| {
                html::div()
                    .attr("data-slot", "combobox-chip-list")
                    .class(combobox_style().chips().classes())
                    .child(
                        selected
                            .get()
                            .into_iter()
                            .map(|key| {
                                let text = options.with_value(|all| {
                                    all.iter()
                                        .find(|v| v.value == key)
                                        .map(|v| v.label.clone())
                                        .unwrap_or_else(|| key.clone())
                                });
                                html::span()
                                    .attr("data-slot", "combobox-chip")
                                    .class(combobox_style().chip().classes())
                                    .child((
                                        text.clone(),
                                        html::button()
                                            .attr("type", "button")
                                            .attr("data-slot", "combobox-chip-remove")
                                            .attr("data-size", "icon-xs")
                                            .attr("aria-label", format!("Remove {text}"))
                                            .disabled(move || self.disabled.get())
                                            .class(combobox_style().chip_remove().classes())
                                            .on(leptos::ev::click, move |_| commit(key.clone()))
                                            .child(icon(
                                                COMBOBOX_REMOVE,
                                                combobox_style().chip_icon().classes(),
                                            )),
                                    ))
                            })
                            .collect_view(),
                    )
            })
        };
        let control = if self.multiple {
            html::div()
                .attr("role", "group")
                .attr("data-slot", "combobox-chips")
                .class(combobox_style().chip_group().classes())
                .child((chips, field))
                .into_any()
        } else {
            let trigger = html::button()
                .attr("type", "button")
                .attr("data-slot", "combobox-trigger")
                .attr(
                    "aria-label",
                    format!("Show {} suggestions", label.get_value()),
                )
                .attr("aria-haspopup", "listbox")
                .attr("aria-expanded", move || open.get().to_string())
                .attr("tabindex", "-1")
                .attr("data-size", "icon-xs")
                .disabled(move || self.disabled.get())
                .class(combobox_style().trigger().classes())
                .on(leptos::ev::mousedown, |e| e.prevent_default())
                .on(leptos::ev::click, move |_| {
                    if let Some(el) = input.get_untracked() {
                        let _ = el.focus();
                    }
                    if open.get_untracked() {
                        close()
                    } else {
                        active.set(None);
                        open.set(true);
                    }
                })
                .child(icon(
                    COMBOBOX_TRIGGER,
                    combobox_style().trigger_icon().classes(),
                ));
            html::div()
                .attr("role", "group")
                .attr("data-slot", "input-group")
                .attr("data-disabled", move || {
                    self.disabled.get().then_some("true")
                })
                .class(combobox_style().group().classes())
                .child((
                    field,
                    html::div()
                        .attr("role", "group")
                        .attr("data-slot", "input-group-addon")
                        .attr("data-align", "inline-end")
                        .class(combobox_style().addon().classes())
                        .child(trigger),
                ))
                .into_any()
        };
        html::div()
            .node_ref(root)
            .attr("data-slot", "combobox")
            .class(combobox_style().base().classes())
            .child((control, popup))
    }
}
