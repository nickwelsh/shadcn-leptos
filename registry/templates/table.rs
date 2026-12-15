use leptos::wasm_bindgen::JsCast;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub table_style {
        slots: {
            base: "{{table.Table.TablePrimitive1}}",
            header: "{{table.TableHeader.TableHeaderPrimitive1}}",
            body: "{{table.TableBody.TableBodyPrimitive1}} empty:h-24 empty:text-center",
            footer: "{{table.TableFooter.TableFooterPrimitive1}}",
            row: "{{table.TableRow.RowPrimitive1}}",
            head: "{{table.TableHead.ColumnPrimitive1}}",
            cell: "{{table.TableCell.CellPrimitive1}}",
            caption: "{{table.TableCaption.figcaption1}}",
            container: "{{table.Table.div1}}",
        },
    }
}

pub fn table() -> html::HtmlElement<html::Table, impl leptos::attr::Attribute, ()> {
    table_with_class(None)
}

fn table_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Table, impl leptos::attr::Attribute, ()> {
    let base = table_style().base().classes();
    html::table()
        .attr("data-slot", "table")
        .attr("role", "grid")
        .tabindex(0)
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
        .on(leptos::ev::focus, |e| {
            let table = event_target::<leptos::web_sys::HtmlElement>(&e);
            if let Ok(Some(row)) = table.query_selector("tbody tr") {
                focus_grid_element(&row);
            }
        })
        .on(leptos::ev::keydown, navigate_grid)
}

fn focus_grid_element(element: &leptos::web_sys::Element) {
    if let Some(table) = element.closest("table").ok().flatten() {
        table.set_attribute("tabindex", "-1").ok();
        if let Ok(nodes) = table.query_selector_all("tr, th, td") {
            for index in 0..nodes.length() {
                if let Some(node) = nodes
                    .item(index)
                    .and_then(|n| n.dyn_into::<leptos::web_sys::Element>().ok())
                {
                    node.set_attribute("tabindex", "-1").ok();
                }
            }
        }
    }
    element.set_attribute("tabindex", "0").ok();
    if let Some(element) = element.dyn_ref::<leptos::web_sys::HtmlElement>() {
        element.focus().ok();
    }
}

