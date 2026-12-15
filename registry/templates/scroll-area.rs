use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub scroll_area_style {
        slots: {
            base: "{{scroll-area.ScrollArea.div1}}",
            custom_base: "{{base-scroll-area.ScrollArea.ScrollAreaPrimitive_Root1}}",
            viewport: "{{base-scroll-area.ScrollArea.ScrollAreaPrimitive_Viewport1}}",
            track: "{{base-scroll-area.ScrollBar.ScrollAreaPrimitive_Scrollbar1}}",
            thumb: "{{base-scroll-area.ScrollBar.ScrollAreaPrimitive_Thumb1}}",
        },
    }
}

pub struct ScrollAreaBuilder {
    props: leptos_aria_primitives::ScrollAreaProps,
    scrollbar: Option<ScrollBar>,
}
#[derive(Clone, Copy, Default)]
pub enum ScrollBarVisibility {
    #[default]
    Auto,
    Always,
    Hover,
    Hidden,
}
#[derive(Clone)]
pub struct ScrollBar {
    pub horizontal: bool,
    pub visibility: ScrollBarVisibility,
    pub thumb_class: String,
    pub track_class: String,
}
impl Default for ScrollBar {
    fn default() -> Self {
        Self {
            horizontal: false,
            visibility: ScrollBarVisibility::Auto,
            thumb_class: String::new(),
            track_class: String::new(),
        }
    }
}
pub fn scroll_area() -> ScrollAreaBuilder {
    ScrollAreaBuilder {
        props: leptos_aria_primitives::ScrollAreaProps::builder()
            .children(Children::to_children(|| ()))
            .build(),
        scrollbar: None,
    }
}
impl ScrollAreaBuilder {
    /// Opt into a Base-style scrollbar. The viewport remains the keyboard target.
    pub fn scrollbar(mut self, scrollbar: ScrollBar) -> Self {
        self.scrollbar = Some(scrollbar);
        self
    }
    pub fn class(mut self, value: impl Into<Signal<String>>) -> Self {
        self.props.class = value.into();
        self
    }
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        self.children(move || child)
    }
    pub fn children<V: IntoView + 'static>(
        mut self,
        children: impl FnOnce() -> V + Send + 'static,
    ) -> impl IntoView {
        let styles = scroll_area_style();
        let class = self.props.class;
        if let Some(bar) = self.scrollbar {
            return custom_scroll_area(bar, class, children()).into_any();
        }
        self.props.class = Signal::derive(move || styles.base().class(class.get()).classes());
        self.props.children = Children::to_children(children);
        leptos_aria_primitives::ScrollArea(self.props)
            .add_any_attr(leptos::attr::custom::custom_attribute(
                "data-slot",
                "scroll-area",
            ))
            .into_any()
    }
}

