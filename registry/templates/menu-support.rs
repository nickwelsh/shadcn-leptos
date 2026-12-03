use leptos::{either::Either, ev, html, prelude::*, wasm_bindgen::JsCast, web_sys};
use leptos_aria_list_box::ListBoxContext;
use leptos_aria_menu::{Menu, MenuItem, MenuItemProps, MenuProps};
use std::collections::HashMap;

#[derive(Clone, Copy)]
struct CheckedActions(StoredValue<HashMap<String, (String, Callback<()>)>>);

pub(super) fn menu(mut props: MenuProps) -> impl IntoView {
    let actions = CheckedActions(StoredValue::new(HashMap::new()));
    provide_context(actions);
    let on_action = props.on_action.take();
    props.on_action = Some(Box::new(move |key| {
        if let Some(action) = actions
            .0
            .with_value(|items| items.get(&key).map(|entry| entry.1))
        {
            action.run(());
        }
        if let Some(callback) = &on_action {
            callback(key);
        }
    }));
    Menu(props)
}

// The fork's MenuItem hardcodes role="menuitem". Register a checked item
// with the same collection so keyboard and pointer actions share its selection logic.
pub(super) fn item(
    props: MenuItemProps,
    radio: bool,
    checked: Option<Signal<bool>>,
) -> impl IntoView {
    let Some(checked) = checked else {
        return Either::Left(MenuItem(props));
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
    Either::Right(
        html::div()
            .attr("id", id)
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
            .on(ev::click, move |_| context.select(Some(&key)))
            .child((props.children)()),
    )
}

pub(super) fn submenu_keys(event: web_sys::KeyboardEvent) {
    let Some(list) = event
        .target()
        .and_then(|el| el.dyn_into::<web_sys::Element>().ok())
        .filter(|el| el.get_attribute("role").as_deref() == Some("menu"))
    else {
        return;
    };
    let trigger = match event.key().as_str() {
        "Enter" | " " | "ArrowRight" => list
            .get_attribute("aria-activedescendant")
            .and_then(|id| document().get_element_by_id(&id))
            .filter(|el| el.has_attribute("data-submenu-trigger")),
        "Escape" | "ArrowLeft" => list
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
        trigger.click();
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
            Effect::new(move |previous: Option<bool>| {
                let shown = open.get();
                if shown {
                    if let Some(list) = panel
                        .get()
                        .and_then(|p| p.query_selector("[role=menu]").ok().flatten())
                        .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
                    {
                        let _ = list.focus();
                    }
                } else if previous == Some(true) {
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
                .attr("data-submenu-trigger", "")
                .attr("aria-haspopup", "menu")
                .attr("aria-expanded", move || open.get().to_string())
                .attr("data-focused", move || {
                    focused.with(|k| k.as_ref() == Some(&current)).to_string()
                })
                .class(trigger_class)
                .on(ev::pointerenter, move |_| focused.set(Some(key.clone())))
                .on(ev::click, move |e| {
                    e.stop_propagation();
                    open.update(|v| *v = !*v);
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
