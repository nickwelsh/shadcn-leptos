use std::sync::Arc;

use leptos::{
    attr::{self, custom::custom_attribute},
    ev, html,
    prelude::*,
};
use leptos::{tachys::renderer::dom::Dom, wasm_bindgen::JsCast};
use leptos_aria_list_box::{ListBox, ListBoxOption, ListBoxOptionProps, ListBoxProps};
use leptos_aria_overlay::use_popup_focus;
use leptos_aria_selection::Selection;
use tailwind_variants::tv;

use super::icons::{SELECT_ITEM_CHECK, SELECT_TRIGGER, icon};

tv! {
    pub select_style {
        slots: {
            base: "relative [anchor-scope:--select-trigger] {{select.base}}",
            trigger: "{{select.trigger}} [anchor-name:--select-trigger]",
            value: "{{select.value}}",
            trigger_icon: "{{select.trigger_icon}}",
            popup: "{{select.popup}}",
            list: "{{select.list}}",
            item: "{{select.item}}",
            text: "{{select.text}}",
            indicator: "{{select.indicator}}",
            check: "{{select.check}}",
        },
        variants: {
            size: {
                Default => { trigger: "{{select.size.default}}" },
                Sm => { trigger: "{{select.size.sm}}" },
            },
        },
        defaults: { size: Default },
    }
}

pub use select_style::Size as SelectSize;

/// Start a Select with its stable DOM id and accessible name.
pub fn select(id: impl Into<String>, label: impl Into<String>) -> SelectProps {
    SelectProps::builder()
        .id(id)
        .label(label)
        .options(Vec::new())
        .build()
}

impl SelectProps {
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<Signal<Option<String>>>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(String) + Send + Sync + 'static) -> Self {
        self.on_change = Some(Callback::new(handler));
        self
    }

    pub fn size(mut self, size: SelectSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }

    pub fn class(mut self, class: impl Into<Signal<String>>) -> Self {
        self.class = class.into();
        self
    }

    /// Finish the view with the options in display order.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> impl IntoView {
        self.options = options.into_iter().collect();
        Select(self)
    }
}

#[derive(Clone)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }
}

