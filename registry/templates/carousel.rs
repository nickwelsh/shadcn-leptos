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

pub struct CarouselBuilder {
    orientation: CarouselOrientation,
    label: String,
    variant: ButtonVariant,
    size: ButtonSize,
    track_class: String,
}
pub fn carousel(label: impl Into<String>) -> CarouselBuilder {
    CarouselBuilder {
        label: label.into(),
        orientation: CarouselOrientation::Horizontal,
        variant: ButtonVariant::Outline,
        size: ButtonSize::IconSm,
        track_class: String::new(),
    }
}
impl CarouselBuilder {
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
        let current = RwSignal::new(0usize);
        let vertical = self.orientation == CarouselOrientation::Vertical;
        let drag = RwSignal::new(None::<(i32, i32, i32, bool)>);
        let styles = move || carousel_style().orientation(self.orientation);
        let go = move |forward: bool| {
            let index = current.get_untracked();
            let next = if forward {
                index.saturating_add(1).min(total.saturating_sub(1))
            } else {
                index.saturating_sub(1)
            };
            if let (Some(el), Some(track)) = (viewport.get_untracked(), track.get_untracked()) {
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
                current.set(next);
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
            .on(leptos::ev::pointerdown, move |e| {
                // Touch and trackpad scrolling already use the browser's scroll snapping.
                if e.pointer_type() != "mouse" || e.button() != 0 {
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
            .on(leptos::ev::lostpointercapture, move |_| {
                if let Some(el) = viewport.get_untracked() {
                    let _ = leptos::web_sys::HtmlElement::style(&el)
                        .remove_property("scroll-snap-type");
                }
                drag.set(None);
            })
            .on(leptos::ev::scroll, move |_| {
                if let (Some(el), Some(track)) = (viewport.get_untracked(), track.get_untracked()) {
                    let (offset, extent) = if vertical {
                        (el.scroll_top(), track.client_height())
                    } else {
                        (el.scroll_left(), track.client_width())
                    };
                    if extent > 0 {
                        current.set((f64::from(offset).abs() / f64::from(extent)).round() as usize);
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
                    if forward {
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
        html::section()
            .attr("aria-label", self.label)
            .attr("aria-roledescription", "carousel")
            .attr("tabindex", "0")
            .attr("data-slot", "carousel")
            .class(styles().base().classes())
            .on(leptos::ev::keydown, move |event| {
                let forward = match event.key().as_str() {
                    "ArrowRight" => true,
                    "ArrowLeft" => false,
                    _ => return,
                };
                event.prevent_default();
                go(forward);
            })
            .child((scroll, control(false), control(true)))
    }
}
