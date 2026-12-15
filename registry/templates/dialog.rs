use super::icons::DIALOG_CLOSE;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub dialog_style {
        slots: {
            base: "{{dialog.Dialog.ModalPrimitive1}}",
            overlay: "{{dialog.DialogOverlay.ModalOverlayPrimitive1}}",
            close: "{{dialog.Dialog.DialogClose1}}",
            header: "{{dialog.DialogHeader.div1}}",
            footer: "{{dialog.DialogFooter.div1}}",
            title: "{{dialog.DialogTitle.Heading1}}",
            description: "{{dialog.DialogDescription.div1}}",
        },
    }
}

pub fn dialog_header() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    dialog_header_with_class(None)
}

fn dialog_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = dialog_style().header().classes();
    html::div()
        .attr("data-slot", "dialog-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn dialog_footer() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    dialog_footer_with_class(None)
}

fn dialog_footer_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = dialog_style().footer().classes();
    html::div()
        .attr("data-slot", "dialog-footer")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn dialog_title() -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    dialog_title_with_class(None)
}

fn dialog_title_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::H2, impl leptos::attr::Attribute, ()> {
    let base = dialog_style().title().classes();
    html::h2()
        .attr("data-slot", "dialog-title")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn dialog_description() -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    dialog_description_with_class(None)
}

fn dialog_description_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::P, impl leptos::attr::Attribute, ()> {
    let base = dialog_style().description().classes();
    html::p()
        .attr("data-slot", "dialog-description")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn dialog_trigger(open: RwSignal<bool>) -> super::button::ButtonProps {
    super::button::button().on_press(move |_| open.set(true))
}
pub fn dialog_close(open: RwSignal<bool>) -> super::button::ButtonProps {
    super::button::button()
        .variant(super::button::ButtonVariant::Outline)
        .on_press(move |_| open.set(false))
}

pub(super) fn icon_close(open: RwSignal<bool>, slot: &'static str, class: String) -> impl IntoView {
    use super::button::{ButtonSize, ButtonVariant, button_style};
    html::button()
        .attr("type", "button")
        .attr("data-slot", slot)
        .attr("data-variant", "ghost")
        .attr("data-size", "icon-sm")
        .class(
            button_style()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .base()
                .class(class)
                .classes(),
        )
        .on(leptos::ev::click, move |_| open.set(false))
        .child((
            icon(DIALOG_CLOSE, String::new()),
            html::span().class("sr-only").child("Close"),
        ))
}

pub struct DialogBuilder {
    open: RwSignal<bool>,
    label: String,
    dismissable: bool,
    show_close_button: bool,
    portal_target: Option<String>,
    overlay_class: String,
}
pub fn dialog(open: RwSignal<bool>, label: impl Into<String>) -> DialogBuilder {
    DialogBuilder {
        open,
        label: label.into(),
        dismissable: true,
        show_close_button: true,
        portal_target: None,
        overlay_class: String::new(),
    }
}
impl DialogBuilder {
    pub fn portal_target(mut self, selector: impl Into<String>) -> Self {
        self.portal_target = Some(selector.into());
        self
    }
    pub fn overlay_class(mut self, class: impl Into<String>) -> Self {
        self.overlay_class = class.into();
        self
    }
    pub fn dismissable(mut self, dismissable: bool) -> Self {
        self.dismissable = dismissable;
        self
    }

    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.child_with_class(child, None)
    }

    fn child_with_class(
        self,
        child: impl IntoView + 'static,
        class: Option<Signal<String>>,
    ) -> impl IntoView {
        let open = self.open;
        let base = dialog_style().base().classes();
        let close = self
            .show_close_button
            .then(|| icon_close(open, "dialog-close", dialog_style().close().classes()));
        modal_surface_with(
            open,
            self.label,
            "dialog",
            "dialog-overlay",
            tailwind_variants::cn!(dialog_style().overlay().classes(), self.overlay_class),
            self.dismissable,
            self.portal_target,
            false,
        )
        .child(
            html::div()
                .attr("data-slot", "dialog-content")
                .class(move || match class {
                    Some(class) => tailwind_variants::cn!(&base, class.get()),
                    None => base.clone(),
                })
                .child(
                    html::section()
                        .attr("data-slot", "dialog")
                        .attr("tabindex", "-1")
                        .class("[display:inherit] [gap:inherit] outline-none")
                        .child((child, close)),
                ),
        )
    }
}
pub(super) fn modal_surface(
    open: RwSignal<bool>,
    label: String,
    role: &'static str,
    slot: &'static str,
    class: String,
    dismissable: bool,
) -> html::HtmlElement<html::Dialog, impl leptos::attr::Attribute, ()> {
    modal_surface_with(open, label, role, slot, class, dismissable, None, false)
}

