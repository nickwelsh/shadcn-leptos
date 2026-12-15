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

use super::icons::{
    ACCORDION_COLLAPSE, ACCORDION_EXPAND, COMMAND_SEARCH, SELECT_ITEM_CHECK, SELECT_TRIGGER, icon,
};
pub use super::preview_portal::{PopupAlign, PopupPlacement, PopupSide};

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
            group: "{{select.SelectGroup.ListBoxSectionPrimitive1}}",
            label: "{{select.SelectLabel.HeaderPrimitive1}}",
            separator: "{{select.SelectSeparator.SeparatorPrimitive1}}",
            empty: "{{select.SelectEmpty.div1}}",
            search_wrapper: "{{select.SelectInput.SearchField1}}",
            search_group: "{{input-group.InputGroup.Group1}}",
            search_input: "{{input.Input.InputPrimitive1}} {{input-group.InputGroupInput.Input1}} {{select.SelectInput.InputGroupInput1}}",
            search_addon: "{{input-group.InputGroupAddon.div1}} {{input-group.inputGroupAddonVariants.align.inline-start}}",
            search_icon: "{{select.SelectInput.IconPlaceholder1}}",
            scroll_up: "{{base-select.SelectScrollUpButton.SelectPrimitive_ScrollUpArrow1}} absolute",
            scroll_down: "{{base-select.SelectScrollDownButton.SelectPrimitive_ScrollDownArrow1}} absolute",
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
    pub fn open(mut self, open: impl Into<Signal<bool>>) -> Self {
        self.open = Some(open.into());
        self
    }
    pub fn on_open_change(mut self, f: impl Fn(bool) + Send + Sync + 'static) -> Self {
        self.on_open_change = Some(Callback::new(f));
        self
    }
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = Some(placement);
        self
    }
    pub fn multiple(mut self, enabled: bool) -> Self {
        self.multiple = enabled;
        self
    }
    pub fn searchable(mut self, enabled: bool) -> Self {
        self.searchable = enabled;
        self
    }
    pub fn scroll_controls(mut self, enabled: bool) -> Self {
        self.scroll_controls = enabled;
        self
    }
    pub fn default_values(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.default_values = values.into_iter().map(Into::into).collect();
        self
    }
    pub fn values(mut self, values: impl Into<Signal<Vec<String>>>) -> Self {
        self.values = Some(values.into());
        self
    }
    pub fn on_values_change(mut self, f: impl Fn(Vec<String>) + Send + Sync + 'static) -> Self {
        self.on_values_change = Some(Callback::new(f));
        self
    }
    pub fn trigger_content(mut self, f: impl Fn() -> AnyView + Send + Sync + 'static) -> Self {
        self.trigger_content = Some(Callback::new(move |()| f()));
        self
    }
    pub fn value_content(
        mut self,
        f: impl Fn(Vec<String>) -> AnyView + Send + Sync + 'static,
    ) -> Self {
        self.value_content = Some(Callback::new(f));
        self
    }
    /// Replace list children inside the existing ListBox context. Custom
    /// ListBoxOption children retain the primitive's selection and keyboard behavior.
    pub fn list_content(mut self, f: impl Fn() -> AnyView + Send + Sync + 'static) -> Self {
        self.list_content = Some(Callback::new(move |()| f()));
        self
    }
    pub fn empty_content(mut self, f: impl Fn() -> AnyView + Send + Sync + 'static) -> Self {
        self.empty_content = Some(Callback::new(move |()| f()));
        self
    }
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
    /// Rich collection alternative; the flat `options` API remains unchanged.
    pub fn items(mut self, items: impl IntoIterator<Item = SelectItem>) -> impl IntoView {
        self.entries = Some(items.into_iter().collect());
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

/// Extended collection entry without changing the original SelectOption fields.
/// In `view!`, use `<SelectItem slot value="key" label="Label"/>` inside `Select`.
#[slot]
#[derive(Clone)]
pub struct SelectItem {
    #[prop(into)]
    pub value: String,
    #[prop(into)]
    pub label: String,
    #[prop(optional)]
    pub disabled: bool,
    #[prop(optional, into)]
    pub group: Option<String>,
    #[prop(optional)]
    pub separator: bool,
    #[prop(optional)]
    pub content: Option<Callback<(), AnyView>>,
}

impl SelectItem {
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
impl From<SelectOption> for SelectItem {
    fn from(item: SelectOption) -> Self {
        Self::new(item.value, item.label).disabled(item.disabled)
    }
}

#[component]
pub fn Select(
    /// A stable DOM id for the trigger, also usable with a native label.
    #[prop(into)]
    id: String,
    #[prop(into)] label: String,
    #[prop(optional)] options: Vec<SelectOption>,
    #[prop(optional)] entries: Option<Vec<SelectItem>>,
    #[prop(optional)] select_item: Vec<SelectItem>,
    #[prop(optional, into)] name: Option<String>,
    #[prop(default = "Select…".into(), into)] placeholder: String,
    #[prop(optional, into)] default_value: Option<String>,
    #[prop(optional, into)] value: Option<Signal<Option<String>>>,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] multiple: bool,
    #[prop(optional)] searchable: bool,
    #[prop(optional)] scroll_controls: bool,
    #[prop(optional)] default_values: Vec<String>,
    #[prop(optional, into)] values: Option<Signal<Vec<String>>>,
    #[prop(optional)] on_values_change: Option<Callback<Vec<String>>>,
    #[prop(optional)] trigger_content: Option<Callback<(), AnyView>>,
    #[prop(optional)] value_content: Option<Callback<Vec<String>, AnyView>>,
    #[prop(optional)] list_content: Option<Callback<(), AnyView>>,
    #[prop(optional)] empty_content: Option<Callback<(), AnyView>>,
    #[prop(optional)] placement: Option<PopupPlacement>,
    #[prop(optional, into)] open: Option<Signal<bool>>,
    #[prop(optional)] on_open_change: Option<Callback<bool>>,
    #[prop(default = SelectSize::Default)] size: SelectSize,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: Signal<String>,
) -> impl IntoView {
    let options: Arc<[SelectItem]> = entries
        .unwrap_or_else(|| {
            if select_item.is_empty() {
                options.into_iter().map(SelectItem::from).collect()
            } else {
                select_item
            }
        })
        .into();
    let local = RwSignal::new(default_value.clone());
    let selected = value.unwrap_or_else(|| local.into());
    let local_values = RwSignal::new(default_values.clone());
    let selected_values = values.unwrap_or_else(|| local_values.into());
    let keys = Signal::derive(move || {
        if multiple {
            selected_values.get()
        } else {
            selected.get().into_iter().collect()
        }
    });
    let query = RwSignal::new(String::new());
    let focused = RwSignal::new(None::<String>);
    let pointer_modality = StoredValue::new(true);
    let open = SelectOpen {
        local: RwSignal::new(false),
        controlled: open,
        change: on_open_change,
    };
    let root = NodeRef::<html::Div>::new();
    let trigger = NodeRef::<html::Button>::new();
    let search = NodeRef::<html::Input>::new();
    let viewport = NodeRef::<html::Div>::new();
    let panel = NodeRef::<html::Div>::new();
    {
        let placement = placement.unwrap_or_else(|| PopupPlacement {
            side_offset: if {{intent_ui}} { 8.0 } else { PopupPlacement::default().side_offset },
            ..Default::default()
        });
        Effect::new(move |_| {
            if !open.get() {
                return;
            }
            let Some(loaded_panel) = panel.get() else {
                return;
            };
            let Some(loaded_trigger) = trigger.get_untracked() else {
                return;
            };
            let measure = move || {
                let _ = leptos::web_sys::HtmlElement::style(&loaded_panel).set_property(
                    "width",
                    &format!("{}px", loaded_trigger.get_bounding_client_rect().width()),
                );
                if scroll_controls {
                    super::preview_portal::position_popup_device_pixels(
                        &loaded_trigger,
                        &loaded_panel,
                        placement,
                    );
                } else {
                    super::preview_portal::position_popup(
                        &loaded_trigger,
                        &loaded_panel,
                        placement,
                    );
                }
            };
            measure();
            let callback =
                leptos::wasm_bindgen::closure::Closure::wrap(Box::new(measure) as Box<dyn FnMut()>);
            if let Ok(observer) =
                leptos::web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref())
            {
                if let Some(trigger) = trigger.get_untracked() {
                    observer.observe(&trigger);
                }
                if let Some(panel) = panel.get_untracked() {
                    observer.observe(&panel);
                }
                let listener = callback.as_ref().unchecked_ref();
                let _ =
                    window().add_event_listener_with_callback_and_bool("scroll", listener, true);
                let _ = window().add_event_listener_with_callback("resize", listener);
                let resources = StoredValue::new_local((observer, callback));
                on_cleanup(move || {
                    resources.with_value(|(observer, callback)| {
                        observer.disconnect();
                        let listener = callback.as_ref().unchecked_ref();
                        let _ = window()
                            .remove_event_listener_with_callback_and_bool("scroll", listener, true);
                        let _ = window().remove_event_listener_with_callback("resize", listener);
                    });
                });
            }
        });
    }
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
    // Restore interactivity before the popup focus hook returns to the trigger,
    // including when a parent closes a controlled Select programmatically.
    Effect::new(move |_| {
        if !open.get() {
            if let Some(button) = trigger.get() {
                let _ = button.remove_attribute("inert");
            }
        }
    });
    use_popup_focus(
        root,
        trigger,
        Signal::derive(move || open.get()),
        if searchable {
            "[data-slot=select-input]"
        } else {
            "[role=option][data-focused=true], [role=listbox]:not(:has([data-focused=true]))"
        },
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
                if !searchable {
                    let options = leptos::web_sys::FocusOptions::new();
                    options.set_prevent_scroll(true);
                    let _ = item.focus_with_options(&options);
                }
                // Native focus may scroll the document and does not reveal
                // virtual focus. Scroll only the option's collection ancestors.
                let mut ancestor = item.parent_element();
                while let Some(element) = ancestor {
                    if element.get_attribute("data-slot").as_deref() == Some("select-content") {
                        break;
                    }
                    ancestor = element.parent_element();
                    let Some(scroller) = element.dyn_ref::<leptos::web_sys::HtmlElement>() else {
                        continue;
                    };
                    let target = item.get_bounding_client_rect();
                    let view = scroller.get_bounding_client_rect();
                    for (start, end, overflow, property) in [
                        (
                            target.left() - view.left(),
                            target.right() - view.right(),
                            scroller.client_width() > 0
                                && scroller.scroll_width() > scroller.client_width(),
                            "scrollLeft",
                        ),
                        (
                            target.top() - view.top(),
                            target.bottom() - view.top() - f64::from(scroller.client_height()),
                            scroller.client_height() > 0
                                && scroller.scroll_height() > scroller.client_height(),
                            "scrollTop",
                        ),
                    ] {
                        if overflow && (start < 0.0 || end > 0.0) {
                            let delta = if start.abs() <= end.abs() { start } else { end };
                            // CSSOM scroll offsets are doubles. These web-sys
                            // bindings truncate them, shifting narrow labels.
                            let property = property.into();
                            let current =
                                leptos::web_sys::js_sys::Reflect::get(scroller, &property)
                                    .expect("scroll offset exists")
                                    .as_f64()
                                    .expect("scroll offset is numeric");
                            let _ = leptos::web_sys::js_sys::Reflect::set(
                                scroller,
                                &property,
                                &(current + delta).into(),
                            );
                        }
                    }
                }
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
        move |backwards: bool, focus_edge: bool| {
            if disabled.get_untracked() {
                return;
            }
            query.set(String::new());
            let current = keys.get_untracked().first().cloned();
            let mut enabled = options.iter().filter(|item| !item.disabled);
            let initial = options
                .iter()
                .find(|item| !item.disabled && Some(&item.value) == current.as_ref())
                .or_else(|| {
                    if !focus_edge {
                        None
                    } else if backwards {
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
            keys.with(|keys| {
                let labels = options
                    .iter()
                    .filter(|item| keys.contains(&item.value))
                    .map(|item| item.label.clone())
                    .collect::<Vec<_>>();
                (!labels.is_empty()).then(|| labels.join(", "))
            })
        }
    });
    let popup = {
        let list_id = list_id.clone();
        let label = label.clone();
        let styles = styles.clone();
        move || {
            open.get().then(|| {
                let search_context = StoredValue::new(None::<leptos_aria_list_box::ListBoxContext>);
                let forward_search = RwSignal::new(false);
                let focus_search_result = move || {
                    queue_microtask(move || {
                        search_context.with_value(|context| {
                            if let Some(context) = context {
                                context.focus_first();
                            }
                        });
                    });
                };
                let mut typeahead = label_search(options.clone(), focused, search_context);
                let options = options.clone();
                let item_styles = styles.clone();
                let empty_options = options.clone();
                let is_empty = Signal::derive(move || {
                    let q = query.get().to_lowercase();
                    list_content.is_none()
                        && empty_options
                            .iter()
                            .all(|item| !item.label.to_lowercase().contains(&q))
                });
                let click_list_id = list_id.clone();
                let list = ListBox(
                    ListBoxProps::builder()
                        .id(list_id.clone())
                        .focused_key(focused)
                        .is_multiple(multiple)
                        .class(if scroll_controls {
                            tailwind_variants::cn!(
                                styles.list().classes(),
                                "max-h-none overflow-visible"
                            )
                        } else {
                            styles.list().classes()
                        })
                        .selection(Signal::derive(move || {
                            Selection::Keys(keys.get().into_iter().collect())
                        }))
                        .on_change(Box::new(move |selection| {
                            if let Selection::Keys(keys) = selection {
                                if disabled.get_untracked() {
                                    return;
                                }
                                if multiple {
                                    let mut next = keys.iter().cloned().collect::<Vec<_>>();
                                    next.sort();
                                    if values.is_none() {
                                        local_values.set(next.clone());
                                    }
                                    if let Some(callback) = on_values_change {
                                        callback.run(next);
                                    }
                                    return;
                                }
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
                            search_context.set_value(Some(expect_context::<
                                leptos_aria_list_box::ListBoxContext,
                            >()));
                            move || {
                                if let Some(content) = list_content {
                                    return content.run(());
                                }
                                let q = query.get().to_lowercase();
                                let visible = options
                                    .iter()
                                    .filter(|item| item.label.to_lowercase().contains(&q))
                                    .collect::<Vec<_>>();
                                if visible.is_empty() {
                                    return html::div()
                                        .attr("data-slot", "select-empty")
                                        .attr("role", "status")
                                        .class(item_styles.empty().classes())
                                        .child(empty_content.map_or_else(
                                            || "No results found.".into_any(),
                                            |content| content.run(()),
                                        ))
                                        .into_any();
                                }
                                visible
                                    .chunk_by(|a, b| a.group == b.group)
                                    .enumerate()
                                    .map(|(group_index, group)| {
                                        let heading = group[0].group.clone();
                                        (
                                            (group[0].separator && group_index > 0).then(|| {
                                                html::div()
                                                    .attr("role", "separator")
                                                    .attr("data-slot", "select-separator")
                                                    .class(item_styles.separator().classes())
                                            }),
                                            html::div()
                                                .attr("role", heading.as_ref().map(|_| "group"))
                                                .attr("aria-label", heading.clone())
                                                .attr("data-slot", "select-group")
                                                .class(if heading.is_some() {
                                                    item_styles.group().classes()
                                                } else {
                                                    "contents".into()
                                                })
                                                .child((
                                                    heading.map(|label| {
                                                        html::div()
                                                            .attr("data-slot", "select-label")
                                                            .class(item_styles.label().classes())
                                                            .child(label)
                                                    }),
                                                    group
                                                        .iter()
                                                        .enumerate()
                                                        .map(|(i, item)| {
                                                            (
                                                                (item.separator && i > 0).then(
                                                                    || {
                                                                        html::div()
                                                                            .attr(
                                                                                "role",
                                                                                "separator",
                                                                            )
                                                                            .attr(
                                                                                "data-slot",
                                                                                "select-separator",
                                                                            )
                                                                            .class(
                                                                                item_styles
                                                                                    .separator()
                                                                                    .classes(),
                                                                            )
                                                                    },
                                                                ),
                                                                select_option(
                                                                    item,
                                                                    &item_styles,
                                                                    keys,
                                                                ),
                                                            )
                                                        })
                                                        .collect_view(),
                                                )),
                                        )
                                    })
                                    .collect_view()
                                    .into_any()
                            }
                        }))
                        .build(),
                )
                .add_any_attr(attr::aria_label(label.clone()))
                .add_any_attr(custom_attribute("data-empty", move || {
                    is_empty.get().then_some("true")
                }))
                .add_any_attr(custom_attribute("data-slot", "select-list"))
                .add_any_attr(ev::on(ev::click, move |event| {
                    if multiple || disabled.get_untracked() {
                        return;
                    }
                    let Some(option) = event
                        .target()
                        .and_then(|target| target.dyn_into::<leptos::web_sys::Element>().ok())
                        .and_then(|target| target.closest("[role=option]").ok().flatten())
                    else {
                        return;
                    };
                    if option.get_attribute("aria-disabled").as_deref() != Some("true")
                        && option
                            .closest("[role=listbox]")
                            .ok()
                            .flatten()
                            .is_some_and(|list| list.id() == click_list_id)
                    {
                        open.set(false);
                    }
                }))
                .add_any_attr(ev::on(ev::pointerout, move |event| {
                    if !scroll_controls
                        || !pointer_modality.get_value()
                        || event.pointer_type() == "touch"
                    {
                        return;
                    }
                    let Some(list) = event
                        .target()
                        .and_then(|target| target.dyn_into::<leptos::web_sys::Element>().ok())
                        .and_then(|target| target.closest("[role=option]").ok().flatten())
                        .and_then(|option| option.closest("[role=listbox]").ok().flatten())
                        .and_then(|list| list.dyn_into::<leptos::web_sys::HtmlElement>().ok())
                    else {
                        return;
                    };
                    if event
                        .related_target()
                        .and_then(|target| target.dyn_into::<leptos::web_sys::Element>().ok())
                        .and_then(|target| target.closest("[role=option]").ok().flatten())
                        .is_some_and(|option| list.contains(Some(&option)))
                    {
                        return;
                    }
                    // Base clears pointer highlighting on leave, while keeping
                    // a keyboard-focused item when only the pointer moves away.
                    focused.set(None);
                    if list.matches(":focus-within").unwrap_or(false) {
                        let options = leptos::web_sys::FocusOptions::new();
                        options.set_prevent_scroll(true);
                        let _ = list.focus_with_options(&options);
                    }
                }));
                let search_input = searchable.then(|| {
                    html::div()
                        .attr("role", "search")
                        .attr("data-slot", "select-input-wrapper")
                        .class(styles.search_wrapper().classes())
                        .child(
                            html::div()
                                .attr("role", "group")
                                .attr("data-slot", "input-group")
                                .class(styles.search_group().classes())
                                .child((
                                    html::input()
                                        .node_ref(search)
                                        .r#type("search")
                                        .attr("data-slot", "select-input")
                                        .attr("aria-label", "Search options")
                                        .attr("autocomplete", "off")
                                        .attr("aria-controls", list_id.clone())
                                        .attr("aria-activedescendant", move || {
                                            search_context.with_value(|context| {
                                                context
                                                    .as_ref()
                                                    .and_then(|context| context.active_descendant())
                                            })
                                        })
                                        .class(styles.search_input().classes())
                                        .prop("value", move || query.get())
                                        .on(ev::input, move |e| {
                                            query.set(event_target_value(&e));
                                            focused.set(None);
                                            let kind = e
                                                .dyn_ref::<leptos::web_sys::InputEvent>()
                                                .map(|event| event.input_type())
                                                .unwrap_or_default();
                                            let forward = matches!(
                                                kind.as_str(),
                                                "insertText"
                                                    | "insertCompositionText"
                                                    | "insertFromComposition"
                                            );
                                            forward_search.set(forward);
                                            if forward {
                                                focus_search_result();
                                            }
                                        })
                                        .on(ev::keydown, move |e| {
                                            search_context.with_value(|context| {
                                                let Some(context) = context else {
                                                    return;
                                                };
                                                match e.key().as_str() {
                                                    "ArrowDown" => context.focus_next(),
                                                    "ArrowUp" => context.focus_previous(),
                                                    "Escape"
                                                        if !query.get_untracked().is_empty() =>
                                                    {
                                                        query.set(String::new());
                                                        focused.set(None);
                                                    }
                                                    "Enter" => {
                                                        select_activate(context, None, multiple);
                                                        if !multiple {
                                                            open.set(false);
                                                        }
                                                    }
                                                    _ => {
                                                        if e.key().chars().count() == 1 {
                                                            e.stop_propagation();
                                                        }
                                                        return;
                                                    }
                                                }
                                                e.prevent_default();
                                                e.stop_propagation();
                                            });
                                        }),
                                    html::div()
                                        .attr("role", "group")
                                        .attr("data-slot", "input-group-addon")
                                        .attr("data-align", "inline-start")
                                        .class(styles.search_addon().classes())
                                        .on(ev::click, move |_| {
                                            if let Some(input) = search.get_untracked() {
                                                let _ = input.focus();
                                            }
                                        })
                                        .child(icon(
                                            COMMAND_SEARCH,
                                            styles.search_icon().classes(),
                                        )),
                                )),
                        )
                });
                let list = if scroll_controls {
                    let (can_up, can_down) = select_scroll_state(viewport);
                    html::div()
                        .class("relative")
                        .child((
                            select_scroll_button(
                                viewport,
                                -1,
                                can_up,
                                "Scroll up",
                                "select-scroll-up-button",
                                styles.scroll_up().classes(),
                            ),
                            html::div()
                                .node_ref(viewport)
                                .class("no-scrollbar max-h-60 overflow-y-auto")
                                .child(list),
                            select_scroll_button(
                                viewport,
                                1,
                                can_down,
                                "Scroll down",
                                "select-scroll-down-button",
                                styles.scroll_down().classes(),
                            ),
                        ))
                        .into_any()
                } else {
                    list.into_any()
                };
                html::div()
                    .node_ref(panel)
                    .attr("data-slot", "select-content")
                    .attr("data-popup-layer", "")
                    .attr("data-placement", "bottom")
                    .style(("max-height", "var(--preview-available-height)"))
                    .class(if scroll_controls {
                        tailwind_variants::cn!(
                            styles.popup().classes(),
                            "**:data-[slot$=-item]:data-[focused=true]:bg-accent"
                        )
                    } else {
                        styles.popup().classes()
                    })
                    .on(ev::capture(ev::click), move |event| {
                        if !multiple {
                            return;
                        }
                        let option = event.target().and_then(|target| {
                            target
                                .dyn_ref::<leptos::web_sys::Element>()?
                                .closest("[role=option]")
                                .ok()
                                .flatten()
                        });
                        if let Some(option) = option {
                            search_context.with_value(|context| {
                                if let Some(context) = context {
                                    let key = context.options.with_value(|options| {
                                        options
                                            .iter()
                                            .find(|(_, item)| item.id == option.id())
                                            .map(|(key, _)| key.clone())
                                    });
                                    if let Some(key) = key {
                                        event.stop_propagation();
                                        select_activate(context, Some(&key), true);
                                    }
                                }
                            });
                        }
                    })
                    .on(ev::capture(ev::pointermove), move |_| {
                        pointer_modality.set_value(true)
                    })
                    .on(ev::capture(ev::keydown), move |event| {
                        pointer_modality.set_value(false);
                        let input_target = event.target().is_some_and(|target| {
                            target
                                .dyn_ref::<leptos::web_sys::HtmlInputElement>()
                                .is_some()
                        });
                        if multiple
                            && !input_target
                            && matches!(event.key().as_str(), "Enter" | " ")
                        {
                            search_context.with_value(|context| {
                                if let Some(context) = context {
                                    select_activate(context, None, true);
                                }
                            });
                            event.prevent_default();
                            event.stop_propagation();
                        } else {
                            typeahead(event);
                        }
                    })
                    .on(ev::keydown, move |event| match event.key().as_str() {
                        "Enter" | " " if !multiple => {
                            event.stop_propagation();
                            event.prevent_default();
                            open.set(false);
                        }
                        "Escape" => {
                            let focus_visible = event
                                .target()
                                .and_then(|target| {
                                    target.dyn_into::<leptos::web_sys::Element>().ok()
                                })
                                .is_some_and(|target| {
                                    target.matches(":focus-visible").unwrap_or(false)
                                });
                            event.stop_propagation();
                            event.prevent_default();
                            open.set(false);
                            if !open.get_untracked() {
                                if let Some(button) = trigger.get_untracked() {
                                    let _ = button.remove_attribute("inert");
                                    let options = leptos::web_sys::FocusOptions::new();
                                    options.set_prevent_scroll(true);
                                    // Preserve the dismissed control's native cue;
                                    // Base scroll popups retain native modality.
                                    if !scroll_controls {
                                        options.set_focus_visible(focus_visible);
                                    }
                                    let _ = button.focus_with_options(&options);
                                }
                            }
                        }
                        "Tab" => {
                            open.set(false);
                            if open.get_untracked() {
                                event.prevent_default();
                            } else if let Some(button) = trigger.get_untracked() {
                                let _ = button.remove_attribute("inert");
                                let _ = button.focus();
                            }
                        }
                        _ => {}
                    })
                    .child(search_input)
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
        .attr("inert", move || open.get().then_some(""))
        .attr("data-size", size.as_str())
        .attr("role", "combobox")
        .attr("aria-label", label)
        .attr("aria-haspopup", "listbox")
        .attr("aria-controls", move || open.get().then(|| list_id.clone()))
        .attr("aria-expanded", move || open.get().to_string())
        .attr("data-placeholder", move || {
            (trigger_content.is_none() && selected_label.get().is_none()).then_some("")
        })
        .disabled(move || disabled.get())
        .class(styles.trigger().classes())
        .on(ev::click, move |event| {
            if open.get_untracked() {
                open.set(false);
            } else {
                open_on_click(false, !{{intent_ui}} || event.detail() == 0);
            }
        })
        .on(ev::keydown, move |event| {
            if matches!(event.key().as_str(), "ArrowUp" | "ArrowDown") {
                event.prevent_default();
                show(event.key() == "ArrowUp", true);
            } else if event.key() == "Escape" {
                // A pointer selection may already have restored this button.
                // Subsequent keyboard dismissal still needs a visible focus cue.
                if let Some(button) = trigger.get_untracked() {
                    let options = leptos::web_sys::FocusOptions::new();
                    options.set_prevent_scroll(true);
                    options.set_focus_visible(true);
                    // Firefox ignores focusVisible on an already focused node.
                    if button.matches(":focus:not(:focus-visible)").unwrap_or(false) {
                        let _ = button.blur();
                    }
                    let _ = button.focus_with_options(&options);
                }
            }
        })
        .child(if let Some(content) = trigger_content {
            // A replacement trigger owns its markup. Applying SelectValue's
            // line clamp around it can clip rich caller content.
            (move || content.run(())).into_any()
        } else {
            html::span()
                .attr("data-slot", "select-value")
                .class(styles.value().classes())
                .child(move || {
                    value_content.map_or_else(
                        || {
                            selected_label
                                .get()
                                .unwrap_or_else(|| placeholder.clone())
                                .into_any()
                        },
                        |content| content.run(keys.get()),
                    )
                })
                .into_any()
        })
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
                        let initial_values = default_values.clone();
                        queue_microtask(move || {
                            if !event
                                .unchecked_ref::<leptos::web_sys::Event>()
                                .default_prevented()
                            {
                                local.try_set(initial);
                                local_values.try_set(initial_values);
                            }
                        });
                    }),
                );
                on_cleanup(move || drop(listener));
            }
        });
        let single = html::input()
            .node_ref(node)
            .r#type("hidden")
            .name(name.clone())
            .disabled(move || disabled.get() || selected.get().is_none() || multiple)
            .value(move || selected.get().unwrap_or_default());
        (single, move || {
            multiple.then(|| {
                keys.get()
                    .into_iter()
                    .map(|key| {
                        html::input()
                            .r#type("hidden")
                            .name(name.clone())
                            .disabled(move || disabled.get())
                            .value(key)
                    })
                    .collect_view()
            })
        })
    });
    html::div()
        .attr("data-slot", "select")
        .node_ref(root)
        .class(move || styles.base().class(class.get()).classes())
        .child(button)
        .child(move || {
            open.get().then(|| {
                html::div()
                    .attr("data-slot", "select-underlay")
                    .attr("aria-hidden", "true")
                    .class("fixed inset-0 z-40")
                    .on(ev::pointerdown, move |event| {
                        event.prevent_default();
                        open.set(false);
                    })
            })
        })
        .child(popup)
        .child(input)
}

