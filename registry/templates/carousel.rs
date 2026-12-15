use super::button::{ButtonSize, ButtonVariant, button_style};
use super::icons::CAROUSEL_NEXT;
use super::icons::CAROUSEL_PREVIOUS;
use super::icons::icon;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub carousel_style {
        slots: {
            base: "{{carousel.Carousel.div1}}",
            viewport: "{{carousel.CarouselContent.div1}} snap-mandatory [scrollbar-width:none]",
            track: "{{carousel.CarouselContent.div2}} [transform:translate3d(0,0,0)]",
            item: "{{carousel.CarouselItem.div1}} snap-start",
            previous: "{{carousel.CarouselPrevious.Button1}}",
            next: "{{carousel.CarouselNext.Button1}}",
        },
        variants: {
            orientation: {
                Horizontal => { viewport: "overflow-x-auto snap-x", track: "-ml-4", item: "pl-4", previous: "inset-y-0 -left-12 my-auto", next: "inset-y-0 -right-12 my-auto" },
                Vertical => { base: "h-full min-h-0", viewport: "h-full overflow-y-auto snap-y", track: "-mt-4 h-full flex-col", item: "pt-4", previous: "-top-12 left-1/2 -translate-x-1/2 rotate-90", next: "-bottom-12 left-1/2 -translate-x-1/2 rotate-90" },
            },
        },
        defaults: {orientation: Horizontal},
    }
}

pub use carousel_style::Orientation as CarouselOrientation;

/// Share this controller with buttons, pagination, or application extensions.
#[derive(Clone, Copy)]
pub struct CarouselController {
    pub selected: RwSignal<usize>,
    pub count: RwSignal<usize>,
    looping: RwSignal<bool>,
    requested: RwSignal<usize>,
    orientation: RwSignal<CarouselOrientation>,
}
impl Default for CarouselController {
    fn default() -> Self {
        Self::new()
    }
}
impl CarouselController {
    pub fn new() -> Self {
        Self {
            selected: RwSignal::new(0),
            count: RwSignal::new(0),
            looping: RwSignal::new(false),
            requested: RwSignal::new(0),
            orientation: RwSignal::new(CarouselOrientation::Horizontal),
        }
    }
    pub fn scroll_to(self, index: usize) {
        let index = index.min(self.count.get_untracked().saturating_sub(1));
        self.selected.set(index);
        self.requested.set(index);
    }
    pub fn next(self) {
        let n = self.count.get_untracked();
        let i = self.selected.get_untracked().saturating_add(1);
        self.scroll_to(if self.looping.get_untracked() && i >= n {
            0
        } else {
            i
        });
    }
    pub fn previous(self) {
        let i = self.selected.get_untracked();
        self.scroll_to(if self.looping.get_untracked() && i == 0 {
            self.count.get_untracked().saturating_sub(1)
        } else {
            i.saturating_sub(1)
        });
    }
}

pub fn carousel_item() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    carousel_item_with_class(None)
}

fn carousel_item_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = carousel_style().item().classes();
    html::div()
        .attr("data-slot", "carousel-item")
        .attr("role", "group")
        .attr("aria-roledescription", "slide")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn carousel_root(
    label: impl Into<String>,
) -> html::HtmlElement<html::Section, impl leptos::attr::Attribute, ()> {
    carousel_root_with_class(label, None)
}

