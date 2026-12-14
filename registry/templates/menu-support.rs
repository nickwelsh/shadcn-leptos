use leptos::{either::Either, ev, html, prelude::*, wasm_bindgen::JsCast, web_sys};
use leptos_aria_list_box::ListBoxContext;
use leptos_aria_menu::{Menu, MenuItem, MenuItemProps, MenuProps};
use std::collections::HashMap;

#[derive(Clone, Copy)]
struct CheckedActions(StoredValue<HashMap<String, (String, Callback<()>)>>);

#[derive(Clone, Copy)]
struct ChooseInPlace(Callback<String>);

#[derive(Clone, Copy)]
pub(super) struct InitialFocus(pub StoredValue<Option<ListBoxContext>>);

impl InitialFocus {
    pub fn selected_or_none(self) {
        self.0.with_value(|ctx| {
            let Some(ctx) = ctx else {
                return;
            };
            let selected = document().get_element_by_id(&ctx.id).and_then(|el| {
                el.query_selector("[aria-checked=true]:not([aria-disabled=true])")
                    .ok()
                    .flatten()
            });
            let key = selected.and_then(|el| {
                ctx.options.with_value(|options| {
                    options
                        .iter()
                        .find(|(_, opt)| opt.id == el.id())
                        .map(|(k, _)| k.clone())
                })
            });
            ctx.focused_key.set(key);
        });
    }
}

