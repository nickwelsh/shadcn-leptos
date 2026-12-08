use super::icons::icon;
use super::icons::{COMMAND_CHECK, COMMAND_SEARCH};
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
pub struct CommandBuilder {
    id: String,
    label: String,
    action: Callback<String>,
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
    }
}
impl CommandBuilder {
    pub fn items(self, items: impl IntoIterator<Item = CommandEntry>) -> impl IntoView {
        let items = StoredValue::new(items.into_iter().collect::<Vec<_>>());
        let query = RwSignal::new(String::new());
        let active = RwSignal::new(0usize);
        let navigating = RwSignal::new(false);
        let input_ref = NodeRef::<html::Input>::new();
        let list_id = format!("{}-list", self.id);
        let ids = StoredValue::new(self.id);
        let matches = Memo::new(move |_| {
            let q = query.get().to_lowercase();
            items.with_value(|all| {
                all.iter()
                    .enumerate()
                    .filter_map(|(i, v)| v.label.to_lowercase().contains(&q).then_some(i))
                    .collect::<Vec<_>>()
            })
        });
        let choose = move |idx: usize| {
            items.with_value(|all| {
                if let Some(v) = all.get(idx) {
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
                matches.with(|v| {
                    v.get(active.get())
                        .map(|i| format!("{}-option-{i}", ids.get_value()))
                })
            })
            .class(command_style().input().classes())
            .on(leptos::ev::input, move |e| {
                query.set(event_target_value(&e));
                active.set(0);
                navigating.set(false);
            })
            .on(leptos::ev::keydown, move |e| {
                let len = matches.with_untracked(Vec::len);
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
                    "Enter" => matches.with_untracked(|v| choose(v[cur])),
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
                matches
                    .get()
                    .into_iter()
                    .enumerate()
                    .map(|(pos, i)| {
                        html::div()
                            .id(format!("{}-option-{i}", ids.get_value()))
                            .attr("role", "menuitem")
                            .attr("data-slot", "command-item")
                            .attr("data-focused", move || {
                                (navigating.get() && active.get() == pos).then_some("true")
                            })
                            .class(command_style().item().classes())
                            .on(leptos::ev::pointermove, move |_| {
                                active.set(pos);
                                navigating.set(true);
                            })
                            .on(leptos::ev::click, move |_| choose(i))
                            .child((
                                items.with_value(|all| all[i].label.clone()),
                                icon(COMMAND_CHECK, command_style().check().classes()),
                            ))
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