fn carousel_root_with_class(
    label: impl Into<String>,
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Section, impl leptos::attr::Attribute, ()> {
    let base = carousel_style().base().classes();
    html::section()
        .attr("aria-label", label.into())
        .attr("aria-roledescription", "carousel")
        .attr("data-slot", "carousel")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
pub fn carousel_previous(controller: CarouselController) -> impl IntoView {
    carousel_control(controller, false)
}
pub fn carousel_next(controller: CarouselController) -> impl IntoView {
    carousel_control(controller, true)
}
fn carousel_control(controller: CarouselController, forward: bool) -> impl IntoView {
    html::button()
        .attr("type", "button")
        .attr(
            "data-slot",
            if forward {
                "carousel-next"
            } else {
                "carousel-previous"
            },
        )
        .attr("data-variant", "outline")
        .attr("data-size", "icon-sm")
        .attr(
            "aria-label",
            if forward {
                "Next slide"
            } else {
                "Previous slide"
            },
        )
        .class(move || {
            let style = carousel_style().orientation(controller.orientation.get());
            button_style()
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::IconSm)
                .base()
                .class(if forward {
                    style.next().classes()
                } else {
                    style.previous().classes()
                })
                .classes()
        })
        .disabled(move || {
            if controller.looping.get() {
                controller.count.get() < 2
            } else if forward {
                controller.selected.get() + 1 >= controller.count.get()
            } else {
                controller.selected.get() == 0
            }
        })
        .on(leptos::ev::click, move |_| {
            if forward {
                controller.next();
            } else {
                controller.previous();
            }
        })
        .child(icon(
            if forward {
                CAROUSEL_NEXT
            } else {
                CAROUSEL_PREVIOUS
            },
            "rtl:rotate-180".into(),
        ))
}

pub struct CarouselBuilder {
    orientation: CarouselOrientation,
    label: String,
    variant: ButtonVariant,
    size: ButtonSize,
    track_class: String,
    controller: Option<CarouselController>,
    looping: bool,
    controls: bool,
    on_select: Option<Callback<usize>>,
    content_only: bool,
}
pub fn carousel(label: impl Into<String>) -> CarouselBuilder {
    CarouselBuilder {
        label: label.into(),
        orientation: CarouselOrientation::Horizontal,
        variant: ButtonVariant::Outline,
        size: ButtonSize::IconSm,
        track_class: String::new(),
        controller: None,
        looping: false,
        controls: true,
        on_select: None,
        content_only: false,
    }
}
impl CarouselBuilder {
    /// A standalone viewport/track for composition inside a custom root.
    pub fn content<V: IntoView + 'static>(
        mut self,
        slides: impl IntoIterator<Item = V>,
    ) -> impl IntoView {
        self.content_only = true;
        self.slides(slides)
    }
    pub fn controller(mut self, controller: CarouselController) -> Self {
        self.controller = Some(controller);
        self
    }
    pub fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }
    /// Hide built-in controls to place controller-driven buttons anywhere.
    pub fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
        self
    }
    pub fn on_select(mut self, f: impl Fn(usize) + Send + Sync + 'static) -> Self {
        self.on_select = Some(Callback::new(f));
        self
    }
    pub fn orientation(mut self, orientation: CarouselOrientation) -> Self {
        self.orientation = orientation;
        self
    }
    pub fn control_variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn control_size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }
    pub fn track_class(mut self, class: impl Into<String>) -> Self {
        self.track_class = class.into();
        self
    }
    pub fn slides<V: IntoView + 'static>(
        self,
        slides: impl IntoIterator<Item = V>,
    ) -> impl IntoView {
        let slides: Vec<_> = slides.into_iter().collect();
        let total = slides.len();
        let viewport = NodeRef::<html::Div>::new();
        let track = NodeRef::<html::Div>::new();
        let controller = self.controller.unwrap_or_default();
        controller.count.set(total);
        controller.looping.set(self.looping);
        controller.orientation.set(self.orientation);
        let current = controller.selected;
        let looping = self.looping;
        let on_select = self.on_select;
        let vertical = self.orientation == CarouselOrientation::Vertical;
        let drag = RwSignal::new(None::<(i32, i32, i32, bool)>);
        let wheel_gesture = RwSignal::new((0.0_f64, 0.0_f64, false));
        let styles = move || carousel_style().orientation(self.orientation);
        Effect::new(move |_| {
            let next = controller.requested.get().min(total.saturating_sub(1));
            if let (Some(el), Some(track)) = (viewport.get(), track.get()) {
                let direction = if el.closest("[dir=rtl]").ok().flatten().is_some() {
                    -1
                } else {
                    1
                };
                if vertical {
                    el.set_scroll_top(track.client_height() * next as i32);
                } else {
                    el.set_scroll_left(direction * track.client_width() * next as i32);
                }
            }
        });
        Effect::new(move |previous: Option<usize>| {
            let next = current.get();
            if previous != Some(next) {
                if let Some(f) = on_select {
                    f.run(next);
                }
            }
            next
        });
        let go = move |forward: bool| {
            if forward {
                controller.next();
            } else {
                controller.previous();
            }
        };
        let slide_views = slides
            .into_iter()
            .enumerate()
            .map(|(i, v)| {
                html::div()
                    .attr("role", "group")
                    .attr("aria-roledescription", "slide")
                    .attr("aria-label", format!("{} of {}", i + 1, total))
                    .attr("data-slot", "carousel-item")
                    .class(styles().item().classes())
                    .child(v)
            })
            .collect_view();
        let scroll = html::div()
            .node_ref(viewport)
            .attr("data-slot", "carousel-content")
            .class(styles().viewport().classes())
            // At loop boundaries a native scroll container cannot overscroll to
            // another slide. Handle the primary touch axis ourselves only when
            // looping; preserve page panning on the perpendicular axis.
            .style(if !looping {
                ""
            } else if vertical {
                "touch-action:pan-x pinch-zoom"
            } else {
                "touch-action:pan-y pinch-zoom"
            })
            .on(leptos::ev::pointerdown, move |e| {
                if (e.pointer_type() != "mouse" && !looping) || e.button() != 0 {
                    return;
                }
                let target = event_target::<leptos::web_sys::Element>(&e);
                if target
                    .closest("input, textarea, select, [contenteditable=true]")
                    .ok()
                    .flatten()
                    .is_some()
                {
                    return;
                }
                if let Some(el) = viewport.get_untracked() {
                    // Text selection can auto-scroll hidden slides during a
                    // held drag. Preserve focus on embedded actions, though.
                    if target.closest("button, a[href]").ok().flatten().is_none() {
                        e.prevent_default();
                    }
                    let (at, offset) = if vertical {
                        (e.client_y(), el.scroll_top())
                    } else {
                        (e.client_x(), el.scroll_left())
                    };
                    drag.set(Some((e.pointer_id(), at, offset, false)));
                }
            })
            .on(leptos::ev::pointermove, move |e| {
                if let (Some((id, at, offset, moved)), Some(el)) =
                    (drag.get_untracked(), viewport.get_untracked())
                {
                    if id != e.pointer_id() || e.buttons() != 1 {
                        return;
                    }
                    let delta = at - if vertical { e.client_y() } else { e.client_x() };
                    if !moved {
                        if delta.abs() < 4 {
                            return;
                        }
                        let _ = el.set_pointer_capture(id);
                        let _ = leptos::web_sys::HtmlElement::style(&el)
                            .set_property("scroll-snap-type", "none");
                        drag.set(Some((id, at, offset, true)));
                    }
                    if vertical {
                        el.set_scroll_top(offset + delta);
                    } else {
                        el.set_scroll_left(offset + delta);
                    }
                }
            })
            .on(leptos::ev::pointerup, move |e| {
                if looping {
                    if let Some((id, at, original_offset, true)) = drag.get_untracked() {
                        if id != e.pointer_id() {
                            return;
                        }
                        let mut delta = at - if vertical { e.client_y() } else { e.client_x() };
                        if !vertical
                            && viewport
                                .get_untracked()
                                .is_some_and(|el| el.closest("[dir=rtl]").ok().flatten().is_some())
                        {
                            delta = -delta;
                        }
                        let extent = track.get_untracked().map_or(0, |el| {
                            if vertical {
                                el.client_height()
                            } else {
                                el.client_width()
                            }
                        });
                        let started = if extent > 0 {
                            (original_offset.abs() as f64 / extent as f64).round() as usize
                        } else {
                            0
                        };
                        if delta > 40 && started + 1 == total {
                            go(true);
                        } else if delta < -40 && started == 0 {
                            go(false);
                        }
                    }
                }
            })
            .on(leptos::ev::lostpointercapture, move |_| {
                if let Some(el) = viewport.get_untracked() {
                    let _ = leptos::web_sys::HtmlElement::style(&el)
                        .remove_property("scroll-snap-type");
                }
                drag.set(None);
            })
            .on(leptos::ev::pointercancel, move |_| {
                if let Some(el) = viewport.get_untracked() {
                    let _ = leptos::web_sys::HtmlElement::style(&el)
                        .remove_property("scroll-snap-type");
                }
                drag.set(None);
            })
            .on(leptos::ev::wheel, move |e| {
                if !looping || total < 2 || e.ctrl_key() {
                    return;
                }
                let Some(el) = viewport.get_untracked() else {
                    return;
                };
                let mut delta = if vertical { e.delta_y() } else { e.delta_x() };
                let cross = if vertical { e.delta_x() } else { e.delta_y() };
                if delta.abs() < cross.abs() || delta == 0. {
                    return;
                }
                let (offset, range, extent) = if vertical {
                    (
                        el.scroll_top().abs(),
                        el.scroll_height() - el.client_height(),
                        el.client_height(),
                    )
                } else {
                    if el.closest("[dir=rtl]").ok().flatten().is_some() {
                        delta = -delta;
                    }
                    (
                        el.scroll_left().abs(),
                        el.scroll_width() - el.client_width(),
                        el.client_width(),
                    )
                };
                delta *= match e.delta_mode() {
                    1 => 16.,
                    2 => extent as f64,
                    _ => 1.,
                };
                let now = e.time_stamp();
                let (last, mut accumulated, mut wrapped) = wheel_gesture.get_untracked();
                if now - last > 180. {
                    accumulated = 0.;
                    wrapped = false;
                }
                if wrapped {
                    // Do not let the same gesture's momentum immediately undo
                    // the wrap. A later wheel gesture scrolls normally again.
                    e.prevent_default();
                } else if (offset <= 1 && delta < 0.) || (offset >= range - 1 && delta > 0.) {
                    e.prevent_default();
                    if accumulated.signum() != delta.signum() {
                        accumulated = 0.;
                    }
                    accumulated += delta;
                    if accumulated.abs() >= 40. {
                        controller.scroll_to(if delta > 0. { 0 } else { total - 1 });
                        wrapped = true;
                    }
                } else {
                    accumulated = 0.;
                }
                wheel_gesture.set((now, accumulated, wrapped));
            })
            .on(leptos::ev::scroll, move |_| {
                if let (Some(el), Some(track)) = (viewport.get_untracked(), track.get_untracked()) {
                    let (offset, extent) = if vertical {
                        (el.scroll_top(), track.client_height())
                    } else {
                        (el.scroll_left(), track.client_width())
                    };
                    if extent > 0 {
                        let next = ((f64::from(offset).abs() / f64::from(extent)).round() as usize)
                            .min(total.saturating_sub(1));
                        if next != current.get_untracked() {
                            current.set(next);
                        }
                    }
                }
            })
            .child(
                html::div()
                    .node_ref(track)
                    .class(styles().track().class(self.track_class).classes())
                    .child(slide_views),
            );
        let control = move |forward| {
            html::button()
                .attr("type", "button")
                .attr(
                    "data-slot",
                    if forward {
                        "carousel-next"
                    } else {
                        "carousel-previous"
                    },
                )
                .attr("data-variant", self.variant.as_str())
                .attr("data-size", self.size.as_str())
                .attr(
                    "aria-label",
                    if forward {
                        "Next slide"
                    } else {
                        "Previous slide"
                    },
                )
                .class(
                    button_style()
                        .variant(self.variant)
                        .size(self.size)
                        .base()
                        .class(if forward {
                            styles().next().classes()
                        } else {
                            styles().previous().classes()
                        })
                        .classes(),
                )
                .disabled(move || {
                    if looping {
                        total < 2
                    } else if forward {
                        current.get() + 1 >= total
                    } else {
                        current.get() == 0
                    }
                })
                .on(leptos::ev::click, move |_| go(forward))
                .child(icon(
                    if forward {
                        CAROUSEL_NEXT
                    } else {
                        CAROUSEL_PREVIOUS
                    },
                    "rtl:rotate-180".into(),
                ))
        };
        if self.content_only {
            return scroll.into_any();
        }
        html::section()
            .attr("aria-label", self.label)
            .attr("aria-roledescription", "carousel")
            .attr("tabindex", "0")
            .attr("data-slot", "carousel")
            .class(styles().base().classes())
            .on(leptos::ev::keydown, move |event| {
                let forward = match event.key().as_str() {
                    // Embla's shadcn wrapper keeps Left/Right navigation even
                    // for a vertical carousel. Retain that native builder API;
                    // Up/Down are additional orientation-aware shortcuts.
                    "ArrowRight" => true,
                    "ArrowLeft" => false,
                    "ArrowDown" if vertical => true,
                    "ArrowUp" if vertical => false,
                    _ => return,
                };
                event.prevent_default();
                go(forward);
            })
            .child((
                scroll,
                self.controls.then(|| control(false)),
                self.controls.then(|| control(true)),
            ))
            .into_any()
    }
}