fn select_option(
    item: &SelectItem,
    styles: &select_style::Props,
    selected: Signal<Vec<String>>,
) -> impl IntoView + use<> {
    let styles = styles.clone();

    let key = item.value.clone();
    let label = item.label.clone();
    let content = item.content;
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
                    html::span()
                        .class(styles.text().classes())
                        .child(content.map_or_else(|| label.into_any(), |content| content.run(()))),
                    html::span()
                        .class(styles.indicator().classes())
                        .hidden(move || selected.with(|v| !v.contains(&key)))
                        .child(icon(SELECT_ITEM_CHECK, styles.check().classes())),
                )
            }))
            .build(),
    )
    .add_any_attr(custom_attribute("data-slot", "select-item"))
    .add_any_attr(attr::aria_label(item.label.clone()))
    .add_any_attr(attr::tabindex("-1"))
    .add_any_attr(leptos::tachys::html::event::on(
        ev::pointermove,
        move |_| {
            if !disabled && focused.with_untracked(|v| v.as_ref() != Some(&hovered)) {
                focused.set(Some(hovered.clone()));
            }
        },
    ))
}

fn select_activate(
    context: &leptos_aria_list_box::ListBoxContext,
    key: Option<&str>,
    multiple: bool,
) {
    if !multiple {
        context.select(key);
        return;
    }
    let key = key
        .map(str::to_owned)
        .or_else(|| context.focused_key.get_untracked());
    if let Some(key) =
        key.filter(|key| context.option_id(key).is_some() && !context.is_key_disabled(key))
    {
        // ListBoxContext::select uses select_key(..., false), which replaces
        // even a multiple selection. Select's multiple mode toggles instead.
        context.state.toggle_key(&key);
    }
}

