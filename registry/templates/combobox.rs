use super::icons::COMBOBOX_REMOVE;
use super::icons::icon;
use leptos::{html, prelude::*};
use leptos_aria_list_box::{ListBox, ListBoxOption, ListBoxOptionProps, ListBoxProps};
use leptos_aria_selection::Selection;
use tailwind_variants::tv;

tv! {
    pub combobox_style {
        slots: {
            base: "relative",
            input: "{{input.Input.InputPrimitive1}}",
            list: "{{combobox.ComboboxContent.PopoverPrimitive1}} absolute start-0 top-full w-full",
            item: "{{combobox.ComboboxItem.ListBoxItemPrimitive1}}",
            empty: "{{combobox.ComboboxEmpty.div1}}",
            chips: "{{combobox.ComboboxChipList.TagGroupPrimitive1}}",
            chip: "{{combobox.ComboboxChip.TagPrimitive1}}",
            chip_remove: "{{combobox.ComboboxChip.Button1}}",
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
        let active = RwSignal::new(0usize);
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
        let active_key = Signal::derive(move || {
            filtered.with(|indices| {
                indices
                    .get(active.get())
                    .map(|i| options.with_value(|v| v[*i].value.clone()))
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
                keys = vec![key];
            }
            if self.value.is_none() {
                local.set(keys.clone());
            }
            if let Some(cb) = self.change {
                cb.run(keys);
            }
            query.set(None);
            active.set(0);
            open.set(false);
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
                            v.get(active.get())
                                .map(|idx| format!("{}-{idx}", list_id.get_value()))
                        })
                    })
                    .flatten()
            })
            .disabled(move || self.disabled.get())
            .attr("value", text)
            .prop("value", text)
            .class(combobox_style().input().classes())
            .on(leptos::ev::click, move |_| {
                open.set(true);
                active.set(0);
            })
            .on(leptos::ev::input, move |e| {
                query.set(Some(event_target_value(&e)));
                active.set(0);
                open.set(true);
            })
            .on(leptos::ev::keydown, move |e| {
                let len = filtered.with_untracked(Vec::len);
                let shown = open.get_untracked();
                let i = active.get_untracked();
                match e.key().as_str() {
                    "ArrowDown" | "ArrowUp" => {
                        let down = e.key() == "ArrowDown";
                        open.set(true);
                        active.set(if len == 0 {
                            0
                        } else if !shown {
                            if down { 0 } else { len - 1 }
                        } else if down {
                            (i + 1) % len
                        } else {
                            (i + len - 1) % len
                        });
                    }
                    "Enter" if shown => {
                        if let Some(key) = active_key.get_untracked() {
                            commit(key);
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
                if indices.is_empty() {
                    return html::div()
                        .attr("role", "status")
                        .class(combobox_style().empty().classes())
                        .child("No results found.")
                        .into_any();
                }
                let focus = RwSignal::new(active_key.get_untracked());
                let list = ListBox(
                    ListBoxProps::builder()
                        .id(list_id.get_value())
                        .focused_key(focus)
                        .label(label.get_value())
                        .selection(Signal::derive(move || {
                            Selection::Keys(selected.get().into_iter().collect())
                        }))
                        .on_change(Box::new(move |v| {
                            if let Selection::Keys(keys) = v {
                                if let Some(key) = keys.iter().next() {
                                    commit(key.clone());
                                }
                            }
                        }))
                        .children(Children::to_children(move || {
                            indices
                                .into_iter()
                                .enumerate()
                                .map(|(pos, i)| {
                                    let item = options.with_value(|v| v[i].clone());
                                    let key = item.value.clone();
                                    ListBoxOption(
                                        ListBoxOptionProps::builder()
                                            .value(item.value)
                                            .class(combobox_style().item().classes())
                                            .children(Children::to_children(move || item.label))
                                            .build(),
                                    )
                                    .add_any_attr(leptos::attr::id(format!(
                                        "{}-{i}",
                                        list_id.get_value()
                                    )))
                                    .add_any_attr(leptos::attr::custom::custom_attribute(
                                        "data-focused",
                                        move || (active.get() == pos).to_string(),
                                    ))
                                    .add_any_attr(leptos::ev::on(leptos::ev::mousedown, |e| {
                                        e.prevent_default()
                                    }))
                                    .add_any_attr(leptos::ev::on(
                                        leptos::ev::pointermove,
                                        move |_| active.set(pos),
                                    ))
                                    .add_any_attr(
                                        leptos::ev::on(
                                            leptos::ev::capture(leptos::ev::click),
                                            move |e| {
                                                e.stop_propagation();
                                                commit(key.clone());
                                            },
                                        ),
                                    )
                                })
                                .collect_view()
                        }))
                        .build(),
                );
                html::div()
                    .class(combobox_style().list().classes())
                    .child(list)
                    .into_any()
            })
        };
        let chips = move || {
            self.multiple.then(|| {
                html::div().class(combobox_style().chips().classes()).child(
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
                                .class(combobox_style().chip().classes())
                                .child((
                                    text.clone(),
                                    html::button()
                                        .attr("type", "button")
                                        .attr("aria-label", format!("Remove {text}"))
                                        .disabled(move || self.disabled.get())
                                        .class(combobox_style().chip_remove().classes())
                                        .on(leptos::ev::click, move |_| commit(key.clone()))
                                        .child(icon(COMBOBOX_REMOVE, String::new())),
                                ))
                        })
                        .collect_view(),
                )
            })
        };
        html::div()
            .node_ref(root)
            .attr("data-slot", "combobox")
            .class(combobox_style().base().classes())
            .child((chips, field, popup))
    }
}
