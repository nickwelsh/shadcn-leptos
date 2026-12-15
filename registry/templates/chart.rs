use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub chart_style {
        slots: {
            base: "{{chart.ChartContainer.div1}} relative min-w-0",
            legend: "{{chart.ChartLegendContent.div1}} pt-3 text-xs",
            legend_item: "{{chart.ChartLegendContent.div2}}",
            swatch: "{{chart.ChartLegendContent.div3}}",
            plot: "absolute start-0 top-0 overflow-hidden",
            caption: "sr-only",
        },
    }
}

#[derive(Clone, Copy, Default)]
pub enum ChartKind {
    #[default]
    Bar,
    Line,
    Area,
    Pie,
}
#[derive(Clone)]
pub struct ChartPoint {
    pub label: String,
    pub value: f64,
}
impl ChartPoint {
    pub fn new(label: impl Into<String>, value: f64) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}
#[derive(Clone)]
pub struct ChartSeries {
    pub key: String,
    pub label: String,
    pub color: String,
    pub points: Vec<ChartPoint>,
}
impl ChartSeries {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        points: impl IntoIterator<Item = ChartPoint>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            color: String::new(),
            points: points.into_iter().filter(|p| p.value.is_finite()).collect(),
        }
    }
    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = value.into();
        self
    }
}
pub fn chart_container() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    chart_container_with_class(None)
}

fn chart_container_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = chart_style().base().classes();
    html::div()
        .attr("data-slot", "chart")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}