/// The list-box primitive searches its keys. Form values can differ from the text users see.
fn label_search(
    options: Arc<[SelectItem]>,
    focused: RwSignal<Option<String>>,
    mounted: StoredValue<Option<leptos_aria_list_box::ListBoxContext>>,
) -> impl FnMut(leptos::web_sys::KeyboardEvent) {
    let mut prefix = String::new();
    let mut last = 0.0;
    move |event| {
        if event.target().is_some_and(|target| {
            target
                .dyn_ref::<leptos::web_sys::HtmlInputElement>()
                .is_some()
        }) {
            return;
        }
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
            .find(|item| {
                !item.disabled
                    && item.label.to_lowercase().starts_with(&prefix)
                    && mounted.with_value(|context| {
                        context.as_ref().is_some_and(|context| {
                            context
                                .options
                                .with_value(|registered| {
                                    registered.get(&item.value).map(|option| option.id.clone())
                                })
                                .and_then(|id| document().get_element_by_id(&id))
                                .is_some_and(|option| {
                                    let bounds = option.get_bounding_client_rect();
                                    bounds.width() > 0. && bounds.height() > 0.
                                })
                                && !context.is_key_disabled(&item.value)
                        })
                    })
            })
        {
            focused.set(Some(item.value.clone()));
        }
    }
}

