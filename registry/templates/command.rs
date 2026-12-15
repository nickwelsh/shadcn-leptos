use super::icons::icon;
use super::icons::{COMMAND_CHECK, COMMAND_SEARCH};
use leptos::wasm_bindgen::JsCast;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub command_style {
        slots: {
            base: "{{command.Command.div1}}",
            input: "{{command.CommandInput.Input1}}",
            list: "{{command.CommandList.Menu1}}",
            item: "{{command.CommandItem.MenuItem1}}",
            empty: "{{command.CommandEmpty.div1}}",
            wrapper: "{{command.CommandInput.SearchField1}}",
            group: "{{input-group.InputGroup.Group1}} {{command.CommandInput.InputGroup1}}",
            addon: "{{input-group.InputGroupAddon.div1}} {{input-group.inputGroupAddonVariants.align.inline-start}}",
            icon: "{{command.CommandInput.IconPlaceholder1}}",
            check: "{{command.CommandItem.IconPlaceholder1}}",
            entries_group: "{{command.CommandGroup.MenuSection1}}",
            separator: "{{command.CommandSeparator.Separator1}}",
            shortcut: "{{command.CommandShortcut.span1}}",
            dialog: "{{command.CommandDialog.Dialog1}}",
        },
    }
}

#[derive(Clone)]
pub struct CommandEntry {
    pub value: String,
    pub label: String,
}
impl CommandEntry {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// Rich command data. Keep CommandEntry's original two-field literal API.
#[derive(Clone)]
pub struct CommandItem {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub group: Option<String>,
    pub separator: bool,
    pub shortcut: Option<String>,
    pub content: Option<Callback<(), AnyView>>,
}
impl CommandItem {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            group: None,
            separator: false,
            shortcut: None,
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
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }
    /// Replace visible content; `label` remains the accessible and searchable text.
    pub fn content(mut self, content: impl Fn() -> AnyView + Send + Sync + 'static) -> Self {
        self.content = Some(Callback::new(move |()| content()));
        self
    }
}
impl From<CommandEntry> for CommandItem {
    fn from(entry: CommandEntry) -> Self {
        Self::new(entry.value, entry.label)
    }
}
pub struct CommandBuilder {
    id: String,
    label: String,
    action: Callback<String>,
    locale: Option<String>,
    filter: Option<Callback<(CommandItem, String), bool>>,
}
pub fn command(
    id: impl Into<String>,
    label: impl Into<String>,
    action: impl Fn(String) + Send + Sync + 'static,
) -> CommandBuilder {
    CommandBuilder {
        id: id.into(),
        label: label.into(),
        action: Callback::new(action),
        locale: None,
        filter: None,
    }
}
impl CommandBuilder {
    /// Locale used by Intl.Collator's base-sensitive search (browser locale by default).
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }
    /// Override search, including matching keywords or application-specific ranking policy.
    pub fn filter(
        mut self,
        filter: impl Fn(CommandItem, String) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.filter = Some(Callback::new(move |(item, query)| filter(item, query)));
        self
    }
    pub fn items(self, items: impl IntoIterator<Item = CommandEntry>) -> impl IntoView {
        self.entries(items.into_iter().map(CommandItem::from))
    }
    pub fn entries(self, items: impl IntoIterator<Item = CommandItem>) -> impl IntoView {
        let items = StoredValue::new(items.into_iter().collect::<Vec<_>>());
        let query = RwSignal::new(String::new());
        let active = RwSignal::new(0usize);
        let navigating = RwSignal::new(false);
        let input_ref = NodeRef::<html::Input>::new();
        let list_id = format!("{}-list", self.id);
        let ids = StoredValue::new(self.id);
        let locale = StoredValue::new(self.locale);
        let matches = Memo::new(move |_| {
            let q = query.get();
            items.with_value(|all| {
                all.iter()
                    .enumerate()
                    .filter_map(|(i, v)| {
                        self.filter
                            .map_or_else(
                                || {
                                    locale.with_value(|locale| {
                                        command_contains(&v.label, &q, locale.as_deref())
                                    })
                                },
                                |filter| filter.run((v.clone(), q.clone())),
                            )
                            .then_some(i)
                    })
                    .collect::<Vec<_>>()
            })
        });
        let enabled = Memo::new(move |_| {
            matches
                .get()
                .into_iter()
                .filter(|i| items.with_value(|all| !all[*i].disabled))
                .collect::<Vec<_>>()
        });
        let choose = move |idx: usize| {
            items.with_value(|all| {
                if let Some(v) = all.get(idx).filter(|v| !v.disabled) {
                    self.action.run(v.value.clone());
                }
            })
        };
        let input = html::input()
            .node_ref(input_ref)
            .attr("data-slot", "command-input")
            .attr("type", "search")
            .attr("autocomplete", "off")
            .attr("spellcheck", "false")
            .attr("aria-autocomplete", "list")
            .attr("aria-label", self.label.clone())
            .attr("aria-controls", list_id.clone())
            .attr("aria-activedescendant", move || {
                navigating
                    .get()
                    .then(|| {
                        enabled.with(|v| {
                            v.get(active.get())
                                .map(|i| format!("{}-option-{i}", ids.get_value()))
                        })
                    })
                    .flatten()
            })
            .class(command_style().input().classes())
            .on(leptos::ev::input, move |e| {
                query.set(event_target_value(&e));
                active.set(0);
                // Autocomplete virtually focuses the first enabled result for
                // forward typing (including IME), but clears focus on edits
                // such as deletion and paste for screen-reader announcements.
                if let Some(event) = e.dyn_ref::<leptos::web_sys::InputEvent>() {
                    let kind = event.input_type();
                    if matches!(
                        kind.as_str(),
                        "insertText" | "insertCompositionText" | "insertFromComposition"
                    ) {
                        navigating.set(true);
                    } else if kind.contains("insert")
                        || kind.contains("delete")
                        || kind.contains("history")
                    {
                        navigating.set(false);
                    }
                }
            })
            .on(leptos::ev::keydown, move |e| {
                let len = enabled.with_untracked(Vec::len);
                if len == 0 {
                    return;
                }
                let cur = active.get_untracked();
                match e.key().as_str() {
                    "ArrowDown" => active.set(if navigating.get_untracked() {
                        (cur + 1) % len
                    } else {
                        0
                    }),
                    "ArrowUp" => active.set(if navigating.get_untracked() {
                        (cur + len - 1) % len
                    } else {
                        len - 1
                    }),
                    "Home" => active.set(0),
                    "End" => active.set(len - 1),
                    "Enter" => enabled.with_untracked(|v| {
                        if let Some(i) = v.get(cur) {
                            choose(*i);
                        }
                    }),
                    _ => return,
                }
                navigating.set(true);
                e.prevent_default();
            });
        let list = html::div()
            .id(list_id)
            .attr("data-slot", "command-list")
            .attr("role", "menu")
            .attr("aria-label", self.label)
            .class(command_style().list().classes())
            .child(move || {
                let indices = matches.get();
                indices
                    .chunk_by(|a, b| items.with_value(|all| all[*a].group == all[*b].group))
                    .enumerate()
                    .map(|(group_index, group)| {
                        let first = items.with_value(|all| all[group[0]].clone());
                        let heading = first.group.clone();
                        (
                            (first.separator && group_index > 0).then(|| {
                                html::div()
                                    .attr("role", "separator")
                                    .attr("data-slot", "command-separator")
                                    .class(command_style().separator().classes())
                            }),
                            html::div()
                                .attr("role", heading.as_ref().map(|_| "group"))
                                .attr("aria-label", heading.clone())
                                .attr("data-slot", "command-group")
                                .class(if heading.is_some() {
                                    command_style().entries_group().classes()
                                } else {
                                    "contents".into()
                                })
                                .child((
                                    heading.map(|label| {
                                        html::div()
                                            .attr("data-slot", "command-group-heading")
                                            .attr("cmdk-group-heading", "")
                                            .child(label)
                                    }),
                                    group
                                        .iter()
                                        .copied()
                                        .enumerate()
                                        .map(|(group_pos, i)| {
                                            let entry = items.with_value(|all| all[i].clone());
                                            let pos = enabled
                                                .with(|all| all.iter().position(|idx| *idx == i));
                                            let option = html::div()
                                                .id(format!("{}-option-{i}", ids.get_value()))
                                                .attr("role", "menuitem")
                                                .attr("data-slot", "command-item")
                                                .attr("aria-label", entry.label.clone())
                                                .attr("aria-disabled", entry.disabled.to_string())
                                                .attr(
                                                    "data-disabled",
                                                    entry.disabled.then_some("true"),
                                                )
                                                .attr("data-focused", move || {
                                                    (navigating.get() && Some(active.get()) == pos)
                                                        .then_some("true")
                                                })
                                                .class(command_style().item().classes())
                                                .on(leptos::ev::pointermove, move |_| {
                                                    if let Some(pos) = pos {
                                                        active.set(pos);
                                                        navigating.set(true);
                                                    }
                                                })
                                                .on(leptos::ev::click, move |_| choose(i))
                                                .child((
                                                    entry.content.map_or_else(
                                                        || entry.label.into_any(),
                                                        |content| content.run(()),
                                                    ),
                                                    entry.shortcut.map(|shortcut| {
                                                        html::span()
                                                            .attr("data-slot", "command-shortcut")
                                                            .class(
                                                                command_style()
                                                                    .shortcut()
                                                                    .classes(),
                                                            )
                                                            .child(shortcut)
                                                    }),
                                                    icon(
                                                        COMMAND_CHECK,
                                                        command_style().check().classes(),
                                                    ),
                                                ));
                                            (
                                                (entry.separator && group_pos > 0).then(|| {
                                                    html::div()
                                                        .attr("role", "separator")
                                                        .attr("data-slot", "command-separator")
                                                        .class(
                                                            command_style().separator().classes(),
                                                        )
                                                }),
                                                option,
                                            )
                                        })
                                        .collect_view(),
                                )),
                        )
                    })
                    .collect_view()
            });
        html::div()
            .attr("data-slot", "command")
            .class(command_style().base().classes())
            .child((
                html::div()
                    .attr("role", "search")
                    .attr("data-slot", "command-input-wrapper")
                    .class(command_style().wrapper().classes())
                    .child(
                        html::div()
                            .attr("data-slot", "input-group")
                            .attr("role", "group")
                            .class(command_style().group().classes())
                            .child((
                                input,
                                html::div()
                                    .attr("role", "group")
                                    .attr("data-slot", "input-group-addon")
                                    .attr("data-align", "inline-start")
                                    .class(command_style().addon().classes())
                                    .on(leptos::ev::click, move |_| {
                                        if let Some(input) = input_ref.get_untracked() {
                                            let _ = input.focus();
                                        }
                                    })
                                    .child(icon(COMMAND_SEARCH, command_style().icon().classes())),
                            )),
                    ),
                list,
                html::div()
                    .attr("data-slot", "command-empty")
                    .attr("role", "status")
                    .hidden(move || !matches.get().is_empty())
                    .class(command_style().empty().classes())
                    .child("No results found."),
            ))
    }
}
pub use super::dialog::dialog as command_dialog;