/// Scoped CSS-variable composition, usable independently of the chart recipe.
pub fn chart_series_style(series: &[ChartSeries]) -> String {
    series
        .iter()
        .enumerate()
        .map(|(i, s)| {
            format!(
                "--color-{}:{}",
                s.key,
                if s.color.is_empty() {
                    color(i)
                } else {
                    s.color.clone()
                }
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}
pub struct ChartBuilder {
    label: String,
    kind: ChartKind,
    legend: bool,
    class: String,
    legend_content: Option<StoredValue<Box<dyn Fn(Vec<ChartSeries>) -> AnyView + Send + Sync>>>,
}
pub fn chart(label: impl Into<String>) -> ChartBuilder {
    ChartBuilder {
        label: label.into(),
        kind: ChartKind::Bar,
        legend: true,
        class: String::new(),
        legend_content: None,
    }
}
impl ChartBuilder {
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }
    pub fn legend_content<V: IntoView + 'static>(
        mut self,
        f: impl Fn(Vec<ChartSeries>) -> V + Send + Sync + 'static,
    ) -> Self {
        self.legend_content = Some(StoredValue::new(Box::new(move |s| f(s).into_any())));
        self
    }
    /// Series share a Cartesian scale; bars are grouped and line/area plots overlay.
    pub fn series(self, series: impl IntoIterator<Item = ChartSeries>) -> impl IntoView {
        let series = series.into_iter().collect::<Vec<_>>();
        let node = NodeRef::<html::Div>::new();
        let size = RwSignal::new((320, 200));
        let active = RwSignal::new(None::<String>);
        Effect::new(move |_| {
            use leptos::wasm_bindgen::{JsCast, closure::Closure};
            let Some(el) = node.get() else { return };
            let measure = move || {
                if let Some(el) = node.get_untracked() {
                    size.set((el.client_width(), el.client_height()));
                }
            };
            measure();
            let callback = Closure::wrap(Box::new(measure) as Box<dyn FnMut()>);
            if let Ok(observer) =
                leptos::web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref())
            {
                observer.observe(&el);
                let observer = StoredValue::new_local((observer, callback));
                on_cleanup(move || observer.with_value(|(o, _)| o.disconnect()));
            }
        });
        let min = series
            .iter()
            .flat_map(|s| &s.points)
            .fold(0.0_f64, |v, p| v.min(p.value));
        let max = series
            .iter()
            .flat_map(|s| &s.points)
            .fold(0.0_f64, |v, p| v.max(p.value));
        let legend = if let Some(f) = self.legend_content {
            f.with_value(|f| f(series.clone()))
        } else {
            html::ul()
                .class(if self.legend {
                    chart_style().legend().classes()
                } else {
                    chart_style().caption().classes()
                })
                .child(
                    series
                        .iter()
                        .enumerate()
                        .map(|(i, s)| {
                            html::li()
                                .class(chart_style().legend_item().classes())
                                .child((
                                    html::span()
                                        .attr("aria-hidden", "true")
                                        .class(chart_style().swatch().classes())
                                        .style(format!(
                                            "background-color:{}",
                                            if s.color.is_empty() {
                                                color(i)
                                            } else {
                                                s.color.clone()
                                            }
                                        )),
                                    s.label.clone(),
                                ))
                        })
                        .collect_view(),
                )
                .into_any()
        };
        let style = chart_series_style(&series);
        let label = self.label.clone();
        html::figure().child((html::figcaption().class(chart_style().caption().classes()).child(self.label),
            chart_container().node_ref(node).class(chart_style().base().class(self.class).classes()).style(style).child((move || {
                let (w,h) = size.get();
                series.iter().enumerate().map(|(i,s)| {
                    let tooltips = s.points.iter().map(|p| series.iter().filter_map(|other| other.points.iter().find(|point| point.label == p.label).map(|point| format!("{}: {}", other.label, point.value))).collect::<Vec<_>>().join(" / ")).collect();
                    plot(&s.points, self.kind, &label, w as f64, h as f64, Some(SeriesPlot { index: i, count: series.len(), min, max, color: if s.color.is_empty() { color(i) } else { s.color.clone() }, active, label: s.label.clone(), tooltips }))
                }).collect_view()
            }, move || active.get().map(|text| html::div().attr("role", "tooltip").class("absolute top-2 right-2 rounded-md border bg-background px-3 py-2 text-xs shadow-md pointer-events-none").child(text)))), legend))
    }
    pub fn legend(mut self, show: bool) -> Self {
        self.legend = show;
        self
    }
    pub fn kind(mut self, kind: ChartKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn data(self, points: impl IntoIterator<Item = ChartPoint>) -> impl IntoView {
        let points = points
            .into_iter()
            .filter(|p| p.value.is_finite())
            .collect::<Vec<_>>();
        if self.legend_content.is_some() {
            let label = self.label.clone();
            return self
                .series([ChartSeries::new("value", label, points)])
                .into_any();
        }
        let plot_area = NodeRef::<html::Div>::new();
        let size = RwSignal::new((320, 200));
        Effect::new(move |_| {
            use leptos::wasm_bindgen::{JsCast, closure::Closure};
            let Some(el) = plot_area.get() else { return };
            let measure = move || {
                if let Some(el) = plot_area.get_untracked() {
                    let next = (el.client_width(), el.client_height());
                    if size.get_untracked() != next {
                        size.set(next);
                    }
                }
            };
            measure();
            let callback = Closure::wrap(Box::new(measure) as Box<dyn FnMut()>);
            if let Ok(observer) =
                leptos::web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref())
            {
                observer.observe(&el);
                let observer = StoredValue::new_local((observer, callback));
                on_cleanup(move || observer.with_value(|(o, _)| o.disconnect()));
            }
        });
        let kind = self.kind;
        let legend = html::ul()
            .class(if self.legend {
                chart_style().legend().classes()
            } else {
                chart_style().caption().classes()
            })
            .child(
                points
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        html::li()
                            .class(chart_style().legend_item().classes())
                            .child((
                                html::span()
                                    .attr("aria-hidden", "true")
                                    .class(chart_style().swatch().classes())
                                    .style(format!(
                                        "background-color:{}",
                                        color(if matches!(kind, ChartKind::Pie) { i } else { 0 })
                                    )),
                                format!("{}: {}", p.label, p.value),
                            ))
                    })
                    .collect_view(),
            );
        html::figure()
            .child((
                html::figcaption()
                    .class(chart_style().caption().classes())
                    .child(self.label.clone()),
                html::div()
                    .node_ref(plot_area)
                    .attr("data-slot", "chart")
                    .class(chart_style().base().class(self.class).classes())
                    .child(move || {
                        let (w, h) = size.get();
                        plot(&points, kind, &self.label, w as f64, h as f64, None)
                    }),
                legend,
            ))
            .into_any()
    }
}

fn color(i: usize) -> String {
    format!("var(--chart-{})", i % 5 + 1)
}

