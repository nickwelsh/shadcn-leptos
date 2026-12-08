use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub data_table_style {
        slots: {
            base: "w-full",
            controls: "flex items-center justify-end space-x-2 py-4",
            sort: "[text-transform:inherit]",
        },
    }
}

use super::{
    button::{ButtonSize, ButtonVariant, button},
    input::{input, input_style},
    table::*,
};
pub struct DataTableBuilder {
    columns: Vec<String>,
    label: String,
    page_size: usize,
}
pub fn data_table(
    label: impl Into<String>,
    columns: impl IntoIterator<Item = impl Into<String>>,
) -> DataTableBuilder {
    DataTableBuilder {
        columns: columns.into_iter().map(Into::into).collect(),
        label: label.into(),
        page_size: 10,
    }
}
impl DataTableBuilder {
    pub fn page_size(mut self, n: usize) -> Self {
        self.page_size = n.max(1);
        self
    }
    pub fn rows(
        self,
        rows: impl IntoIterator<Item = impl IntoIterator<Item = impl Into<String>>>,
    ) -> impl IntoView {
        let data = StoredValue::new(
            rows.into_iter()
                .map(|r| r.into_iter().map(Into::into).collect::<Vec<String>>())
                .collect::<Vec<_>>(),
        );
        let query = RwSignal::new(String::new());
        let sort = RwSignal::new(None::<(usize, bool)>);
        let page = RwSignal::new(0usize);
        let size = self.page_size;
        let filtered = Memo::new(move |_| {
            let q = query.get().to_lowercase();
            data.with_value(|rows| {
                let mut result = (0..rows.len())
                    .filter(|&i| rows[i].iter().any(|s| s.to_lowercase().contains(&q)))
                    .collect::<Vec<_>>();
                if let Some((column, asc)) = sort.get() {
                    result.sort_by(|&a, &b| {
                        let cmp = rows[a].get(column).cmp(&rows[b].get(column));
                        if asc { cmp } else { cmp.reverse() }
                    });
                }
                result
            })
        });
        let cols = self.columns.len();
        let headers = self
            .columns
            .into_iter()
            .enumerate()
            .map(|(i, title)| {
                table_head()
                    .attr("scope", "col")
                    .attr("aria-sort", move || {
                        sort.get().and_then(|(j, asc)| {
                            (i == j).then_some(if asc { "ascending" } else { "descending" })
                        })
                    })
                    .child(
                        html::button()
                            .attr("type", "button")
                            .class(data_table_style().sort().classes())
                            .on(leptos::ev::click, move |_| {
                                sort.update(|v| {
                                    let ascending = *v != Some((i, true));
                                    *v = Some((i, ascending));
                                });
                                page.set(0);
                            })
                            .child(title),
                    )
            })
            .collect_view();
        let body = table_body()
            .attr("data-empty", move || {
                filtered.with(|r| r.is_empty().then_some("true"))
            })
            .child(move || {
                filtered.with(|all| {
                    data.with_value(|rows| {
                        if all.is_empty() {
                            return vec![
                                html::tr()
                                    .child(
                                        html::td()
                                            .attr("colspan", cols.max(1).to_string())
                                            .child("No results."),
                                    )
                                    .into_any(),
                            ];
                        }
                        all.iter()
                            .skip(page.get().saturating_mul(size))
                            .take(size)
                            .map(|&i| {
                                table_row()
                                    .child(
                                        (0..cols)
                                            .map(|col| {
                                                table_cell().child(
                                                    rows[i].get(col).cloned().unwrap_or_default(),
                                                )
                                            })
                                            .collect_view(),
                                    )
                                    .into_any()
                            })
                            .collect::<Vec<_>>()
                    })
                })
            });
        let pages = move || filtered.with(|r| r.len().div_ceil(size).max(1));
        let nav = html::div()
            .class(data_table_style().controls().classes())
            .child((
                html::span()
                    .attr("role", "status")
                    .class("flex-1 text-sm text-muted-foreground")
                    .child(move || format!("Page {} of {}", page.get() + 1, pages())),
                html::div().class("space-x-2").child((
                    button()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .disabled(Signal::derive(move || page.get() == 0))
                        .on_press(move |_| page.update(|n| *n = n.saturating_sub(1)))
                        .child("Previous"),
                    button()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .disabled(Signal::derive(move || page.get() + 1 >= pages()))
                        .on_press(move |_| page.update(|n| *n += 1))
                        .child("Next"),
                )),
            ));
        html::div()
            .attr("data-slot", "data-table")
            .class(data_table_style().base().classes())
            .child((
                html::div().class("flex items-center py-4").child(
                    input()
                        .class(input_style().base().class("max-w-sm").classes())
                        .attr("type", "search")
                        .attr("aria-label", format!("Filter {}", self.label))
                        .on(leptos::ev::input, move |e| {
                            query.set(event_target_value(&e));
                            page.set(0);
                        }),
                ),
                html::div()
                    .class("overflow-hidden rounded-md border")
                    .child(
                        table_container().child(
                            table()
                                .attr("aria-label", self.label)
                                .child((table_header().child(html::tr().child(headers)), body)),
                        ),
                    ),
                nav,
            ))
    }
}