/// A palette with its own named heading and description. The existing
/// `command_dialog` alias remains available for arbitrary dialog composition.
pub fn command_palette(
    open: RwSignal<bool>,
    id: impl Into<String>,
    heading: impl Into<String>,
    description: impl Into<String>,
    child: impl IntoView + 'static,
) -> impl IntoView {
    let id = id.into();
    let heading_id = format!("{id}-heading");
    let description_id = format!("{id}-description");
    super::dialog::modal_surface(
        open,
        String::new(),
        "dialog",
        "dialog-overlay",
        super::dialog::dialog_style().overlay().classes(),
        true,
    )
    .attr("aria-label", None::<String>)
    .attr("aria-labelledby", heading_id.clone())
    .attr("aria-describedby", description_id.clone())
    .child(
        html::div()
            .attr("data-slot", "dialog-content")
            .class(tailwind_variants::cn!(
                super::dialog::dialog_style().base().classes(),
                command_style().dialog().classes()
            ))
            .child((
                html::header().class("sr-only").child((
                    html::h2().id(heading_id).child(heading.into()),
                    html::p().id(description_id).child(description.into()),
                )),
                child,
                super::dialog::icon_close(
                    open,
                    "dialog-close",
                    super::dialog::dialog_style().close().classes(),
                ),
            )),
    )
}

