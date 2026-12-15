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
    selection_mode: TableSelectionMode,
    selected_keys: Option<Signal<Vec<String>>>,
    on_selection_change: Option<Callback<Vec<String>>>,
    hidden_columns: Option<Signal<Vec<usize>>>,
    cell: Option<StoredValue<Box<dyn Fn(usize, usize, String) -> AnyView + Send + Sync>>>,
    actions: Option<StoredValue<Box<dyn Fn(usize, Vec<String>) -> AnyView + Send + Sync>>>,
}
pub fn data_table(
    label: impl Into<String>,
    columns: impl IntoIterator<Item = impl Into<String>>,
) -> DataTableBuilder {
    DataTableBuilder {
        columns: columns.into_iter().map(Into::into).collect(),
        label: label.into(),
        page_size: 10,
        selection_mode: TableSelectionMode::None,
        selected_keys: None,
        on_selection_change: None,
        hidden_columns: None,
        cell: None,
        actions: None,
    }
}
impl DataTableBuilder {
    /// Row keys are stable zero-based source indices, unaffected by sorting or paging.
    pub fn selection_mode(mut self, mode: TableSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }
    pub fn selected_keys(mut self, keys: impl Into<Signal<Vec<String>>>) -> Self {
        self.selected_keys = Some(keys.into());
        self
    }
    pub fn on_selection_change(mut self, f: impl Fn(Vec<String>) + Send + Sync + 'static) -> Self {
        self.on_selection_change = Some(Callback::new(f));
        self
    }
    pub fn hidden_columns(mut self, columns: impl Into<Signal<Vec<usize>>>) -> Self {
        self.hidden_columns = Some(columns.into());
        self
    }
    pub fn cell<V: IntoView + 'static>(
        mut self,
        f: impl Fn(usize, usize, String) -> V + Send + Sync + 'static,
    ) -> Self {
        self.cell = Some(StoredValue::new(Box::new(move |r, c, v| {
            f(r, c, v).into_any()
        })));
        self
    }
    pub fn actions<V: IntoView + 'static>(
        mut self,
        f: impl Fn(usize, Vec<String>) -> V + Send + Sync + 'static,
    ) -> Self {
        self.actions = Some(StoredValue::new(Box::new(move |r, v| f(r, v).into_any())));
        self
    }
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
        let hidden = self.hidden_columns;
        let cell = self.cell;
        let actions = self.actions;
        let selected = RwSignal::new(Vec::<String>::new());
        let keys = self.selected_keys.unwrap_or_else(|| selected.into());
        let on_selection_change = self.on_selection_change;
        let headers = self
            .columns
            .into_iter()
            .enumerate()
            .map(|(i, title)| {
                table_head()
                    .attr("hidden", move || {
                        hidden.is_some_and(|h| h.get().contains(&i))
                    })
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
                                            .attr("colspan", move || {
                                                let visible = (0..cols)
                                                    .filter(|i| {
                                                        !hidden.is_some_and(|h| h.get().contains(i))
                                                    })
                                                    .count();
                                                (visible + usize::from(actions.is_some()))
                                                    .max(1)
                                                    .to_string()
                                            })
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
                                    .attr("data-row-key", i.to_string())
                                    .child(
                                        (0..cols)
                                            .map(|col| {
                                                let value =
                                                    rows[i].get(col).cloned().unwrap_or_default();
                                                table_cell()
                                                    .attr("hidden", move || {
                                                        hidden
                                                            .is_some_and(|h| h.get().contains(&col))
                                                    })
                                                    .child(if let Some(cell) = cell {
                                                        cell.with_value(|f| f(i, col, value))
                                                    } else {
                                                        value.into_any()
                                                    })
                                            })
                                            .collect_view(),
                                    )
                                    .child(actions.map(|actions| {
                                        table_cell()
                                            .child(actions.with_value(|f| f(i, rows[i].clone())))
                                    }))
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
                                .selection_mode(self.selection_mode)
                                .selected_keys(keys)
                                .on_selection_change(move |keys| {
                                    selected.set(keys.clone());
                                    if let Some(f) = on_selection_change {
                                        f.run(keys);
                                    }
                                })
                                .attr("aria-label", self.label)
                                .child((
                                    table_header().child(html::tr().child((
                                        headers,
                                        actions.map(|_| table_head().child("Actions")),
                                    ))),
                                    body,
                                )),
                        ),
                    ),
                nav,
            ))
    }
}

#[leptos::component]
pub fn DataTable(
    #[prop(into)] label: String,
    columns: Vec<String>,
    #[prop(optional)] selection_mode: Option<TableSelectionMode>,
    #[prop(optional, into)] selected_keys: Option<Signal<Vec<String>>>,
    #[prop(optional)] on_selection_change: Option<Callback<Vec<String>>>,
    #[prop(optional, into)] hidden_columns: Option<Signal<Vec<usize>>>,
    #[prop(optional)] cell: Option<Callback<(usize, usize, String), AnyView>>,
    #[prop(optional)] actions: Option<Callback<(usize, Vec<String>), AnyView>>,
    #[prop(optional)] page_size: Option<usize>,
    rows: Vec<Vec<String>>,
) -> impl IntoView {
    let mut builder = data_table(label, columns);
    if let Some(selection_mode) = selection_mode {
        builder = builder.selection_mode(selection_mode);
    }
    if let Some(selected_keys) = selected_keys {
        builder = builder.selected_keys(selected_keys);
    }
    if let Some(on_selection_change) = on_selection_change {
        builder = builder.on_selection_change(move |a| on_selection_change.run(a));
    }
    if let Some(hidden_columns) = hidden_columns {
        builder = builder.hidden_columns(hidden_columns);
    }
    if let Some(cell) = cell {
        builder = builder.cell(move |a, b, c| cell.run((a, b, c)));
    }
    if let Some(actions) = actions {
        builder = builder.actions(move |a, b| actions.run((a, b)));
    }
    if let Some(page_size) = page_size {
        builder = builder.page_size(page_size);
    }
    builder.rows(rows)
}