fn select_scroll_state(viewport: NodeRef<html::Div>) -> (RwSignal<bool>, RwSignal<bool>) {
    let can_up = RwSignal::new(false);
    let can_down = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(element) = viewport.get() else {
            return;
        };
        let measure = move || {
            if let Some(element) = viewport.get_untracked() {
                let top = element.scroll_top();
                let maximum = (element.scroll_height() - element.client_height()).max(0);
                can_up.set(top > 0);
                can_down.set(top < maximum);
            }
        };
        measure();
        let callback =
            leptos::wasm_bindgen::closure::Closure::wrap(Box::new(measure) as Box<dyn FnMut()>);
        let _ =
            element.add_event_listener_with_callback("scroll", callback.as_ref().unchecked_ref());
        let observer = leptos::web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()).ok();
        if let Some(observer) = &observer {
            observer.observe(&element);
            if let Some(content) = element.first_element_child() {
                observer.observe(&content);
            }
        }
        let resources = StoredValue::new_local((element, observer, callback));
        on_cleanup(move || {
            resources.with_value(|(element, observer, callback)| {
                if let Some(observer) = observer {
                    observer.disconnect();
                }
                let _ = element.remove_event_listener_with_callback(
                    "scroll",
                    callback.as_ref().unchecked_ref(),
                );
            })
        });
    });
    (can_up, can_down)
}