fn navigate_grid(e: leptos::ev::KeyboardEvent) {
    let Some(target) = e
        .target()
        .and_then(|n| n.dyn_into::<leptos::web_sys::Element>().ok())
    else {
        return;
    };
    // Do not steal editing or navigation keys from controls inside a cell.
    if !matches!(target.tag_name().as_str(), "TR" | "TD" | "TH" | "TABLE") {
        return;
    }
    let Some(table) = target.closest("table").ok().flatten() else {
        return;
    };
    let Ok(nodes) = table.query_selector_all("tr") else {
        return;
    };
    let rows: Vec<_> = (0..nodes.length())
        .filter_map(|i| nodes.item(i)?.dyn_into::<leptos::web_sys::Element>().ok())
        .collect();
    let row = target.closest("tr").ok().flatten();
    let index = row
        .as_ref()
        .and_then(|r| rows.iter().position(|n| n == r))
        .unwrap_or(0);
    let cells = row
        .as_ref()
        .and_then(|r| r.query_selector_all("th,td").ok());
    let column = cells
        .as_ref()
        .and_then(|cells| {
            (0..cells.length()).position(|i| cells.item(i).is_some_and(|n| n == *target))
        })
        .unwrap_or(0);
    let cell_mode = matches!(target.tag_name().as_str(), "TD" | "TH");
    let destination = match e.key().as_str() {
        "ArrowDown" | "ArrowUp" => {
            let next = if e.key() == "ArrowDown" {
                (index + 1).min(rows.len().saturating_sub(1))
            } else {
                index.saturating_sub(1)
            };
            rows.get(next).and_then(|r| {
                if cell_mode {
                    r.query_selector_all("th,td")
                        .ok()?
                        .item(column as u32)?
                        .dyn_into()
                        .ok()
                } else {
                    Some(r.clone())
                }
            })
        }
        "ArrowRight" | "ArrowLeft" => {
            let rtl = table
                .closest("[dir]")
                .ok()
                .flatten()
                .and_then(|n| n.get_attribute("dir"))
                .as_deref()
                == Some("rtl");
            let forward = (e.key() == "ArrowRight") != rtl;
            cells.and_then(|cells| {
                let next = if !cell_mode {
                    0
                } else if forward {
                    (column + 1).min(cells.length().saturating_sub(1) as usize)
                } else {
                    column.saturating_sub(1)
                };
                cells.item(next as u32)?.dyn_into().ok()
            })
        }
        "Home" | "End" => {
            if e.ctrl_key() || !cell_mode {
                if e.key() == "Home" {
                    rows.first().cloned()
                } else {
                    rows.last().cloned()
                }
            } else {
                cells.and_then(|cells| {
                    cells
                        .item(if e.key() == "Home" {
                            0
                        } else {
                            cells.length().saturating_sub(1)
                        })?
                        .dyn_into()
                        .ok()
                })
            }
        }
        _ => return,
    };
    if let Some(destination) = destination {
        e.prevent_default();
        focus_grid_element(&destination);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableSelectionMode {
    #[default]
    None,
    Single,
    Multiple,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSort {
    pub column: String,
    pub ascending: bool,
}

/// Import this trait to configure selection and sort requests on the native table.
pub trait TableExt {
    type Attributes: leptos::attr::Attribute;
    fn selection_mode(self, mode: TableSelectionMode) -> TableBuilder<Self::Attributes>;
}
impl<At: leptos::attr::Attribute> TableExt for html::HtmlElement<html::Table, At, ()> {
    type Attributes = At;
    fn selection_mode(self, mode: TableSelectionMode) -> TableBuilder<At> {
        TableBuilder {
            element: self,
            mode,
            keys: None,
            default_keys: Vec::new(),
            on_selection: None,
            sort: None,
            on_sort: None,
        }
    }
}
pub struct TableBuilder<At: leptos::attr::Attribute> {
    element: html::HtmlElement<html::Table, At, ()>,
    mode: TableSelectionMode,
    keys: Option<Signal<Vec<String>>>,
    default_keys: Vec<String>,
    on_selection: Option<Callback<Vec<String>>>,
    sort: Option<Signal<Option<TableSort>>>,
    on_sort: Option<Callback<TableSort>>,
}
impl<At: leptos::attr::Attribute> TableBuilder<At> {
    pub fn selected_keys(mut self, keys: impl Into<Signal<Vec<String>>>) -> Self {
        self.keys = Some(keys.into());
        self
    }
    pub fn default_selected_keys(
        mut self,
        keys: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.default_keys = keys.into_iter().map(Into::into).collect();
        self
    }
    pub fn on_selection_change(mut self, f: impl Fn(Vec<String>) + Send + Sync + 'static) -> Self {
        self.on_selection = Some(Callback::new(f));
        self
    }
    pub fn sort_descriptor(mut self, sort: impl Into<Signal<Option<TableSort>>>) -> Self {
        self.sort = Some(sort.into());
        self
    }
    pub fn on_sort_change(mut self, f: impl Fn(TableSort) + Send + Sync + 'static) -> Self {
        self.on_sort = Some(Callback::new(f));
        self
    }
    pub fn attr<K: leptos::attr::custom::CustomAttributeKey, V: leptos::attr::AttributeValue>(
        self,
        key: K,
        value: V,
    ) -> TableBuilder<impl leptos::attr::Attribute> {
        TableBuilder {
            element: self.element.attr(key, value),
            mode: self.mode,
            keys: self.keys,
            default_keys: self.default_keys,
            on_selection: self.on_selection,
            sort: self.sort,
            on_sort: self.on_sort,
        }
    }
    /// Rows use `data-row-key`; sortable headings use `data-column-key` and `data-sortable`.
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        let node = NodeRef::<html::Table>::new();
        let internal = RwSignal::new(self.default_keys);
        let keys = self.keys.unwrap_or_else(|| internal.into());
        let controlled = self.keys.is_some();
        let sort_internal = RwSignal::new(None::<TableSort>);
        let sort = self.sort.unwrap_or_else(|| sort_internal.into());
        let mode = self.mode;
        // Rows can be replaced by a reactive filter or page without changing keys.
        let rows_revision = RwSignal::new(0u64);
        Effect::new(move |_| {
            let Some(table) = node.get() else {
                return;
            };
            use leptos::wasm_bindgen::closure::Closure;
            let callback = Closure::wrap(
                Box::new(move || rows_revision.update(|r| *r += 1)) as Box<dyn FnMut()>
            );
            if let Ok(observer) =
                leptos::web_sys::MutationObserver::new(callback.as_ref().unchecked_ref())
            {
                let options = leptos::web_sys::MutationObserverInit::new();
                options.set_child_list(true);
                options.set_subtree(true);
                observer.observe_with_options(&table, &options).ok();
                let observer = StoredValue::new_local((observer, callback));
                on_cleanup(move || observer.with_value(|(observer, _)| observer.disconnect()));
            }
        });
        Effect::new(move |_| {
            rows_revision.track();
            let keys = keys.get();
            let sort = sort.get();
            let Some(table) = node.get() else {
                return;
            };
            if table
                .query_selector("[tabindex='0']")
                .ok()
                .flatten()
                .is_none()
            {
                table.set_attribute("tabindex", "0").ok();
            }
            if let Ok(rows) = table.query_selector_all("tbody tr[data-row-key]") {
                for i in 0..rows.length() {
                    if let Some(row) = rows
                        .item(i)
                        .and_then(|r| r.dyn_into::<leptos::web_sys::Element>().ok())
                    {
                        let selected = row
                            .get_attribute("data-row-key")
                            .is_some_and(|k| keys.contains(&k));
                        if mode != TableSelectionMode::None {
                            row.set_attribute(
                                "aria-selected",
                                if selected { "true" } else { "false" },
                            )
                            .ok();
                        }
                        if selected {
                            row.set_attribute("data-selected", "true").ok();
                        } else {
                            row.remove_attribute("data-selected").ok();
                        }
                    }
                }
            }
            if let Ok(headings) = table.query_selector_all("th[data-column-key]") {
                for i in 0..headings.length() {
                    if let Some(head) = headings
                        .item(i)
                        .and_then(|r| r.dyn_into::<leptos::web_sys::Element>().ok())
                    {
                        let value = sort.as_ref().filter(|s| {
                            head.get_attribute("data-column-key").as_ref() == Some(&s.column)
                        });
                        if let Some(value) = value {
                            head.set_attribute(
                                "aria-sort",
                                if value.ascending {
                                    "ascending"
                                } else {
                                    "descending"
                                },
                            )
                            .ok();
                        } else {
                            head.remove_attribute("aria-sort").ok();
                        }
                    }
                }
            }
        });
        let activate = Callback::new(move |target: leptos::web_sys::Element| {
            if target
                .closest("[aria-disabled='true']")
                .ok()
                .flatten()
                .is_some()
            {
                return;
            }
            if let Some(head) = target
                .closest("th[data-sortable][data-column-key]")
                .ok()
                .flatten()
            {
                let column = head.get_attribute("data-column-key").unwrap_or_default();
                let value = TableSort {
                    ascending: !sort
                        .get_untracked()
                        .is_some_and(|s| s.column == column && s.ascending),
                    column,
                };
                if self.sort.is_none() {
                    sort_internal.set(Some(value.clone()));
                }
                if let Some(f) = self.on_sort {
                    f.run(value);
                }
            } else if mode != TableSelectionMode::None {
                if let Some(key) = target
                    .closest("tbody tr[data-row-key]")
                    .ok()
                    .flatten()
                    .and_then(|r| r.get_attribute("data-row-key"))
                {
                    let mut next = keys.get_untracked();
                    if mode == TableSelectionMode::Single {
                        next = vec![key];
                    } else if next.contains(&key) {
                        next.retain(|k| k != &key);
                    } else {
                        next.push(key);
                    }
                    if !controlled {
                        internal.set(next.clone());
                    }
                    if let Some(f) = self.on_selection {
                        f.run(next);
                    }
                }
            }
        });
        self.element
            .node_ref(node)
            .attr(
                "aria-multiselectable",
                (mode == TableSelectionMode::Multiple).then_some("true"),
            )
            .on(leptos::ev::click, move |e| {
                if let Some(target) = e
                    .target()
                    .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
                {
                    if target
                        .closest("a,button,input,select,textarea")
                        .ok()
                        .flatten()
                        .is_none()
                    {
                        activate.run(target);
                    }
                }
            })
            .on(leptos::ev::keydown, move |e| {
                if matches!(e.key().as_str(), " " | "Enter") {
                    if let Some(target) = e
                        .target()
                        .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
                    {
                        if matches!(target.tag_name().as_str(), "TR" | "TD" | "TH") {
                            e.prevent_default();
                            activate.run(target);
                        }
                    }
                }
            })
            .child(child)
    }
}

pub fn table_header() -> html::HtmlElement<html::Thead, impl leptos::attr::Attribute, ()> {
    table_header_with_class(None)
}

fn table_header_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Thead, impl leptos::attr::Attribute, ()> {
    let base = table_style().header().classes();
    html::thead()
        .attr("data-slot", "table-header")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn table_body() -> html::HtmlElement<html::Tbody, impl leptos::attr::Attribute, ()> {
    table_body_with_class(None)
}

fn table_body_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Tbody, impl leptos::attr::Attribute, ()> {
    let base = table_style().body().classes();
    html::tbody()
        .attr("data-slot", "table-body")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn table_footer() -> html::HtmlElement<html::Tfoot, impl leptos::attr::Attribute, ()> {
    table_footer_with_class(None)
}

fn table_footer_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Tfoot, impl leptos::attr::Attribute, ()> {
    let base = table_style().footer().classes();
    html::tfoot()
        .attr("data-slot", "table-footer")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn table_row() -> html::HtmlElement<html::Tr, impl leptos::attr::Attribute, ()> {
    table_row_with_class(None)
}

fn table_row_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Tr, impl leptos::attr::Attribute, ()> {
    let base = table_style().row().classes();
    html::tr()
        .attr("data-slot", "table-row")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn table_head() -> html::HtmlElement<html::Th, impl leptos::attr::Attribute, ()> {
    table_head_with_class(None)
}

fn table_head_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Th, impl leptos::attr::Attribute, ()> {
    let base = table_style().head().classes();
    html::th()
        .attr("data-slot", "table-head")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn table_cell() -> html::HtmlElement<html::Td, impl leptos::attr::Attribute, ()> {
    table_cell_with_class(None)
}

fn table_cell_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Td, impl leptos::attr::Attribute, ()> {
    let base = table_style().cell().classes();
    html::td()
        .attr("data-slot", "table-cell")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn table_caption() -> html::HtmlElement<html::Caption, impl leptos::attr::Attribute, ()> {
    table_caption_with_class(None)
}

fn table_caption_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Caption, impl leptos::attr::Attribute, ()> {
    let base = table_style().caption().classes();
    html::caption()
        .attr("data-slot", "table-caption")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

/// Caption a figure containing the table container, instead of the native table itself.
pub fn table_figure_caption()
-> html::HtmlElement<html::Figcaption, impl leptos::attr::Attribute, ()> {
    table_figure_caption_with_class(None)
}

fn table_figure_caption_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Figcaption, impl leptos::attr::Attribute, ()> {
    let base = table_style().caption().classes();
    html::figcaption()
        .attr("data-slot", "table-caption")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

pub fn table_container() -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    table_container_with_class(None)
}

fn table_container_with_class(
    class: Option<Signal<String>>,
) -> html::HtmlElement<html::Div, impl leptos::attr::Attribute, ()> {
    let base = table_style().container().classes();
    html::div()
        .attr("data-slot", "table-container")
        .class(move || match class {
            Some(class) => tailwind_variants::cn!(&base, class.get()),
            None => base.clone(),
        })
}

#[leptos::component]
pub fn Table(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableHeader(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_header_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableBody(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_body_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableFooter(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_footer_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableRow(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_row_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableHead(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_head_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableCell(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_cell_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableCaption(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_caption_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableFigureCaption(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_figure_caption_with_class(class).child(children.map(|children| children()))
}

#[leptos::component]
pub fn TableContainer(
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: Option<Signal<String>>,
) -> impl IntoView {
    table_container_with_class(class).child(children.map(|children| children()))
}