pub(super) fn menu(mut props: MenuProps) -> impl IntoView {
    let actions = CheckedActions(StoredValue::new(HashMap::new()));
    provide_context(actions);
    let slot = use_context::<InitialFocus>();
    let collection = StoredValue::new(None::<ListBoxContext>);
    let search = StoredValue::new((String::new(), 0_f64));
    let children = props.children;
    props.children = Children::to_children(move || {
        let list = expect_context::<ListBoxContext>();
        collection.set_value(Some(list.clone()));
        if let Some(slot) = slot {
            slot.0.set_value(Some(list.clone()));
        }
        // The collection owns keyboard navigation, but RAC focuses the item
        // itself (including for pointer navigation), not just its container.
        Effect::new(move |_| {
            let Some(id) = list.active_descendant() else {
                return;
            };
            let Some(item) = document().get_element_by_id(&id) else {
                return;
            };
            if item
                .closest("[role=menu]")
                .ok()
                .flatten()
                .is_some_and(|menu| {
                    document()
                        .active_element()
                        .and_then(|el| el.closest("[role=menu]").ok().flatten())
                        == Some(menu)
                })
            {
                focus_item(&item);
            }
        });
        provide_context(InitialFocus(StoredValue::new(None)));
        children()
    });
    let parent_action = props.on_action.take();
    let choose = Callback::new(move |key: String| {
        if let Some(action) = actions
            .0
            .with_value(|items| items.get(&key).map(|entry| entry.1))
        {
            action.run(());
        }
        if let Some(callback) = &parent_action {
            callback(key);
        }
    });
    provide_context(ChooseInPlace(choose));
    props.on_action = Some(Box::new(move |key| choose.run(key)));
    Menu(props)
        .add_any_attr(ev::on(ev::capture(ev::keydown), move |e| {
            let key = e.key();
            if e.ctrl_key() || e.alt_key() || e.meta_key() || key.chars().count() != 1 {
                return;
            }
            if key == " "
                && search
                    .with_value(|(buffer, last)| buffer.is_empty() || e.time_stamp() - *last > 700.)
            {
                return;
            }
            let Some(menu) = e
                .target()
                .and_then(|el| el.dyn_into::<web_sys::Element>().ok())
                .and_then(|el| el.closest("[role=menu]").ok().flatten())
            else {
                return;
            };
            collection.with_value(|ctx| {
                let Some(ctx) = ctx else { return };
                // Only the innermost collection handles a nested menu's search.
                if menu.id() != ctx.id {
                    return;
                }
                e.prevent_default();
                e.stop_immediate_propagation();
                let now = e.time_stamp();
                search.update_value(|(buffer, last)| {
                    if now - *last > 700. {
                        buffer.clear();
                    }
                    buffer.push_str(&key.to_lowercase());
                    *last = now;
                });
                let prefix = search.get_value().0;
                let prefix = if prefix.chars().all(|c| Some(c) == prefix.chars().next()) {
                    key.to_lowercase()
                } else {
                    prefix
                };
                let Ok(nodes) =
                    menu.query_selector_all("[role^=menuitem]:not([aria-disabled=true])")
                else {
                    return;
                };
                let items = (0..nodes.length())
                    .filter_map(|i| nodes.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
                    .filter(|el| el.closest("[role=menu]").ok().flatten().as_ref() == Some(&menu))
                    .filter(|el| el.get_bounding_client_rect().height() > 0.)
                    .collect::<Vec<_>>();
                let current = ctx.active_descendant();
                let start = items
                    .iter()
                    .position(|el| Some(el.id()) == current)
                    .map_or(0, |i| {
                        if prefix.chars().count() == 1 {
                            i + 1
                        } else {
                            i
                        }
                    });
                for i in 0..items.len() {
                    let item = &items[(start + i) % items.len()];
                    let mut label = item
                        .get_attribute("aria-label")
                        .unwrap_or_else(|| item.inner_text());
                    if let Ok(Some(shortcut)) = item.query_selector("[data-slot$=shortcut]") {
                        if let Some(text) = shortcut.text_content() {
                            label = label.replace(&text, "");
                        }
                    }
                    if label.trim().to_lowercase().starts_with(&prefix) {
                        let key = ctx.options.with_value(|options| {
                            options
                                .iter()
                                .find(|(_, opt)| opt.id == item.id())
                                .map(|(key, _)| key.clone())
                        });
                        ctx.focused_key.set(key);
                        // Finish the canceled key event before moving focus.
                        // Firefox otherwise treats pointer-opened menus as
                        // keyboard-focused even after the menu is dismissed.
                        let item = item.clone();
                        queue_microtask(move || focus_item(&item));
                        break;
                    }
                }
            });
        }))
        .add_any_attr(ev::on(ev::focusin, move |e| {
            let Some(menu) = e
                .target()
                .and_then(|el| el.dyn_into::<web_sys::Element>().ok())
            else {
                return;
            };
            if menu.get_attribute("role").as_deref() == Some("menu") {
                // Opening can reset the collection before its DOM attributes
                // update. Resolve the current key only when queued focus runs.
                queue_microtask(move || {
                    if document().active_element().as_ref() == Some(&menu) {
                        collection.with_value(|ctx| {
                            if let Some(item) = ctx
                                .as_ref()
                                .filter(|ctx| ctx.id == menu.id())
                                .and_then(ListBoxContext::active_descendant)
                                .and_then(|id| document().get_element_by_id(&id))
                            {
                                focus_item(&item);
                            }
                        });
                    }
                });
            }
        }))
}

fn focus_item(item: &web_sys::Element) {
    if let Some(el) = item.dyn_ref::<web_sys::HtmlElement>() {
        let _ = el.focus();
    }
}

// The fork's MenuItem hardcodes role="menuitem". Register a checked item
// with the same collection so keyboard and pointer actions share its selection logic.
pub(super) fn item(
    props: MenuItemProps,
    radio: bool,
    checked: Option<Signal<bool>>,
) -> impl IntoView {
    let Some(checked) = checked else {
        let context = expect_context::<ListBoxContext>();
        let key = props.value.clone();
        let disabled = props.is_disabled;
        let hover_context = context.clone();
        let hover_key = key.clone();
        return Either::Left(
            MenuItem(props)
                .add_any_attr(leptos::attr::tabindex("-1"))
                .add_any_attr(ev::on(ev::pointerenter, move |event| {
                    if !disabled.get_untracked()
                        && event.pointer_type() != "touch"
                        && !leptos_aria_utils::is_focus_visible()
                    {
                        hover_context.focused_key.set(Some(hover_key.clone()));
                    }
                }))
                .add_any_attr(ev::on(ev::pointermove, move |_| {
                    if !disabled.get_untracked() {
                        context.focused_key.set(Some(key.clone()));
                    }
                })),
        );
    };
    let context = expect_context::<ListBoxContext>();
    let key = props.value;
    let disabled = props.is_disabled;
    context.register_option(&key, disabled);
    let id = untrack(|| context.option_id(&key)).expect("just registered this menu item");
    if let Some(callback) = props.on_action {
        let actions = expect_context::<CheckedActions>();
        actions.0.update_value(|items| {
            items.insert(key.clone(), (id.clone(), callback));
        });
        let key = key.clone();
        let id = id.clone();
        on_cleanup(move || {
            actions.0.try_update_value(|items| {
                if items.get(&key).is_some_and(|entry| entry.0 == id) {
                    items.remove(&key);
                }
            });
        });
    }
    let focused = context.focused_key;
    let pointer_key = key.clone();
    let focus_key = key.clone();
    let choose = expect_context::<ChooseInPlace>().0;
    let space_key = key.clone();
    Either::Right(
        html::div()
            .attr("id", id)
            .tabindex("-1")
            .attr(
                "role",
                if radio {
                    "menuitemradio"
                } else {
                    "menuitemcheckbox"
                },
            )
            .attr("aria-checked", move || checked.get().to_string())
            .attr("aria-disabled", move || disabled.get().to_string())
            .attr("data-focused", move || {
                focused
                    .with(|value| value.as_ref() == Some(&focus_key))
                    .to_string()
            })
            .class(move || props.class.get())
            .on(ev::pointerenter, move |_| {
                if !disabled.get_untracked() {
                    focused.set(Some(pointer_key.clone()));
                }
            })
            .on(ev::click, move |_| {
                if !disabled.get_untracked() {
                    if radio {
                        context.select(Some(&key));
                    } else {
                        choose.run(key.clone());
                    }
                }
            })
            .on(ev::keydown, move |e| {
                if e.key() == " " && !disabled.get_untracked() {
                    e.prevent_default();
                    e.stop_propagation();
                    choose.run(space_key.clone());
                }
            })
            .child((props.children)()),
    )
}

pub(super) fn submenu_keys(event: web_sys::KeyboardEvent) {
    let Some(list) = event
        .target()
        .and_then(|el| el.dyn_into::<web_sys::Element>().ok())
        .and_then(|el| el.closest("[role=menu]").ok().flatten())
    else {
        return;
    };
    let rtl = list.matches(":dir(rtl)").unwrap_or(false);
    let (forward, back) = if rtl {
        ("ArrowLeft", "ArrowRight")
    } else {
        ("ArrowRight", "ArrowLeft")
    };
    let key = event.key();
    let opening = key == forward || matches!(key.as_str(), "Enter" | " ");
    let trigger = match key.as_str() {
        _ if opening => list
            .get_attribute("aria-activedescendant")
            .and_then(|id| document().get_element_by_id(&id))
            .filter(|el| el.has_attribute("data-submenu-trigger")),
        key if key == back || key == "Escape" => list
            .closest("[data-submenu-panel]")
            .ok()
            .flatten()
            .and_then(|el| el.parent_element())
            .and_then(|el| {
                el.query_selector(":scope > [data-submenu-trigger]")
                    .ok()
                    .flatten()
            }),
        _ => None,
    };
    if let Some(trigger) = trigger.and_then(|el| el.dyn_into::<web_sys::HtmlButtonElement>().ok()) {
        event.prevent_default();
        event.stop_propagation();
        if !opening || trigger.get_attribute("aria-expanded").as_deref() != Some("true") {
            trigger.click();
        }
    }
}

pub(super) fn submenu<V: IntoView + 'static>(
    key: String,
    label: String,
    arrow: impl IntoView + 'static,
    container_class: String,
    trigger_class: String,
    panel_class: String,
    content: impl FnOnce(RwSignal<bool>) -> V + Send + 'static,
) -> impl IntoView {
    Unsuspend::new(move || {
        let owner = Owner::new();
        let view = owner.with(|| {
            let parent = expect_context::<ListBoxContext>();
            parent.register_key(&key);
            let id = untrack(|| parent.option_id(&key));
            let open = RwSignal::new(false);
            let root = NodeRef::<html::Div>::new();
            let panel = NodeRef::<html::Div>::new();
            let focused = parent.focused_key;
            let current = key.clone();
            let sibling_key = key.clone();
            Effect::new(move |_| {
                if focused
                    .get()
                    .as_ref()
                    .is_some_and(|key| key != &sibling_key)
                {
                    open.set(false);
                }
            });
            let hover_token = RwSignal::new(0u64);
            let keyboard = RwSignal::new(false);
            let collection = InitialFocus(StoredValue::new(None));
            provide_context(collection);
            if let Some(parent_trigger) = use_context::<leptos_aria_menu::MenuTriggerContext>() {
                Effect::new(move |_| {
                    if !parent_trigger.is_open.get() {
                        open.set(false);
                    }
                });
            }
            Effect::new(move |previous: Option<bool>| {
                let shown = open.get();
                if shown && keyboard.get_untracked() {
                    collection.0.with_value(|ctx| {
                        if let Some(ctx) = ctx {
                            ctx.focus_first();
                        }
                    });
                    if let Some(list) = panel
                        .get()
                        .and_then(|p| p.query_selector("[role=menu]").ok().flatten())
                        .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
                    {
                        // The two reactive hidden attributes must be applied
                        // before the browser can focus the nested collection.
                        queue_microtask(move || {
                            if open.try_get_untracked() == Some(true) {
                                let _ = list.focus();
                            }
                        });
                    }
                } else if !shown && previous == Some(true) && keyboard.get_untracked() {
                    if let Some(list) = root
                        .get()
                        .and_then(|el| el.closest("[role=menu]").ok().flatten())
                        .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
                    {
                        let _ = list.focus();
                    }
                }
                shown
            });
            let trigger = html::button()
                .attr("type", "button")
                .attr("role", "menuitem")
                .attr("tabindex", "-1")
                .attr("id", id)
                .style("anchor-name: --submenu-trigger")
                .attr("data-submenu-trigger", "")
                .attr("aria-haspopup", "menu")
                .attr("aria-expanded", move || open.get().to_string())
                .attr("data-open", move || open.get().then_some(""))
                .attr("data-focused", move || {
                    focused.with(|k| k.as_ref() == Some(&current)).to_string()
                })
                .class(trigger_class)
                .on(ev::pointerenter, move |e| {
                    if e.pointer_type() == "touch" {
                        return;
                    }
                    focused.set(Some(key.clone()));
                    let token = hover_token.get_untracked();
                    set_timeout(
                        move || {
                            if hover_token.try_get_untracked() == Some(token)
                                && !open.get_untracked()
                            {
                                keyboard.set(false);
                                open.set(true);
                            }
                        },
                        std::time::Duration::from_millis(200),
                    );
                })
                .on(ev::pointerleave, move |_| {
                    hover_token.update(|token| *token += 1)
                })
                .on(ev::click, move |e| {
                    e.stop_propagation();
                    hover_token.update(|token| *token += 1);
                    keyboard.set(e.detail() == 0);
                    if keyboard.get_untracked() {
                        open.update(|v| *v = !*v);
                    } else {
                        open.set(true);
                    }
                })
                .child((label, arrow));
            html::div().node_ref(root).class(container_class).child((
                trigger,
                html::div()
                    .node_ref(panel)
                    .attr("data-submenu-panel", "")
                    .hidden(move || !open.get())
                    .class(panel_class)
                    .child(content(open)),
            ))
        });
        leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
    })
}