fn custom_scroll_area(
    bar: ScrollBar,
    class: Signal<String>,
    children: impl IntoView + 'static,
) -> impl IntoView {
    let viewport = NodeRef::<html::Div>::new();
    let content = NodeRef::<html::Div>::new();
    let track = NodeRef::<html::Div>::new();
    let thumb = NodeRef::<html::Div>::new();
    let horizontal = bar.horizontal;
    let metrics = RwSignal::new((0., 0., 0.));
    // Measured geometry, not percentage guesses: Base's 16px minimum thumb,
    // track padding, thumb margins and available thumb travel all participate.
    let geometry = RwSignal::new((16., 0., 0., 0.));
    let measured = RwSignal::new(false);
    let hover = RwSignal::new(false);
    let rtl = RwSignal::new(false);
    let drag = RwSignal::new(None::<(i32, f64, f64)>);
    let sync = move || {
        let (Some(el), Some(track), Some(thumb)) = (
            viewport.get_untracked(),
            track.get_untracked(),
            thumb.get_untracked(),
        ) else {
            return;
        };
        // Older web-sys bindings expose CSSOM scroll offsets as integers.
        // Read the DOM's double directly, like Base, including zoom/subpixels.
        let offset = leptos::web_sys::js_sys::Reflect::get(
            &el,
            &if horizontal {
                "scrollLeft"
            } else {
                "scrollTop"
            }
            .into(),
        )
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.)
        .abs();
        let (client, total) = if horizontal {
            (el.client_width() as f64, el.scroll_width() as f64)
        } else {
            (el.client_height() as f64, el.scroll_height() as f64)
        };
        metrics.set((offset, client, total));
        let direction = window()
            .get_computed_style(&el)
            .ok()
            .flatten()
            .and_then(|s| s.get_property_value("direction").ok())
            .is_some_and(|v| v == "rtl");
        rtl.set(direction);
        let sum = |el: &leptos::web_sys::Element, a: &str, b: &str| {
            window()
                .get_computed_style(el)
                .ok()
                .flatten()
                .map_or(0., |s| {
                    [a, b]
                        .into_iter()
                        .map(|p| {
                            s.get_property_value(p)
                                .ok()
                                .and_then(|v| v.trim_end_matches("px").parse::<f64>().ok())
                                .unwrap_or(0.)
                        })
                        .sum::<f64>()
                })
        };
        let padding = if horizontal {
            sum(&track, "padding-left", "padding-right")
        } else {
            sum(&track, "padding-top", "padding-bottom")
        };
        let margin = if horizontal {
            sum(&thumb, "margin-left", "margin-right")
        } else {
            sum(&thumb, "margin-top", "margin-bottom")
        };
        let extent = if horizontal {
            track.offset_width() as f64
        } else {
            track.offset_height() as f64
        };
        let ratio = if total > 0. { client / total } else { 1. };
        let size = (extent.min((client - padding - margin).max(0.)) * ratio).max(16.);
        let travel = (extent - size - padding - margin).max(0.);
        geometry.set((size, travel, padding, margin));
        measured.set(true);
    };
    Effect::new(move |_| {
        use leptos::wasm_bindgen::{JsCast, closure::Closure};
        let (Some(el), Some(inner), Some(track), Some(_)) =
            (viewport.get(), content.get(), track.get(), thumb.get())
        else {
            return;
        };
        sync();
        let callback = Closure::wrap(Box::new(sync) as Box<dyn FnMut()>);
        if let Ok(observer) =
            leptos::web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref())
        {
            observer.observe(&el);
            observer.observe(&inner);
            observer.observe(&track);
            let observer = StoredValue::new_local((observer, callback));
            on_cleanup(move || observer.with_value(|(o, _)| o.disconnect()));
        }
    });
    let scroll = move |value: f64| {
        if let Some(el) = viewport.get_untracked() {
            let (_, client, total) = metrics.get_untracked();
            let mut value = value.clamp(0., (total - client).max(0.));
            if horizontal && rtl.get_untracked() {
                value = -value;
            }
            // Let the browser round the requested double. An `as i32` cast
            // truncates before the native setter and disagrees with Base.
            let _ = leptos::web_sys::js_sys::Reflect::set(
                &el,
                &if horizontal {
                    "scrollLeft"
                } else {
                    "scrollTop"
                }
                .into(),
                &value.into(),
            );
            sync();
        }
    };
    let pointer_at = move |e: &leptos::ev::PointerEvent| {
        // PointerEvent coordinates are doubles even when this web-sys version
        // inherits MouseEvent's historical integer client_x/client_y getter.
        leptos::web_sys::js_sys::Reflect::get(
            e,
            &if horizontal { "clientX" } else { "clientY" }.into(),
        )
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.)
    };
    let drag_geometry = move || {
        let (Some(track), Some(thumb)) = (track.get_untracked(), thumb.get_untracked()) else {
            return None;
        };
        let (_, _, padding, margin) = geometry.get_untracked();
        // Base paints with the computed fractional size but drags/clicks with
        // offsetWidth/offsetHeight, which the browser rounds to whole pixels.
        let (extent, size) = if horizontal {
            (track.offset_width(), thumb.offset_width())
        } else {
            (track.offset_height(), thumb.offset_height())
        };
        Some((
            size as f64,
            (extent as f64 - size as f64 - padding - margin).max(0.),
            padding,
            margin,
        ))
    };
    let keydown = move |e: leptos::ev::KeyboardEvent| {
        let (value, client, total) = metrics.get_untracked();
        let step = if rtl.get_untracked() { -40. } else { 40. };
        let next = match e.key().as_str() {
            "Home" => 0.,
            "End" => total,
            "PageDown" => value + client,
            "PageUp" => value - client,
            "ArrowDown" if !horizontal => value + 40.,
            "ArrowUp" if !horizontal => value - 40.,
            "ArrowRight" if horizontal => value + step,
            "ArrowLeft" if horizontal => value - step,
            _ => return,
        };
        e.prevent_default();
        scroll(next);
    };
    let visible = move || match bar.visibility {
        ScrollBarVisibility::Always => true,
        ScrollBarVisibility::Hidden => false,
        ScrollBarVisibility::Auto => metrics.get().2 > metrics.get().1,
        ScrollBarVisibility::Hover => {
            (hover.get() || drag.get().is_some()) && metrics.get().2 > metrics.get().1
        }
    };
    html::div().attr("data-slot", "scroll-area")
        .class(move || scroll_area_style().custom_base().class(class.get()).classes())
        .on(leptos::ev::mouseenter, move |_| hover.set(true))
        .on(leptos::ev::mouseleave, move |_| hover.set(false))
        .child((
            html::div().node_ref(viewport).attr("data-slot", "scroll-area-viewport")
                .attr("role", "region").attr("aria-label", if horizontal { "Horizontal scroll" } else { "Vertical scroll" })
                .attr("tabindex", move || if metrics.get().2 > metrics.get().1 { "0" } else { "-1" })
                .class(scroll_area_style().viewport().classes()).style("overflow:scroll;scrollbar-width:none")
                .on(leptos::ev::scroll, move |_| sync()).on(leptos::ev::keydown, keydown)
                .child(html::div().node_ref(content).attr("role", "presentation").style("min-width:fit-content").child(children)),
            html::div().node_ref(track).attr("data-slot", "scroll-area-scrollbar")
                .attr("data-orientation", if horizontal { "horizontal" } else { "vertical" })
                .attr("data-horizontal", horizontal.then_some(""))
                .attr("data-vertical", (!horizontal).then_some(""))
                .attr("hidden", move || !visible())
                .class(scroll_area_style().track().class(bar.track_class).classes())
                .style(move || format!("{}{}", if visible() { "" } else { "display:none;" }, if horizontal { "position:absolute;bottom:0;inset-inline-start:0;inset-inline-end:0;touch-action:none;user-select:none" } else { "position:absolute;top:0;bottom:0;inset-inline-end:0;touch-action:none;user-select:none" }))
                .on(leptos::ev::pointerdown, move |e| {
                    use leptos::wasm_bindgen::JsCast;
                    if e.button() != 0 { return; }
                    e.prevent_default();
                    if let Some(el) = e.current_target().and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok()) {
                        let _ = el.set_pointer_capture(e.pointer_id());
                        let at = pointer_at(&e);
                        let target = event_target::<leptos::web_sys::Element>(&e);
                        if target.closest("[data-slot=scroll-area-thumb]").ok().flatten().is_none() {
                            let rect = el.get_bounding_client_rect();
                            let Some((size,travel,padding,margin)) = drag_geometry() else { return };
                            let (_,client,total) = metrics.get_untracked();
                            let local = at - if horizontal { rect.left() } else { rect.top() };
                            if travel > 0. {
                                let ratio = (local-size/2.-padding+margin/2.)/travel;
                                scroll(if horizontal && rtl.get_untracked() { (1.-ratio)*(total-client) } else { ratio*(total-client) });
                            }
                        }
                        drag.set(Some((e.pointer_id(), at, metrics.get_untracked().0)));
                    }
                })
                .on(leptos::ev::pointermove, move |e| {
                    if let Some((id,at,before)) = drag.get_untracked() {
                        if id != e.pointer_id() { return; }
                        let Some((_,travel,_,_)) = drag_geometry() else { return };
                        let (_,client,total) = metrics.get_untracked();
                        let delta = pointer_at(&e)-at;
                        if travel > 0. { scroll(before+delta/travel*(total-client)*if horizontal && rtl.get_untracked() { -1. } else { 1. }); }
                    }
                })
                .on(leptos::ev::pointerup, move |_| drag.set(None))
                .on(leptos::ev::pointercancel, move |_| drag.set(None))
                .on(leptos::ev::lostpointercapture, move |_| drag.set(None))
                .on(leptos::ev::wheel, move |e| {
                    if e.ctrl_key() { return; }
                    let delta = if horizontal { e.delta_x() } else { e.delta_y() };
                    let (value,client,total) = metrics.get_untracked();
                    let delta = if horizontal && rtl.get_untracked() { -delta } else { delta };
                    if delta == 0. || (value <= 0. && delta < 0.) || (value >= total-client && delta > 0.) { return; }
                    e.prevent_default(); scroll(value+delta);
                })
                .child(html::div().node_ref(thumb).attr("data-slot", "scroll-area-thumb")
                    .attr("data-orientation", if horizontal { "horizontal" } else { "vertical" })
                    .class(scroll_area_style().thumb().class(bar.thumb_class).classes())
                    .style(move || {
                        let (size,travel,_,_) = geometry.get();
                        let (offset,client,total) = metrics.get();
                        let at = if total > client { (offset/(total-client)*travel).clamp(0.,travel) } else { 0. };
                        let visibility = if measured.get() { "" } else { "visibility:hidden;" };
                        if horizontal { format!("{visibility}width:{size}px;transform:translate3d({}px,0,0)", if rtl.get() { -at } else { at }) }
                        else { format!("{visibility}height:{size}px;transform:translate3d(0,{at}px,0)") }
                    })),
        ))
}

#[leptos::component]
pub fn ScrollArea(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] scrollbar: Option<ScrollBar>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    let mut builder = scroll_area();
    if let Some(scrollbar) = scrollbar {
        builder = builder.scrollbar(scrollbar);
    }
    if let Some(class) = class {
        builder = builder.class(class);
    }
    builder.children(move || children.map(|children| children()))
}