fn command_contains(text: &str, query: &str, locale: Option<&str>) -> bool {
    if query.is_empty() {
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        use leptos::wasm_bindgen::JsValue;
        use leptos::web_sys::js_sys::{Array, Intl::Collator, Object, Reflect};
        let locales = Array::new();
        if let Some(locale) = locale {
            locales.push(&locale.into());
        }
        let options = Object::new();
        let _ = Reflect::set(&options, &"usage".into(), &"search".into());
        let _ = Reflect::set(&options, &"sensitivity".into(), &"base".into());
        let compare = Collator::new(&locales, &options).compare();
        // Compare Unicode boundaries rather than byte or UTF-16 slices; this
        // also handles decomposed accents and collation expansions.
        let boundaries = text
            .char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(text.len()))
            .collect::<Vec<_>>();
        for (start_pos, start) in boundaries.iter().enumerate() {
            for end in boundaries.iter().skip(start_pos + 1) {
                if compare
                    .call2(
                        &JsValue::UNDEFINED,
                        &text[*start..*end].into(),
                        &query.into(),
                    )
                    .ok()
                    .and_then(|v| v.as_f64())
                    == Some(0.)
                {
                    return true;
                }
            }
        }
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = locale;
        text.to_lowercase().contains(&query.to_lowercase())
    }
}

#[leptos::component]
pub fn Command(
    #[prop(into)] id: String,
    #[prop(into)] label: String,
    action: Callback<String>,
    #[prop(optional, into)] locale: Option<String>,
    #[prop(optional)] filter: Option<Callback<(CommandItem, String), bool>>,
    entries: Vec<CommandItem>,
) -> impl IntoView {
    let mut builder = command(id, label, move |a| action.run(a));
    if let Some(locale) = locale {
        builder = builder.locale(locale);
    }
    if let Some(filter) = filter {
        builder = builder.filter(move |a, b| filter.run((a, b)));
    }
    builder.entries(entries)
}

#[leptos::component]
pub fn CommandPalette(
    open: RwSignal<bool>,
    #[prop(into)] id: String,
    #[prop(into)] heading: String,
    #[prop(into)] description: String,
    child: AnyView,
) -> impl IntoView {
    command_palette(open, id, heading, description, child)
}
