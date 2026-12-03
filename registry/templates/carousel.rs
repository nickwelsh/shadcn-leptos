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
            track: "{{carousel.CarouselContent.div2}}",
            item: "{{carousel.CarouselItem.div1}} snap-start",
            previous: "{{carousel.CarouselPrevious.Button1}} {{button.base}} {{button.size.icon-sm}} {{button.variant.outline}}",
            next: "{{carousel.CarouselNext.Button1}} {{button.base}} {{button.size.icon-sm}} {{button.variant.outline}}",
        },
        variants: {
            orientation: {
                Horizontal => { viewport: "overflow-x-auto snap-x", previous: "start-2 top-1/2 -translate-y-1/2", next: "end-2 top-1/2 -translate-y-1/2" },
                Vertical => { base: "h-full min-h-0", viewport: "h-full overflow-y-auto snap-y", track: "h-full flex-col", previous: "top-2 start-1/2 -translate-x-1/2 rotate-90", next: "bottom-2 start-1/2 -translate-x-1/2 rotate-90" },
            },
        },
        defaults: {orientation: Horizontal},
    }
}

pub use carousel_style::Orientation as CarouselOrientation;

pub struct CarouselBuilder {
    orientation: CarouselOrientation,
    label: String,
}
pub fn carousel(label: impl Into<String>) -> CarouselBuilder {
    CarouselBuilder {
        label: label.into(),
        orientation: CarouselOrientation::Horizontal,
    }
}
impl CarouselBuilder {
    pub fn orientation(mut self, orientation: CarouselOrientation) -> Self {
        self.orientation = orientation;
        self
    }
    pub fn slides<V: IntoView + 'static>(
        self,
        slides: impl IntoIterator<Item = V>,
    ) -> impl IntoView {
        let slides: Vec<_> = slides.into_iter().collect();
        let total = slides.len();
        let viewport = NodeRef::<html::Div>::new();
        let current = RwSignal::new(0usize);
        let vertical = self.orientation == CarouselOrientation::Vertical;
        let styles = move || carousel_style().orientation(self.orientation);
        let go = move |forward: bool| {
            let index = current.get_untracked();
            let next = if forward {
                index.saturating_add(1).min(total.saturating_sub(1))
            } else {
                index.saturating_sub(1)
            };
            if let Some(el) = viewport.get_untracked() {
                let direction = if el.closest("[dir=rtl]").ok().flatten().is_some() {
                    -1
                } else {
                    1
                };
                if vertical {
                    el.set_scroll_top(el.client_height() * next as i32);
                } else {
                    el.set_scroll_left(direction * el.client_width() * next as i32);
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
            .class(styles().viewport().classes())
            .on(leptos::ev::scroll, move |_| {
                if let Some(el) = viewport.get_untracked() {
                    let (offset, extent) = if vertical {
                        (el.scroll_top(), el.client_height())
                    } else {
                        (el.scroll_left(), el.client_width())
                    };
                    if extent > 0 {
                        current.set((f64::from(offset).abs() / f64::from(extent)).round() as usize);
                    }
                }
            })
            .child(
                html::div()
                    .class(styles().track().classes())
                    .child(slide_views),
            );
        let control = move |forward| {
            html::button()
                .attr("type", "button")
                .attr(
                    "aria-label",
                    if forward {
                        "Next slide"
                    } else {
                        "Previous slide"
                    },
                )
                .class(if forward {
                    styles().next().classes()
                } else {
                    styles().previous().classes()
                })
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
                    String::new(),
                ))
        };
        html::section()
            .attr("aria-label", self.label)
            .attr("aria-roledescription", "carousel")
            .attr("tabindex", "0")
            .attr("data-slot", "carousel")
            .class(styles().base().classes())
            .on(leptos::ev::keydown, move |event| {
                let forward = match (vertical, event.key().as_str()) {
                    (true, "ArrowDown") | (false, "ArrowRight") => true,
                    (true, "ArrowUp") | (false, "ArrowLeft") => false,
                    _ => return,
                };
                event.prevent_default();
                go(forward);
            })
            .child((scroll, control(false), control(true)))
    }
}
