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
pub struct ChartBuilder {
    label: String,
    kind: ChartKind,
    legend: bool,
}
pub fn chart(label: impl Into<String>) -> ChartBuilder {
    ChartBuilder {
        label: label.into(),
        kind: ChartKind::Bar,
        legend: true,
    }
}
impl ChartBuilder {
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
        html::figure().child((
            html::figcaption()
                .class(chart_style().caption().classes())
                .child(self.label.clone()),
            html::div()
                .node_ref(plot_area)
                .attr("data-slot", "chart")
                .class(chart_style().base().classes())
                .child(move || {
                    let (w, h) = size.get();
                    plot(&points, kind, &self.label, w as f64, h as f64)
                }),
            legend,
        ))
    }
}

fn color(i: usize) -> String {
    format!("var(--chart-{})", i % 5 + 1)
}

fn plot(
    points: &[ChartPoint],
    kind: ChartKind,
    label: &str,
    width: f64,
    height: f64,
) -> impl IntoView + use<> {
    use leptos::svg;
    let min = points.iter().fold(0.0_f64, |v, p| v.min(p.value));
    let max = points.iter().fold(0.0_f64, |v, p| v.max(p.value));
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
                    .attr("fill", color(0))
                    .attr("fill-opacity", "0.4")
                    .into_any(),
            );
        }
        marks.push(
            svg::path()
                .attr("d", format!("M {path}"))
                .attr("stroke", color(0))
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
                let x = 5. + step * (i as f64 + 0.1);
                let bar_width = if step * 0.8 > 1. {
                    (step * 0.8).floor()
                } else {
                    step * 0.8
                };
                let top = y(p.value).min(y(0.));
                let height = (y(p.value) - y(0.)).abs();
                svg::path()
                    .attr(
                        "d",
                        format!(
                            "M {x:.4},{top:.4} h {bar_width:.4} v {height:.4} h -{bar_width:.4} Z"
                        ),
                    )
                    .attr("fill", color(0))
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
                        color(0)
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
                let r = 0.4 * w.min(h);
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
                        format!(
                            "M {:.4},{:.4} A {r:.4},{r:.4} 0 {},0 {:.4},{:.4} L {cx},{cy} Z",
                            cx + r * start.cos(),
                            cy - r * start.sin(),
                            u8::from(sweep > 180.),
                            cx + r * end.cos(),
                            cy - r * end.sin()
                        ),
                    )
                    .attr("fill", color(i))
                    .child(title)
                    .into_any()
            }
        };
        marks.push(mark);
    }
    svg::svg()
        .attr("role", "img")
        .attr("aria-label", label.to_owned())
        .attr("width", width.to_string())
        .attr("height", height.to_string())
        .class(chart_style().plot().classes())
        .child(marks)
}