#[leptos::component]
pub fn CarouselItem(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    carousel_item_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CarouselRoot(
    #[prop(optional)] children: Option<Children>,
    #[prop(into)] label: String,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    carousel_root_with_class(label, class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn CarouselPrevious(controller: CarouselController) -> impl IntoView {
    carousel_previous(controller)
}

#[leptos::component]
pub fn CarouselNext(controller: CarouselController) -> impl IntoView {
    carousel_next(controller)
}

#[leptos::component]
pub fn Carousel(
    #[prop(into)] label: String,
    #[prop(optional)] controller: Option<CarouselController>,
    #[prop(optional)] looping: Option<bool>,
    #[prop(optional)] controls: Option<bool>,
    #[prop(optional)] on_select: Option<Callback<usize>>,
    #[prop(optional)] orientation: Option<CarouselOrientation>,
    #[prop(optional)] control_variant: Option<ButtonVariant>,
    #[prop(optional)] control_size: Option<ButtonSize>,
    #[prop(optional, into)] track_class: Option<String>,
    slides: Vec<AnyView>,
) -> impl IntoView {
    let mut builder = carousel(label);
    if let Some(controller) = controller {
        builder = builder.controller(controller);
    }
    if let Some(looping) = looping {
        builder = builder.looping(looping);
    }
    if let Some(controls) = controls {
        builder = builder.controls(controls);
    }
    if let Some(on_select) = on_select {
        builder = builder.on_select(move |a| on_select.run(a));
    }
    if let Some(orientation) = orientation {
        builder = builder.orientation(orientation);
    }
    if let Some(control_variant) = control_variant {
        builder = builder.control_variant(control_variant);
    }
    if let Some(control_size) = control_size {
        builder = builder.control_size(control_size);
    }
    if let Some(track_class) = track_class {
        builder = builder.track_class(track_class);
    }
    builder.slides(slides)
}