/// Independently composable modal overlay. Pair with `dialog_content()` and
/// the existing header/title/footer parts, or supply an entirely custom panel.
pub fn dialog_overlay(
    open: RwSignal<bool>,
    label: impl Into<String>,
) -> html::HtmlElement<html::Dialog, impl leptos::attr::Attribute, ()> {
    modal_surface(
        open,
        label.into(),
        "dialog",
        "dialog-overlay",
        dialog_style().overlay().classes(),
        true,
    )
}
pub fn dialog_content() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    dialog_content_with_class(None)
}

fn dialog_content_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = dialog_style().base().classes();
    html::div()
        .attr("data-slot", "dialog-content")
        .attr("tabindex", "-1")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub(super) fn modal_surface_with(
    open: RwSignal<bool>,
    label: String,
    role: &'static str,
    slot: &'static str,
    class: String,
    dismissable: bool,
    target: Option<String>,
    exit: bool,
) -> html::HtmlElement<html::Dialog, impl leptos::attr::Attribute, ()> {
    use leptos::wasm_bindgen::JsCast;
    let node = NodeRef::<html::Dialog>::new();
    let epoch = StoredValue::new(0u64);
    let target = StoredValue::new(target);
    let return_focus = StoredValue::new_local(None::<(leptos::web_sys::HtmlElement, Option<bool>)>);
    Effect::new(move |_| {
        let Some(el) = node.get() else { return };
        if let Some(mount) = target.with_value(|target| {
            target
                .as_ref()
                .and_then(|s| document().query_selector(s).ok().flatten())
        }) {
            let parent = el.parent_node();
            let next = el.next_sibling();
            let _ = mount.append_child(&el);
            on_cleanup(move || {
                if let Some(parent) = parent {
                    let _ = parent.insert_before(&el, next.as_ref());
                }
            });
        }
    });
    let started_on_overlay = RwSignal::new(false);
    let on_overlay = move |e: &leptos::web_sys::Event| {
        node.get_untracked()
            .is_some_and(|el| e.target().as_ref() == Some(el.as_ref()))
    };
    leptos_aria_overlay::use_prevent_scroll(open.into());
    Effect::new(move |_| {
        let showing = open.get();
        if let Some(el) = node.get() {
            let run = epoch.get_value().wrapping_add(1);
            epoch.set_value(run);
            let _ = el.set_attribute("data-state", if showing { "open" } else { "closed" });
            if showing {
                let selector = if slot == "alert-dialog-overlay" {
                    "[data-slot=alert-dialog-title]"
                } else if slot == "sheet-overlay" {
                    "[data-slot=sheet-title]"
                } else {
                    "[data-slot=dialog-title]"
                };
                if let Ok(Some(title)) = el.query_selector(selector) {
                    if title.id().is_empty() {
                        static ID: std::sync::atomic::AtomicUsize =
                            std::sync::atomic::AtomicUsize::new(0);
                        title.set_id(&format!(
                            "overlay-title-{}",
                            ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                        ));
                    }
                    let _ = el.set_attribute("aria-labelledby", &title.id());
                    let _ = el.remove_attribute("aria-label");
                }
            }
            if showing && !el.open() {
                return_focus.set_value(document().active_element().and_then(|active| {
                    let visible = active.matches(":focus-visible").unwrap_or(false);
                    active
                        .dyn_into::<leptos::web_sys::HtmlElement>()
                        .ok()
                        .map(|active| (active, Some(visible)))
                }));
                let _ = el.show_modal();
                // RAC focuses the dialog itself, not its first action. Respect
                // explicit autofocus, including Sheet's existing focus target.
                if slot == "dialog-overlay"
                    && el.query_selector("[autofocus]").ok().flatten().is_none()
                {
                    if let Ok(Some(content)) =
                        el.query_selector("[data-slot=dialog], [data-slot=dialog-content]")
                    {
                        if let Some(content) = content.dyn_ref::<leptos::web_sys::HtmlElement>() {
                            let _ = content.set_attribute("tabindex", "-1");
                            let _ = content.focus();
                        }
                    }
                }
            } else if !showing && el.open() {
                if exit {
                    request_animation_frame(move || {
                        leptos::task::spawn_local(async move {
                            let options = leptos::web_sys::js_sys::Object::new();
                            let _ = leptos::web_sys::js_sys::Reflect::set(
                                &options,
                                &"subtree".into(),
                                &true.into(),
                            );
                            if let Ok(method) =
                                leptos::web_sys::js_sys::Reflect::get(&el, &"getAnimations".into())
                            {
                                if let Ok(method) =
                                    method.dyn_into::<leptos::web_sys::js_sys::Function>()
                                {
                                    if let Ok(list) = method.call1(&el, &options) {
                                        let finished = leptos::web_sys::js_sys::Array::new();
                                        for animation in leptos::web_sys::js_sys::Array::from(&list)
                                        {
                                            // Wait only for the sheet's painted surfaces, not
                                            // an application's infinite spinner inside it.
                                            let target = leptos::web_sys::js_sys::Reflect::get(
                                                &animation,
                                                &"effect".into(),
                                            )
                                            .ok()
                                            .and_then(|effect| {
                                                leptos::web_sys::js_sys::Reflect::get(
                                                    &effect,
                                                    &"target".into(),
                                                )
                                                .ok()
                                            })
                                            .and_then(|target| {
                                                target.dyn_into::<leptos::web_sys::Element>().ok()
                                            });
                                            if !target.is_some_and(|target| {
                                                matches!(
                                                    target.get_attribute("data-slot").as_deref(),
                                                    Some("sheet-overlay" | "sheet-content")
                                                )
                                            }) {
                                                continue;
                                            }
                                            if let Ok(promise) =
                                                leptos::web_sys::js_sys::Reflect::get(
                                                    &animation,
                                                    &"finished".into(),
                                                )
                                            {
                                                finished.push(&promise);
                                            }
                                        }
                                        let _ = leptos::web_sys::js_sys::Promise::all_settled(
                                            &finished,
                                        )
                                        .await;
                                    }
                                }
                            }
                            if epoch.try_get_value() == Some(run)
                                && open.try_get_untracked() == Some(false)
                            {
                                el.close();
                            }
                        });
                    });
                } else {
                    el.close();
                }
            }
        }
    });
    html::dialog()
        .node_ref(node)
        .attr("aria-label", label)
        .attr("role", role)
        .attr("data-slot", slot)
        .attr("data-exiting", move || (exit && !open.get()).then_some(""))
        .on(leptos::ev::Custom::<leptos::web_sys::Event>::new("cancel"), move |event| {
            event.prevent_default();
            event.stop_propagation();
            open.set(false);
        })
        // Use the native top layer for focus/keyboard behavior, but composite the
        // panel and its shadow inside the same styled overlay as the reference.
        .class(tailwind_variants::cn!("fixed inset-0 m-0 size-full max-h-none max-w-none overflow-visible bg-transparent p-0 text-inherit outline-none not-open:hidden backdrop:bg-transparent", class))
        .on(leptos::ev::keydown, move |_| {
            // RAC restores with focus({preventScroll:true}), not focusVisible:true.
            // Let each browser retain its keyboard restoration heuristic: Escape
            // does not imply a visible ring in every engine (unlike Tab).
            return_focus.update_value(|target| {
                if let Some((_, visible)) = target { *visible = None; }
            });
        })
        .on(leptos::ev::pointerdown, move |e| {
            return_focus.update_value(|target| {
                if let Some((_, visible)) = target { *visible = Some(false); }
            });
            started_on_overlay.set(dismissable && e.is_primary() && e.button() == 0 && on_overlay(&e));
        })
        .on(leptos::ev::click, move |e| {
            if started_on_overlay.get_untracked() && on_overlay(&e) {
                open.set(false);
            }
            started_on_overlay.set(false);
        })
        .on(leptos::ev::close, move |event| {
            event.stop_propagation();
            if node.get_untracked().is_some_and(|n| !n.open()) {
                open.set(false);
                return_focus.with_value(|target| {
                    if let Some((target, Some(visible))) = target {
                        // Native close() restores focus with UA keyboard-ring
                        // heuristics. Preserve the actual interaction modality.
                        if document().active_element().is_some_and(|active| active == **target)
                            && target.matches(":focus-visible").unwrap_or(false) != *visible {
                            let options = leptos::web_sys::FocusOptions::new();
                            options.set_prevent_scroll(true);
                            options.set_focus_visible(*visible);
                            let _ = target.blur();
                            let _ = target.focus_with_options(&options);
                        }
                    }
                });
            }
        })
}