#[component]
pub fn Select(
    /// A stable DOM id for the trigger, also usable with a native label.
    #[prop(into)]
    id: String,
    #[prop(into)] label: String,
    options: Vec<SelectOption>,
    #[prop(optional, into)] name: Option<String>,
    #[prop(default = "Select…".into(), into)] placeholder: String,
    #[prop(optional, into)] default_value: Option<String>,
    #[prop(optional, into)] value: Option<Signal<Option<String>>>,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(default = SelectSize::Default)] size: SelectSize,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: Signal<String>,
) -> impl IntoView {
    let options: Arc<[SelectOption]> = options.into();
    let local = RwSignal::new(default_value.clone());
    let selected = value.unwrap_or_else(|| local.into());
    let focused = RwSignal::new(None::<String>);
    let open = RwSignal::new(false);
    let root = NodeRef::<html::Div>::new();
    let trigger = NodeRef::<html::Button>::new();
    let list_id = format!("{id}-listbox");
    let styles = select_style().size(size);

    // Aria press handlers can stop pointerdown before it bubbles to the document.
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let Some(document_root) = document().document_element() else {
            return;
        };
        let listener = Dom::add_event_listener_use_capture(
            &document_root,
            "pointerdown",
            Box::new(move |event| {
                if let Some(root) = root.get_untracked() {
                    if !root.contains(
                        event
                            .unchecked_ref::<leptos::web_sys::Event>()
                            .target()
                            .as_ref()
                            .and_then(|target| target.dyn_ref()),
                    ) {
                        open.set(false);
                    }
                }
            }),
        );
        on_cleanup(move || drop(listener));
    });
    use_popup_focus(
        root,
        trigger,
        open.into(),
        "[role=option][data-focused=true], [role=listbox]:not(:has([data-focused=true]))",
    );
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        focused.track();
        queue_microtask(move || {
            if let Some(item) = root
                .get_untracked()
                .and_then(|el| {
                    el.query_selector("[role=option][data-focused=true]")
                        .ok()
                        .flatten()
                })
                .and_then(|el| el.dyn_into::<leptos::web_sys::HtmlElement>().ok())
            {
                let _ = item.focus();
            }
        });
    });
    Effect::new(move |_| {
        if disabled.get() {
            open.set(false);
        }
    });

    let show = {
        let options = options.clone();
        move |backwards: bool| {
            if disabled.get_untracked() {
                return;
            }
            let current = selected.get_untracked();
            let mut enabled = options.iter().filter(|item| !item.disabled);
            let initial = options
                .iter()
                .find(|item| !item.disabled && Some(&item.value) == current.as_ref())
                .or_else(|| {
                    if backwards {
                        enabled.next_back()
                    } else {
                        enabled.next()
                    }
                });
            focused.set(initial.map(|item| item.value.clone()));
            open.set(true);
        }
    };
    let selected_label = Memo::new({
        let options = options.clone();
        move |_| {
            selected.with(|key| {
                options
                    .iter()
                    .find(|item| Some(&item.value) == key.as_ref())
                    .map(|item| item.label.clone())
            })
        }
    });
    let popup = {
        let list_id = list_id.clone();
        let label = label.clone();
        let styles = styles.clone();
        move || {
            open.get().then(|| {
                let typeahead = label_search(options.clone(), focused);
                let options = options.clone();
                let item_styles = styles.clone();
                let list = ListBox(
                    ListBoxProps::builder()
                        .id(list_id.clone())
                        .focused_key(focused)
                        .class(styles.list().classes())
                        .selection(Signal::derive(move || {
                            Selection::Keys(selected.get().into_iter().collect())
                        }))
                        .on_change(Box::new(move |selection| {
                            if let Selection::Keys(keys) = selection {
                                if let Some(key) = keys.iter().next() {
                                    if value.is_none() {
                                        local.set(Some(key.clone()));
                                    }
                                    if let Some(callback) = on_change {
                                        callback.run(key.clone());
                                    }
                                }
                            }
                        }))
                        .children(Children::to_children(move || {
                            options
                                .iter()
                                .map(|item| select_option(item, &item_styles, selected, open))
                                .collect_view()
                        }))
                        .build(),
                )
                .add_any_attr(attr::aria_label(label.clone()))
                .add_any_attr(custom_attribute("data-slot", "select-list"));
                html::div()
                    .attr("data-slot", "select-content")
                    .attr("data-placement", "bottom")
                    .class(styles.popup().classes())
                    .on(ev::capture(ev::keydown), typeahead)
                    .on(ev::keydown, move |event| match event.key().as_str() {
                        "Enter" | " " | "Escape" => {
                            event.stop_propagation();
                            event.prevent_default();
                            open.set(false);
                        }
                        "Tab" => {
                            if let Some(button) = trigger.get_untracked() {
                                let _ = button.focus();
                            }
                            open.set(false);
                        }
                        _ => {}
                    })
                    .child(list)
            })
        }
    };

    let open_on_click = show.clone();
    let button = html::button()
        .id(id)
        .node_ref(trigger)
        .r#type("button")
        .attr("data-slot", "select-trigger")
        .attr("data-size", size.as_str())
        .attr("role", "combobox")
        .attr("aria-label", label)
        .attr("aria-haspopup", "listbox")
        .attr("aria-controls", move || open.get().then(|| list_id.clone()))
        .attr("aria-expanded", move || open.get().to_string())
        .attr("data-placeholder", move || {
            selected_label.get().is_none().then_some("")
        })
        .disabled(move || disabled.get())
        .class(styles.trigger().classes())
        .on(ev::click, move |_| {
            if open.get_untracked() {
                open.set(false);
            } else {
                open_on_click(false);
            }
        })
        .on(ev::keydown, move |event| {
            if matches!(event.key().as_str(), "ArrowUp" | "ArrowDown") {
                event.prevent_default();
                show(event.key() == "ArrowUp");
            }
        })
        .child(
            html::span()
                .attr("data-slot", "select-value")
                .class(styles.value().classes())
                .child(move || selected_label.get().unwrap_or_else(|| placeholder.clone())),
        )
        .child(icon(SELECT_TRIGGER, styles.trigger_icon().classes()));

    let input = name.map(|name| {
        let node = NodeRef::<html::Input>::new();
        node.on_load(move |input| {
            if let Some(form) = input.form() {
                let listener = Dom::add_event_listener(
                    &form,
                    "reset",
                    Box::new(move |event| {
                        let initial = default_value.clone();
                        queue_microtask(move || {
                            if !event
                                .unchecked_ref::<leptos::web_sys::Event>()
                                .default_prevented()
                            {
                                local.try_set(initial);
                            }
                        });
                    }),
                );
                on_cleanup(move || drop(listener));
            }
        });
        html::input()
            .node_ref(node)
            .r#type("hidden")
            .name(name)
            .disabled(move || disabled.get() || selected.get().is_none())
            .value(move || selected.get().unwrap_or_default())
    });
    html::div()
        .attr("data-slot", "select")
        .node_ref(root)
        .class(move || styles.base().class(class.get()).classes())
        .child(button)
        .child(popup)
        .child(input)
}