fn select_scroll_button(
    viewport: NodeRef<html::Div>,
    amount: i32,
    visible: RwSignal<bool>,
    label: &'static str,
    slot: &'static str,
    class: String,
) -> impl IntoView {
    let interval = StoredValue::new_local(None::<leptos::leptos_dom::helpers::IntervalHandle>);
    let stop = move || {
        interval.update_value(|handle| {
            if let Some(handle) = handle.take() {
                handle.clear();
            }
        })
    };
    on_cleanup(stop);
    let scroll = move || {
        if let Some(element) = viewport.get_untracked() {
            let step = element
                .query_selector("[role=option]")
                .ok()
                .flatten()
                .map(|option| option.get_bounding_client_rect().height().round() as i32)
                .unwrap_or(24)
                .max(1);
            element.set_scroll_top(element.scroll_top() + amount * step);
        }
    };
    let start = move || {
        stop();
        if !visible.get_untracked() {
            return;
        }
        scroll();
        interval.set_value(
            leptos::leptos_dom::helpers::set_interval_with_handle(
                move || {
                    if visible.get_untracked() {
                        scroll();
                    } else {
                        stop();
                    }
                },
                std::time::Duration::from_millis(40),
            )
            .ok(),
        );
    };
    html::button()
        .r#type("button")
        .attr("data-slot", slot)
        .attr("aria-label", label)
        .hidden(move || !visible.get())
        .class(class)
        .on(ev::pointerenter, move |event| {
            if event.pointer_type() != "touch" {
                start();
            }
        })
        .on(ev::pointerdown, move |event| {
            event.prevent_default();
            start();
        })
        .on(ev::pointerup, move |_| stop())
        .on(ev::pointerleave, move |_| stop())
        .on(ev::pointercancel, move |_| stop())
        .on(ev::blur, move |_| stop())
        .on(ev::click, move |_| scroll())
        .child(icon(
            if amount < 0 {
                ACCORDION_COLLAPSE
            } else {
                ACCORDION_EXPAND
            },
            String::new(),
        ))
}

#[derive(Clone, Copy)]
struct SelectOpen {
    local: RwSignal<bool>,
    controlled: Option<Signal<bool>>,
    change: Option<Callback<bool>>,
}
impl SelectOpen {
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