#[leptos::component]
pub fn DialogHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    dialog_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DialogFooter(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    dialog_footer_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DialogTitle(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    dialog_title_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DialogDescription(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    dialog_description_with_class(class).child(children.map(|children| children()))
}

#[derive(Clone, Copy)]
struct DialogState(RwSignal<bool>);

/// Scope a trigger, modal content and close buttons to the same open signal.
#[leptos::component]
pub fn Dialog(
    children: Children,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(optional)] default_open: bool,
) -> impl IntoView {
    Unsuspend::new(move || {
        let owner = Owner::new();
        let view = owner.with(|| {
            provide_context(DialogState(
                open.unwrap_or_else(|| RwSignal::new(default_open)),
            ));
            children()
        });
        leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
    })
}

#[leptos::component]
pub fn DialogTrigger(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(optional)] variant: Option<super::button::ButtonVariant>,
    #[prop(optional)] size: Option<super::button::ButtonSize>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
    #[prop(optional)] kind: Option<super::button::ButtonType>,
) -> impl IntoView {
    let mut builder = dialog_trigger(open.unwrap_or_else(|| expect_context::<DialogState>().0));
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    if let Some(kind) = kind {
        builder = builder.kind(kind);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn DialogClose(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(optional)] variant: Option<super::button::ButtonVariant>,
    #[prop(optional)] size: Option<super::button::ButtonSize>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional, into)] class: Option<Signal<String>>,
    #[prop(optional)] kind: Option<super::button::ButtonType>,
) -> impl IntoView {
    let mut builder = dialog_close(open.unwrap_or_else(|| expect_context::<DialogState>().0));
    if let Some(variant) = variant {
        builder = builder.variant(variant);
    }
    if let Some(size) = size {
        builder = builder.size(size);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    if let Some(kind) = kind {
        builder = builder.kind(kind);
    }
    builder.child(children.map(|children| children()))
}

#[leptos::component]
pub fn DialogContent(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] open: Option<RwSignal<bool>>,
    #[prop(into)] label: String,
    #[prop(optional, into)] class: Option<Signal<String>>,
    #[prop(optional, into)] portal_target: Option<String>,
    #[prop(optional, into)] overlay_class: Option<String>,
    #[prop(optional)] dismissable: Option<bool>,
    #[prop(optional)] show_close_button: Option<bool>,
) -> impl IntoView {
    let mut builder = dialog(
        open.unwrap_or_else(|| expect_context::<DialogState>().0),
        label,
    );
    if let Some(portal_target) = portal_target {
        builder = builder.portal_target(portal_target);
    }
    if let Some(overlay_class) = overlay_class {
        builder = builder.overlay_class(overlay_class);
    }
    if let Some(dismissable) = dismissable {
        builder = builder.dismissable(dismissable);
    }
    if let Some(show_close_button) = show_close_button {
        builder = builder.show_close_button(show_close_button);
    }
    builder.child_with_class(children.map(|children| children()), class)
}

#[leptos::component]
pub fn DialogOverlay(
    #[prop(optional)] children: Option<Children>,
    open: RwSignal<bool>,
    #[prop(into)] label: String,
) -> impl IntoView {
    dialog_overlay(open, label).child(children.map(|children| children()))
}

#[leptos::component]
pub fn DialogPanel(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    dialog_content_with_class(class).child(children.map(|children| children()))
}