fn select_option(
    item: &SelectOption,
    styles: &select_style::Props,
    selected: Signal<Option<String>>,
    open: RwSignal<bool>,
) -> impl IntoView + use<> {
    let styles = styles.clone();

    let key = item.value.clone();
    let label = item.label.clone();
    let disabled = item.disabled;
    let hovered = key.clone();
    let focused = expect_context::<leptos_aria_list_box::ListBoxContext>().focused_key;
    ListBoxOption(
        ListBoxOptionProps::builder()
            .value(item.value.clone())
            .is_disabled(disabled)
            .class(styles.item().classes())
            .children(Children::to_children(move || {
                (
                    html::span().class(styles.text().classes()).child(label),
                    html::span()
                        .class(styles.indicator().classes())
                        .hidden(move || selected.with(|v| v.as_ref() != Some(&key)))
                        .child(icon(SELECT_ITEM_CHECK, styles.check().classes())),
                )
            }))
            .build(),
    )
    .add_any_attr(custom_attribute("data-slot", "select-item"))
    .add_any_attr(attr::tabindex("-1"))
    .add_any_attr(leptos::tachys::html::event::on(
        ev::pointermove,
        move |_| {
            if !disabled && focused.with_untracked(|v| v.as_ref() != Some(&hovered)) {
                focused.set(Some(hovered.clone()));
            }
        },
    ))
    .add_any_attr(leptos::tachys::html::event::on(ev::click, move |_| {
        if !disabled {
            open.set(false);
        }
    }))
}

/// The list-box primitive searches its keys. Form values can differ from the text users see.
fn label_search(
    options: Arc<[SelectOption]>,
    focused: RwSignal<Option<String>>,
) -> impl FnMut(leptos::web_sys::KeyboardEvent) {
    let mut prefix = String::new();
    let mut last = 0.0;
    move |event| {
        let key = event.key();
        if key == " "
            || key.chars().count() != 1
            || event.ctrl_key()
            || event.meta_key()
            || event.alt_key()
        {
            return;
        }
        event.prevent_default();
        event.stop_propagation();
        if event.time_stamp() - last > 500.0 {
            prefix.clear();
        }
        last = event.time_stamp();
        let letter = key.to_lowercase();
        let cycle = prefix == letter;
        if !cycle {
            prefix.push_str(&letter);
        }
        let current = focused.get_untracked();
        let start = options
            .iter()
            .position(|item| Some(&item.value) == current.as_ref())
            .map_or(0, |i| i + usize::from(cycle || prefix == letter));
        if let Some(item) = options
            .iter()
            .cycle()
            .skip(start)
            .take(options.len())
            .find(|item| !item.disabled && item.label.to_lowercase().starts_with(&prefix))
        {
            focused.set(Some(item.value.clone()));
        }
    }
}