#[derive(Clone)]
struct SeriesPlot {
    index: usize,
    count: usize,
    min: f64,
    max: f64,
    color: String,
    active: RwSignal<Option<String>>,
    label: String,
    tooltips: Vec<String>,
}
fn plot(
    points: &[ChartPoint],
    kind: ChartKind,
    label: &str,
    width: f64,
    height: f64,
    series: Option<SeriesPlot>,
) -> impl IntoView + use<> {
    use leptos::svg;
    let min = series.as_ref().map_or_else(
        || points.iter().fold(0.0_f64, |v, p| v.min(p.value)),
        |s| s.min,
    );
    let max = series.as_ref().map_or_else(
        || points.iter().fold(0.0_f64, |v, p| v.max(p.value)),
        |s| s.max,
    );
    let series_color = series
        .as_ref()
        .map_or_else(|| color(0), |s| s.color.clone());
    let range = if max > min { max - min } else { 1.0 };
    // Recharts' standalone Cartesian plots have a 5px margin on every side.
    let w = (width - 10.).max(0.);
    let h = (height - 10.).max(0.);
    let y = |v: f64| 5. + h * (1. - (v - min) / range);
    let step = w / points.len().max(1) as f64;
    let x = |i: usize| {
        if points.len() < 2 {
            width / 2.
        } else {
            5. + w * i as f64 / (points.len() - 1) as f64
        }
    };
    let mut marks = Vec::new();
    if matches!(kind, ChartKind::Line | ChartKind::Area) && !points.is_empty() {
        let path = points
            .iter()
            .enumerate()
            .map(|(i, p)| format!("{:.3} {:.3}", x(i), y(p.value)))
            .collect::<Vec<_>>()
            .join(" L ");
        if matches!(kind, ChartKind::Area) {
            // D3 closes the area by retracing every x coordinate along the baseline.
            let baseline = (0..points.len())
                .rev()
                .map(|i| format!("{:.3} {:.3}", x(i), y(0.)))
                .collect::<Vec<_>>()
                .join(" L ");
            marks.push(
                svg::path()
                    .attr("d", format!("M {path} L {baseline} Z"))
                    .attr("fill", series_color.clone())
                    .attr("fill-opacity", "0.4")
                    .into_any(),
            );
        }
        marks.push(
            svg::path()
                .attr("d", format!("M {path}"))
                .attr("stroke", series_color.clone())
                .attr(
                    "stroke-width",
                    if matches!(kind, ChartKind::Area) {
                        "1"
                    } else {
                        "2"
                    },
                )
                .attr("fill", "none")
                .into_any(),
        );
    }
    let sum = points.iter().map(|p| p.value.max(0.)).sum::<f64>();
    let mut angle = 0.0_f64;
    for (i, p) in points.iter().enumerate() {
        let title = svg::title().child(format!("{}: {}", p.label, p.value));
        let mark = match kind {
            ChartKind::Bar => {
                let count = series.as_ref().map_or(1., |s| s.count as f64);
                // Recharts rounds each grouped bar's width before positioning
                // its siblings, not the whole category before dividing it.
                let original_width = step * 0.8 / count;
                let bar_width = if original_width > 1. {
                    original_width.floor()
                } else {
                    original_width
                };
                let x = 5.
                    + step * (i as f64 + 0.1)
                    + series.as_ref().map_or(0., |s| bar_width * s.index as f64);
                let top = y(p.value).min(y(0.));
                let height = (y(p.value) - y(0.)).abs();
                svg::path()
                    .attr(
                        "d",
                        format!(
                            "M {x:.4},{top:.4} h {bar_width:.4} v {height:.4} h -{bar_width:.4} Z"
                        ),
                    )
                    .attr("fill", series_color.clone())
                    .child(title)
                    .into_any()
            }
            ChartKind::Line | ChartKind::Area => svg::circle()
                .attr("cx", x(i).to_string())
                .attr("cy", y(p.value).to_string())
                .attr("r", "4")
                .attr(
                    "fill",
                    if points.len() == 1 {
                        series_color.clone()
                    } else {
                        "transparent".into()
                    },
                )
                .child(title)
                .into_any(),
            ChartKind::Pie => {
                if p.value <= 0. || sum == 0. {
                    continue;
                }
                let (cx, cy) = (width / 2., height / 2.);
                let radius = 0.4 * w.min(h);
                let r = series.as_ref().map_or(radius, |s| {
                    radius * (s.count - s.index) as f64 / s.count as f64
                });
                let inner = series.as_ref().map_or(0., |s| {
                    radius * (s.count - s.index - 1) as f64 / s.count as f64
                });
                // Recharts interpolates each sweep to four decimal degrees before accumulating it.
                let sweep = ((p.value / sum * 360.) * 10_000.).round() / 10_000.;
                if sweep == 0. {
                    continue;
                }
                let start = angle.to_radians();
                let end = (angle + sweep.min(359.999)).to_radians();
                angle += sweep;
                svg::path()
                    .attr(
                        "d",
                        if inner > 0. { format!(
                            "M {:.4},{:.4} A {r:.4},{r:.4} 0 {},0 {:.4},{:.4} L {:.4},{:.4} A {inner:.4},{inner:.4} 0 {},1 {:.4},{:.4} Z",
                            cx+r*start.cos(), cy-r*start.sin(), u8::from(sweep>180.), cx+r*end.cos(), cy-r*end.sin(),
                            cx+inner*end.cos(), cy-inner*end.sin(), u8::from(sweep>180.), cx+inner*start.cos(), cy-inner*start.sin()
                        ) } else { format!(
                            "M {:.4},{:.4} A {r:.4},{r:.4} 0 {},0 {:.4},{:.4} L {cx},{cy} Z",
                            cx + r * start.cos(),
                            cy - r * start.sin(),
                            u8::from(sweep > 180.),
                            cx + r * end.cos(),
                            cy - r * end.sin()
                        ) },
                    )
                    .attr(
                        "fill",
                        if series.is_some() {
                            series_color.clone()
                        } else {
                            color(i)
                        },
                    )
                    .child(title)
                    .into_any()
            }
        };
        let active = series.as_ref().map(|s| s.active);
        let text = series.as_ref().and_then(|s| s.tooltips.get(i).cloned());
        marks.push(
            mark.add_any_attr((
                leptos::attr::custom::custom_attribute(
                    "data-series",
                    series.as_ref().map(|s| s.label.clone()),
                ),
                leptos::attr::custom::custom_attribute("tabindex", series.as_ref().map(|_| "0")),
                leptos::attr::custom::custom_attribute(
                    "style",
                    series.as_ref().map(|_| "pointer-events:all"),
                ),
                leptos::tachys::html::event::on(leptos::ev::mouseenter, {
                    let text = text.clone();
                    move |_| {
                        if let Some(active) = active {
                            active.set(text.clone());
                        }
                    }
                }),
                leptos::tachys::html::event::on(leptos::ev::mouseleave, move |_| {
                    if let Some(active) = active {
                        active.set(None);
                    }
                }),
                leptos::tachys::html::event::on(leptos::ev::focus, move |_| {
                    if let Some(active) = active {
                        active.set(text.clone());
                    }
                }),
                leptos::tachys::html::event::on(leptos::ev::blur, move |_| {
                    if let Some(active) = active {
                        active.set(None);
                    }
                }),
            ))
            .into_any(),
        );
    }
    svg::svg()
        .attr("role", "img")
        .attr("aria-label", label.to_owned())
        .attr("width", width.to_string())
        .attr("height", height.to_string())
        .class(chart_style().plot().classes())
        .style(if series.is_some() {
            "pointer-events:none"
        } else {
            ""
        })
        .child(marks)
}

#[leptos::component]
pub fn ChartContainer(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    chart_container_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn Chart(
    #[prop(into)] label: String,
    #[prop(optional, into)] class: Option<String>,
    #[prop(optional)] legend_content: Option<Callback<Vec<ChartSeries>, AnyView>>,
    #[prop(optional)] legend: Option<bool>,
    #[prop(optional)] kind: Option<ChartKind>,
    points: Vec<ChartPoint>,
) -> impl IntoView {
    let mut builder = chart(label);
    if let Some(class) = class {
        builder = builder.class(class);
    }
    if let Some(legend_content) = legend_content {
        builder = builder.legend_content(move |a| legend_content.run(a));
    }
    if let Some(legend) = legend {
        builder = builder.legend(legend);
    }
    if let Some(kind) = kind {
        builder = builder.kind(kind);
    }
    builder.data(points)
}
