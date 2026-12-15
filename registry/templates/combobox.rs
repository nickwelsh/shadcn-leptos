use super::icons::{COMBOBOX_CHECK, COMBOBOX_REMOVE, COMBOBOX_TRIGGER, icon};
pub use super::preview_portal::{PopupAlign, PopupPlacement, PopupSide};
use leptos::wasm_bindgen::JsCast;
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
            clear: "{{button.base}} {{button.variant.ghost}} {{button.size.default}} {{input-group.InputGroupButton.Button1}} {{input-group.inputGroupButtonVariants.size.icon-xs}}",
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
            entries_group: "{{combobox.ComboboxGroup.ListBoxSectionPrimitive1}}",
            label: "{{combobox.ComboboxLabel.HeaderPrimitive1}}",
            separator: "{{combobox.ComboboxSeparator.SeparatorPrimitive1}}",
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

/// Rich option data, separate to preserve ComboBoxItem struct literals.
#[derive(Clone)]
pub struct ComboBoxOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub group: Option<String>,
    pub separator: bool,
    pub content: Option<Callback<(), AnyView>>,
}
impl ComboBoxOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            group: None,
            separator: false,
            content: None,
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn group(mut self, label: impl Into<String>) -> Self {
        self.group = Some(label.into());
        self
    }
    pub fn separator_before(mut self) -> Self {
        self.separator = true;
        self
    }
    pub fn content(mut self, content: impl Fn() -> AnyView + Send + Sync + 'static) -> Self {
        self.content = Some(Callback::new(move |()| content()));
        self
    }
}
impl From<ComboBoxItem> for ComboBoxOption {
    fn from(item: ComboBoxItem) -> Self {
        Self::new(item.value, item.label)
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
    open: Option<Signal<bool>>,
    open_change: Option<Callback<bool>>,
    query: Option<Signal<String>>,
    query_change: Option<Callback<String>>,
    filter: Option<Callback<(ComboBoxOption, String), bool>>,
    chip: Option<Callback<ComboBoxOption, AnyView>>,
    chip_view: Option<Callback<(ComboBoxOption, Callback<()>), AnyView>>,
    empty: Option<Callback<(), AnyView>>,
    clearable: bool,
    placement: Option<PopupPlacement>,
    anchor: Option<String>,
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
        open: None,
        open_change: None,
        query: None,
        query_change: None,
        filter: None,
        chip: None,
        chip_view: None,
        empty: None,
        clearable: false,
        placement: None,
        anchor: None,
    }
}
impl ComboboxBuilder {
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = Some(placement);
        self
    }
    /// CSS selector for an external popup anchor. Defaults to the input.
    pub fn anchor(mut self, selector: impl Into<String>) -> Self {
        self.anchor = Some(selector.into());
        self
    }
    pub fn open(mut self, open: impl Into<Signal<bool>>) -> Self {
        self.open = Some(open.into());
        self
    }
    pub fn on_open_change(mut self, f: impl Fn(bool) + Send + Sync + 'static) -> Self {
        self.open_change = Some(Callback::new(f));
        self
    }
    pub fn query(mut self, query: impl Into<Signal<String>>) -> Self {
        self.query = Some(query.into());
        self
    }
    pub fn on_query_change(mut self, f: impl Fn(String) + Send + Sync + 'static) -> Self {
        self.query_change = Some(Callback::new(f));
        self
    }
    pub fn filter(
        mut self,
        f: impl Fn(ComboBoxOption, String) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.filter = Some(Callback::new(move |(item, query)| f(item, query)));
        self
    }
    /// Replace a chip's display content, keeping the accessible remove button.
    pub fn chip_content(
        mut self,
        f: impl Fn(ComboBoxOption) -> AnyView + Send + Sync + 'static,
    ) -> Self {
        self.chip = Some(Callback::new(f));
        self
    }
    /// Replace the entire chip, including its root and remove control. The
    /// supplied callback requests removal and respects disabled/controlled state.
    /// The renderer owns the replacement's accessible name and button semantics.
    pub fn chip_view(
        mut self,
        f: impl Fn(ComboBoxOption, Callback<()>) -> AnyView + Send + Sync + 'static,
    ) -> Self {
        self.chip_view = Some(Callback::new(move |(item, remove)| f(item, remove)));
        self
    }
    pub fn empty_content(mut self, f: impl Fn() -> AnyView + Send + Sync + 'static) -> Self {
        self.empty = Some(Callback::new(move |()| f()));
        self
    }
    pub fn clearable(mut self, enabled: bool) -> Self {
        self.clearable = enabled;
        self
    }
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
        self.items(options.into_iter().map(ComboBoxOption::from))
    }
    pub fn items(self, options: impl IntoIterator<Item = ComboBoxOption>) -> impl IntoView {
        let options = StoredValue::new(options.into_iter().collect::<Vec<_>>());
        let local = RwSignal::new(self.initial);
        let selected = self.value.unwrap_or_else(|| local.into());
        let selected_text = move || {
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
        };
        let root = NodeRef::<html::Div>::new();
        let input = NodeRef::<html::Input>::new();
        let panel = NodeRef::<html::Div>::new();
        let anchor = StoredValue::new(self.anchor);
        let open = ComboOpen {
            local: RwSignal::new(false),
            controlled: self.open,
            change: self.open_change,
        };
        if self.placement.is_some() || anchor.with_value(Option::is_some) {
            let placement = self.placement.unwrap_or_default();
            Effect::new(move |_| {
                if !open.get() {
                    return;
                }
                let Some(loaded_panel) = panel.get() else {
                    return;
                };
                let Some(trigger) = anchor
                    .with_value(|anchor| {
                        anchor
                            .as_ref()
                            .and_then(|selector| document().query_selector(selector).ok().flatten())
                    })
                    .or_else(|| root.get_untracked().and_then(|el| el.first_element_child()))
                else {
                    return;
                };
                let measured_trigger = trigger.clone();
                let measure = move || {
                    let _ = leptos::web_sys::HtmlElement::style(&loaded_panel).set_property(
                        "width",
                        &format!("{}px", measured_trigger.get_bounding_client_rect().width()),
                    );
                    super::preview_portal::position_popup(
                        &measured_trigger,
                        &loaded_panel,
                        placement,
                    )
                };
                measure();
                let callback = leptos::wasm_bindgen::closure::Closure::wrap(
                    Box::new(measure) as Box<dyn FnMut()>
                );
                if let Ok(observer) =
                    leptos::web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref())
                {
                    observer.observe(&trigger);
                    if let Some(panel) = panel.get_untracked() {
                        observer.observe(&panel);
                    }
                    let listener = callback.as_ref().unchecked_ref();
                    let _ = window()
                        .add_event_listener_with_callback_and_bool("scroll", listener, true);
                    let _ = window().add_event_listener_with_callback("resize", listener);
                    let resources = StoredValue::new_local((observer, callback));
                    on_cleanup(move || {
                        resources.with_value(|(observer, callback)| {
                            observer.disconnect();
                            let listener = callback.as_ref().unchecked_ref();
                            let _ = window().remove_event_listener_with_callback_and_bool(
                                "scroll", listener, true,
                            );
                            let _ =
                                window().remove_event_listener_with_callback("resize", listener);
                        });
                    });
                }
            });
        }
        let query = ComboQuery {
            local: RwSignal::new(None::<String>),
            controlled: self.query,
            change: self.query_change,
        };
        let active = RwSignal::new(None::<usize>);
        Effect::new(move |previous: Option<Vec<String>>| {
            let keys = selected.get();
            if previous.as_ref().is_some_and(|last| *last != keys) {
                if !self.multiple {
                    active.set(None);
                    open.set(false);
                }
                query.reset(selected_text());
            }
            keys
        });
        let list_id = StoredValue::new(format!("{}-options", self.id));
        let label = StoredValue::new(self.label);
        let filtered = Memo::new(move |_| {
            let q = query.get().unwrap_or_default();
            options.with_value(|items| {
                items
                    .iter()
                    .enumerate()
                    .filter_map(|(i, v)| {
                        self.filter
                            .map_or_else(
                                || v.label.to_lowercase().contains(&q.to_lowercase()),
                                |filter| filter.run((v.clone(), q.clone())),
                            )
                            .then_some(i)
                    })
                    .collect::<Vec<_>>()
            })
        });
        let enabled = Memo::new(move |_| {
            filtered
                .get()
                .into_iter()
                .filter(|i| options.with_value(|all| !all[*i].disabled))
                .collect::<Vec<_>>()
        });
        let commit = move |key: String, restore_input_focus: bool| {
            if self.disabled.get_untracked()
                || options.with_value(|all| all.iter().any(|v| v.value == key && v.disabled))
            {
                return;
            }
            let activated = key.clone();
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
                    query.reset(selected_text());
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
            // A rejected single selection leaves the query and popup intact.
            // The selected-key effect resets them only after the parent accepts.
            if self.multiple {
                query.set(None);
            }
            active.set(
                (self.multiple && restore_input_focus)
                    .then(|| {
                        enabled.with_untracked(|indices| {
                            indices.iter().position(|index| {
                                options.with_value(|all| all[*index].value == activated)
                            })
                        })
                    })
                    .flatten(),
            );
            if restore_input_focus {
                if let Some(el) = input.get_untracked() {
                    let _ = el.focus();
                }
            }
        };
        let close = move || {
            open.set(false);
            query.reset(selected_text());
        };
        leptos_aria_overlay::use_overlay_dismiss(
            root,
            Signal::derive(move || open.get()),
            Box::new(close),
        );
        Effect::new(move |_| {
            if self.disabled.get() {
                open.set(false);
            }
        });
        let text = move || query.get().unwrap_or_else(selected_text);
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
                        enabled.with(|v| {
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
                let previous_query = query.get_untracked();
                query.set(Some(event_target_value(&e)));
                if query.get_untracked() != previous_query {
                    active.set(None);
                }
                open.set(true);
                if self.query.is_some() {
                    queue_microtask(move || {
                        if let Some(input) = input.get_untracked() {
                            input.set_value(&text());
                        }
                    });
                }
            })
            .on(leptos::ev::keydown, move |e| {
                let len = enabled.with_untracked(Vec::len);
                let shown = open.get_untracked();
                let i = active.get_untracked();
                match e.key().as_str() {
                    "Backspace" if self.multiple && event_target_value(&e).is_empty() => {
                        if let Some(key) = selected.get_untracked().last() {
                            commit(key.clone(), true);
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
                            enabled.with_untracked(|v| pos.and_then(|p| v.get(p).copied()))
                        {
                            commit(options.with_value(|v| v[idx].value.clone()), true);
                        } else {
                            close();
                        }
                    }
                    "Escape" if shown => close(),
                    "Tab" => {
                        if shown {
                            if let Some(idx) = enabled
                                .with_untracked(|items| i.and_then(|pos| items.get(pos).copied()))
                            {
                                commit(options.with_value(|items| items[idx].value.clone()), false);
                            }
                        }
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
                let inventory = options.with_value(|all| (0..all.len()).collect::<Vec<_>>());
                let list = html::div()
                    .id(list_id.get_value())
                    .attr("role", "listbox")
                    .attr("data-slot", "combobox-list")
                    .attr("aria-label", label.get_value())
                    .attr("aria-multiselectable", self.multiple.then_some("true"))
                    .attr("data-empty", empty.then_some("true"))
                    .class(combobox_style().options().classes())
                    .child(
                        inventory
                            .chunk_by(|a, b| {
                                options.with_value(|all| all[*a].group == all[*b].group)
                            })
                            .enumerate()
                            .map(|(group_index, group)| {
                                let first = options.with_value(|all| all[group[0]].clone());
                                let heading = first.group.clone();
                                let visible_group =
                                    group.iter().any(|index| indices.contains(index));
                                let group_view = html::div()
                                    .attr("role", heading.as_ref().map(|_| "group"))
                                    .attr("aria-label", heading.clone())
                                    .attr("data-slot", "combobox-group")
                                    .class(combobox_style().entries_group().classes())
                                    .child((
                                        heading.map(|heading| {
                                            html::div()
                                                .attr("data-slot", "combobox-label")
                                                .class(combobox_style().label().classes())
                                                .child(heading)
                                        }),
                                        group
                                            .iter()
                                            .copied()
                                            .enumerate()
                                            .map(|(group_pos, i)| {
                                                let item = options.with_value(|v| v[i].clone());
                                                let pos = enabled.with(|all| {
                                                    all.iter().position(|idx| *idx == i)
                                                });
                                                let chosen = selected
                                                    .with(|keys| keys.contains(&item.value));
                                                let option = indices.contains(&i).then(|| {
                                                    html::div()
                                                        .id(format!("{}-{i}", list_id.get_value()))
                                                        .attr("role", "option")
                                                        .attr("data-slot", "combobox-item")
                                                        .attr("aria-label", item.label.clone())
                                                        .attr(
                                                            "aria-disabled",
                                                            item.disabled.to_string(),
                                                        )
                                                        .attr(
                                                            "data-disabled",
                                                            item.disabled.then_some("true"),
                                                        )
                                                        .attr("aria-selected", chosen.to_string())
                                                        .attr("data-focused", move || {
                                                            (active.get().is_some()
                                                                && active.get() == pos)
                                                                .then_some("true")
                                                        })
                                                        .class(combobox_style().item().classes())
                                                        .on(leptos::ev::mousedown, |e| {
                                                            e.prevent_default()
                                                        })
                                                        .on(leptos::ev::pointermove, move |_| {
                                                            if pos.is_some() {
                                                                active.set(pos);
                                                            }
                                                        })
                                                        .on(leptos::ev::click, move |_| {
                                                            commit(item.value.clone(), true)
                                                        })
                                                        .child((
                                                            item.content.map_or_else(
                                                                || item.label.into_any(),
                                                                |content| content.run(()),
                                                            ),
                                                            html::span()
                                                                .class(
                                                                    combobox_style()
                                                                        .indicator()
                                                                        .classes(),
                                                                )
                                                                .child(chosen.then(|| {
                                                                    icon(
                                                                        COMBOBOX_CHECK,
                                                                        combobox_style()
                                                                            .check()
                                                                            .classes(),
                                                                    )
                                                                })),
                                                        ))
                                                        .into_any()
                                                });
                                                (
                                                    (item.separator && group_pos > 0).then(|| {
                                                        html::div()
                                                            .attr("role", "separator")
                                                            .attr("data-slot", "combobox-separator")
                                                            .class(
                                                                combobox_style()
                                                                    .separator()
                                                                    .classes(),
                                                            )
                                                    }),
                                                    option,
                                                )
                                            })
                                            .collect_view(),
                                    ));
                                (
                                    // ComboBox filtering retains non-item
                                    // nodes, including trailing separators.
                                    (first.separator && group_index > 0).then(|| {
                                        html::div()
                                            .attr("role", "separator")
                                            .attr("data-slot", "combobox-separator")
                                            .class(combobox_style().separator().classes())
                                    }),
                                    visible_group.then_some(group_view),
                                )
                            })
                            .collect_view(),
                    )
                    .child(empty.then(|| {
                        html::div()
                            .attr("data-slot", "combobox-empty")
                            .attr("role", "status")
                            .class(combobox_style().empty().classes())
                            .child(self.empty.map_or_else(
                                || "No results found.".into_any(),
                                |empty| empty.run(()),
                            ))
                    }));
                html::div()
                    .node_ref(panel)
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
                                if let Some(render) = self.chip_view {
                                    if let Some(item) = options.with_value(|all| {
                                        all.iter().find(|item| item.value == key).cloned()
                                    }) {
                                        let remove =
                                            Callback::new(move |()| commit(key.clone(), false));
                                        return render.run((item, remove));
                                    }
                                }
                                let text = options.with_value(|all| {
                                    all.iter()
                                        .find(|v| v.value == key)
                                        .map(|v| v.label.clone())
                                        .unwrap_or_else(|| key.clone())
                                });
                                let display = self
                                    .chip
                                    .and_then(|render| {
                                        options.with_value(|all| {
                                            all.iter()
                                                .find(|v| v.value == key)
                                                .map(|item| render.run(item.clone()))
                                        })
                                    })
                                    .unwrap_or_else(|| text.clone().into_any());
                                html::span()
                                    .attr("data-slot", "combobox-chip")
                                    .attr("tabindex", "-1")
                                    .class(combobox_style().chip().classes())
                                    .child((
                                        display,
                                        html::button()
                                            .attr("type", "button")
                                            .attr("data-slot", "combobox-chip-remove")
                                            .attr("data-size", "icon-xs")
                                            .attr("aria-label", format!("Remove {text}"))
                                            .disabled(move || self.disabled.get())
                                            .class(combobox_style().chip_remove().classes())
                                            .on(leptos::ev::click, move |_| {
                                                let index = selected.with_untracked(|keys| keys.iter().position(|item| *item == key)).unwrap_or(0);
                                                commit(key.clone(), false);
                                                queue_microtask(move || {
                                                    let target = root.get_untracked().and_then(|root| {
                                                        let chips = root.query_selector_all("[data-slot=combobox-chip]").ok()?;
                                                        chips.item((index as u32).min(chips.length().saturating_sub(1)))
                                                    }).and_then(|node| node.dyn_into::<leptos::web_sys::HtmlElement>().ok());
                                                    if let Some(chip) = target {
                                                        let _ = chip.focus();
                                                    } else if let Some(input) = input.get_untracked() {
                                                        let _ = input.focus();
                                                    }
                                                });
                                            })
                                            .child(icon(
                                                COMBOBOX_REMOVE,
                                                combobox_style().chip_icon().classes(),
                                            )),
                                    ))
                                    .into_any()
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
            let clear = move || {
                (self.clearable && !text().is_empty()).then(|| {
                    html::button()
                        .r#type("button")
                        .attr("data-slot", "combobox-clear")
                        .attr("data-size", "icon-xs")
                        .attr("aria-label", "Clear")
                        .disabled(move || self.disabled.get())
                        .class(combobox_style().clear().classes())
                        .on(leptos::ev::mousedown, |e| e.prevent_default())
                        .on(leptos::ev::click, move |_| {
                            if self.disabled.get_untracked() {
                                return;
                            }
                            if self.value.is_none() {
                                local.set(Vec::new());
                            }
                            if let Some(change) = self.change {
                                change.run(Vec::new());
                            }
                            query.set(None);
                            active.set(None);
                        })
                        .child(icon(
                            COMBOBOX_REMOVE,
                            combobox_style().chip_icon().classes(),
                        ))
                })
            };
            let trigger = html::button()
                .attr("type", "button")
                .attr("data-slot", "combobox-trigger")
                .attr(
                    "aria-label",
                    format!("Show {} suggestions", label.get_value()),
                )
                .attr("aria-haspopup", "listbox")
                .attr("aria-expanded", move || open.get().to_string())
                .attr("data-pressed", move || open.get().then_some("true"))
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
                        .child((clear, trigger)),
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

#[derive(Clone, Copy)]
struct ComboOpen {
    local: RwSignal<bool>,
    controlled: Option<Signal<bool>>,
    change: Option<Callback<bool>>,
}
impl ComboOpen {
    fn get(self) -> bool {
        self.controlled
            .map_or_else(|| self.local.get(), |v| v.get())
    }
    fn get_untracked(self) -> bool {
        self.controlled
            .map_or_else(|| self.local.get_untracked(), |v| v.get_untracked())
    }
    fn set(self, value: bool) {
        if value == self.get_untracked() {
            return;
        }
        if self.controlled.is_none() {
            self.local.set(value);
        }
        if let Some(change) = self.change {
            change.run(value);
        }
    }
}
#[derive(Clone, Copy)]
struct ComboQuery {
    local: RwSignal<Option<String>>,
    controlled: Option<Signal<String>>,
    change: Option<Callback<String>>,
}
impl ComboQuery {
    fn get(self) -> Option<String> {
        self.controlled
            .map_or_else(|| self.local.get(), |v| Some(v.get()))
    }
    fn get_untracked(self) -> Option<String> {
        self.controlled
            .map_or_else(|| self.local.get_untracked(), |v| Some(v.get_untracked()))
    }
    fn reset(self, text: String) {
        let previous = self.get_untracked().unwrap_or_default();
        if self.controlled.is_none() {
            self.local.set(None);
        }
        if previous != text {
            if let Some(change) = self.change {
                change.run(text);
            }
        }
    }
    fn set(self, value: Option<String>) {
        let previous = self.get_untracked();
        if previous == value
            || (self.controlled.is_some()
                && previous.unwrap_or_default() == value.clone().unwrap_or_default())
        {
            return;
        }
        if self.controlled.is_none() {
            self.local.set(value.clone());
        }
        if let Some(change) = self.change {
            change.run(value.unwrap_or_default());
        }
    }
}

#[leptos::component]
pub fn Combobox(
    #[prop(into)] id: String,
    #[prop(into)] label: String,
    #[prop(optional)] placement: Option<PopupPlacement>,
    #[prop(optional, into)] anchor: Option<String>,
    #[prop(optional, into)] open: Option<Signal<bool>>,
    #[prop(optional)] on_open_change: Option<Callback<bool>>,
    #[prop(optional, into)] query: Option<Signal<String>>,
    #[prop(optional)] on_query_change: Option<Callback<String>>,
    #[prop(optional)] filter: Option<Callback<(ComboBoxOption, String), bool>>,
    #[prop(optional)] chip_content: Option<Callback<ComboBoxOption, AnyView>>,
    #[prop(optional)] chip_view: Option<Callback<(ComboBoxOption, Callback<()>), AnyView>>,
    #[prop(optional)] empty_content: Option<Callback<(), AnyView>>,
    #[prop(optional)] clearable: Option<bool>,
    #[prop(optional)] multiple: Option<bool>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional)] default_value: Option<Vec<String>>,
    #[prop(optional, into)] value: Option<Signal<Vec<String>>>,
    #[prop(optional)] on_change: Option<Callback<Vec<String>>>,
    options: Vec<ComboBoxItem>,
) -> impl IntoView {
    let mut builder = combobox(id, label);
    if let Some(placement) = placement {
        builder = builder.placement(placement);
    }
    if let Some(anchor) = anchor {
        builder = builder.anchor(anchor);
    }
    if let Some(open) = open {
        builder = builder.open(open);
    }
    if let Some(on_open_change) = on_open_change {
        builder = builder.on_open_change(move |a| on_open_change.run(a));
    }
    if let Some(query) = query {
        builder = builder.query(query);
    }
    if let Some(on_query_change) = on_query_change {
        builder = builder.on_query_change(move |a| on_query_change.run(a));
    }
    if let Some(filter) = filter {
        builder = builder.filter(move |a, b| filter.run((a, b)));
    }
    if let Some(chip_content) = chip_content {
        builder = builder.chip_content(move |a| chip_content.run(a));
    }
    if let Some(chip_view) = chip_view {
        builder = builder.chip_view(move |a, b| chip_view.run((a, b)));
    }
    if let Some(empty_content) = empty_content {
        builder = builder.empty_content(move || empty_content.run(()));
    }
    if let Some(clearable) = clearable {
        builder = builder.clearable(clearable);
    }
    if let Some(multiple) = multiple {
        builder = builder.multiple(multiple);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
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
    builder.options(options)
}
