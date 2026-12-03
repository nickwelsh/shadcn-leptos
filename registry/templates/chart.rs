use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub chart_style {
        slots: {
            base: "{{chart.ChartContainer.div1}} min-w-0",
            legend: "{{chart.ChartLegendContent.div1}}",
            legend_item: "{{chart.ChartLegendContent.div2}}",
            swatch: "{{chart.ChartLegendContent.div3}}",
            plot: "h-full w-full overflow-visible",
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
}
pub fn chart(label: impl Into<String>) -> ChartBuilder {
    ChartBuilder {
        label: label.into(),
        kind: ChartKind::Bar,
    }
}
impl ChartBuilder {
    pub fn kind(mut self, kind: ChartKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn data(self, points: impl IntoIterator<Item = ChartPoint>) -> impl IntoView {
        use leptos::svg;
        let points = points
            .into_iter()
            .filter(|p| p.value.is_finite())
            .collect::<Vec<_>>();
        let min = points.iter().fold(0.0_f64, |v, p| v.min(p.value));
        let max = points.iter().fold(0.0_f64, |v, p| v.max(p.value));
        let range = if max > min { max - min } else { 1.0 };
        let y = |v: f64| 145. - 135. * (v - min) / range;
        let step = 300. / points.len().max(1) as f64;
        let x = |i: usize| 10. + step * (i as f64 + 0.5);
        let color = |i: usize| format!("var(--chart-{})", i % 5 + 1);
        let mut marks = Vec::new();
        if matches!(self.kind, ChartKind::Line | ChartKind::Area) && !points.is_empty() {
            let path = points
                .iter()
                .enumerate()
                .map(|(i, p)| format!("{} {}", x(i), y(p.value)))
                .collect::<Vec<_>>()
                .join(" L ");
            if matches!(self.kind, ChartKind::Area) {
                marks.push(
                    svg::path()
                        .attr(
                            "d",
                            format!(
                                "M {} {} L {path} L {} {} Z",
                                x(0),
                                y(0.),
                                x(points.len() - 1),
                                y(0.)
                            ),
                        )
                        .attr("fill", color(0))
                        .attr("fill-opacity", "0.2")
                        .into_any(),
                );
            }
            marks.push(
                svg::path()
                    .attr("d", format!("M {path}"))
                    .attr("stroke", color(0))
                    .attr("stroke-width", "2")
                    .attr("fill", "none")
                    .into_any(),
            );
        }
        let sum = points.iter().map(|p| p.value.max(0.)).sum::<f64>();
        let mut offset = 0.;
        for (i, p) in points.iter().enumerate() {
            let title = svg::title().child(format!("{}: {}", p.label, p.value));
            let fill = color(i);
            let mark = match self.kind {
                ChartKind::Bar => svg::rect()
                    .attr("x", (x(i) - step * 0.35).to_string())
                    .attr("width", (step * 0.7).to_string())
                    .attr("y", y(p.value).min(y(0.)).to_string())
                    .attr("height", (y(p.value) - y(0.)).abs().to_string())
                    .attr("fill", fill)
                    .child(title)
                    .into_any(),
                ChartKind::Line | ChartKind::Area => svg::circle()
                    .attr("cx", x(i).to_string())
                    .attr("cy", y(p.value).to_string())
                    .attr("r", "3")
                    .attr("fill", color(0))
                    .child(title)
                    .into_any(),
                ChartKind::Pie => {
                    if p.value <= 0. || sum == 0. {
                        continue;
                    }
                    let fraction = 100. * p.value / sum;
                    let start = offset;
                    offset += fraction;
                    svg::circle()
                        .attr("cx", "160")
                        .attr("cy", "80")
                        .attr("r", "36")
                        .attr("pathLength", "100")
                        .attr("fill", "none")
                        .attr("stroke", fill)
                        .attr("stroke-width", "72")
                        .attr(
                            "stroke-dasharray",
                            format!("{fraction} {}", 100. - fraction),
                        )
                        .attr("stroke-dashoffset", (-start).to_string())
                        .attr("transform", "rotate(-90 160 80)")
                        .child(title)
                        .into_any()
                }
            };
            marks.push(mark);
        }
        let plot = svg::svg()
            .attr("role", "img")
            .attr("aria-label", self.label.clone())
            .attr("viewBox", "0 0 320 160")
            .class(chart_style().plot().classes())
            .child(marks);
        let legend = html::ul().class(chart_style().legend().classes()).child(
            points
                .into_iter()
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
                                    if matches!(self.kind, ChartKind::Line | ChartKind::Area) {
                                        color(0)
                                    } else {
                                        color(i)
                                    }
                                )),
                            format!("{}: {}", p.label, p.value),
                        ))
                })
                .collect_view(),
        );
        html::figure().attr("data-slot", "chart").child((
            html::figcaption()
                .class(chart_style().caption().classes())
                .child(self.label),
            html::div()
                .class(chart_style().base().classes())
                .child(plot),
            legend,
        ))
    }
}
