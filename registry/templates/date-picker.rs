pub use super::calendar::DateRange;
pub use super::calendar::DateValue;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub date_picker_style {
        slots: {
            base: "inline-flex",
        },
    }
}

pub struct DatePickerBuilder {
    label: String,
    initial: Option<DateValue>,
    name: Option<String>,
    on_change: Option<Callback<DateValue>>,
    value: Option<Signal<Option<DateValue>>>,
    month: Option<Signal<DateValue>>,
    on_month: Option<Callback<DateValue>>,
    range: Option<Signal<Option<DateRange>>>,
    on_range: Option<Callback<DateRange>>,
    range_mode: bool,
    months: usize,
    editable: bool,
    locale: String,
    dob: Option<(i32, i32)>,
    disabled: Signal<bool>,
    calendar: Option<super::calendar::CalendarBuilder>,
    on_value: Option<Callback<Option<DateValue>>>,
}
pub fn date_picker(label: impl Into<String>) -> DatePickerBuilder {
    DatePickerBuilder {
        label: label.into(),
        initial: None,
        name: None,
        on_change: None,
        value: None,
        month: None,
        on_month: None,
        range: None,
        on_range: None,
        range_mode: false,
        months: 1,
        editable: false,
        locale: "iso".into(),
        dob: None,
        disabled: false.into(),
        calendar: None,
        on_value: None,
    }
}
fn iso(date: DateValue) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}
impl DatePickerBuilder {
    /// Configure shared calendar cells, unavailable dates and range policies.
    pub fn calendar(mut self, calendar: super::calendar::CalendarBuilder) -> Self {
        self.calendar = Some(calendar);
        self
    }
    pub fn on_value_change(
        mut self,
        f: impl Fn(Option<DateValue>) + Send + Sync + 'static,
    ) -> Self {
        self.on_value = Some(Callback::new(f));
        self
    }
    pub fn value(mut self, value: impl Into<Signal<Option<DateValue>>>) -> Self {
        self.value = Some(value.into());
        self
    }
    pub fn month(mut self, month: impl Into<Signal<DateValue>>) -> Self {
        self.month = Some(month.into());
        self
    }
    pub fn on_month_change(mut self, f: impl Fn(DateValue) + Send + Sync + 'static) -> Self {
        self.on_month = Some(Callback::new(f));
        self
    }
    pub fn range_value(mut self, value: impl Into<Signal<Option<DateRange>>>) -> Self {
        self.range = Some(value.into());
        self.range_mode = true;
        self
    }
    pub fn range(mut self, enabled: bool) -> Self {
        self.range_mode = enabled;
        self
    }
    pub fn on_range_change(mut self, f: impl Fn(DateRange) + Send + Sync + 'static) -> Self {
        self.on_range = Some(Callback::new(f));
        self.range_mode = true;
        self
    }
    pub fn number_of_months(mut self, count: usize) -> Self {
        self.months = count.max(1);
        self
    }
    pub fn editable(mut self, enabled: bool) -> Self {
        self.editable = enabled;
        self
    }
    /// Numeric Gregorian date entry: ISO, en-US month/day/year, or day/month/year.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = locale.into();
        self
    }
    pub fn date_of_birth(mut self, first_year: i32, last_year: i32) -> Self {
        self.dob = Some((first_year, last_year));
        self.editable = true;
        self
    }
    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }
    pub fn default_value(mut self, date: DateValue) -> Self {
        self.initial = Some(date);
        self
    }
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn on_change(mut self, callback: impl Fn(DateValue) + Send + Sync + 'static) -> Self {
        self.on_change = Some(Callback::new(callback));
        self
    }
    pub fn render(self) -> impl IntoView {
        let open = RwSignal::new(false);
        let local = RwSignal::new(self.initial);
        let value = self.value.unwrap_or_else(|| local.into());
        let local_range = RwSignal::new(None::<DateRange>);
        let range = self.range.unwrap_or_else(|| local_range.into());
        use chrono::Datelike;
        let now = chrono::Utc::now().date_naive();
        let today = DateValue::new(now.year(), now.month(), now.day());
        let default_month = self.dob.map_or(today, |(a, b)| {
            DateValue::new(today.year.clamp(a.min(b), a.max(b)), today.month, today.day)
        });
        let local_month = RwSignal::new(
            self.initial
                .or(value.get_untracked())
                .or_else(|| range.get_untracked().map(|r| r.start))
                .unwrap_or(default_month),
        );
        Effect::new(move |_| {
            let selected = if self.range_mode {
                range.get().map(|r| r.start)
            } else {
                value.get()
            };
            if self.month.is_none() {
                if let Some(date) = selected {
                    local_month.set(date);
                }
            }
        });
        let locale = StoredValue::new(self.locale);
        let format = move |date: DateValue| {
            locale.with_value(|locale| {
                if locale == "iso" {
                    iso(date)
                } else if locale == "en-US" {
                    format!("{:02}/{:02}/{:04}", date.month, date.day, date.year)
                } else {
                    format!("{:02}/{:02}/{:04}", date.day, date.month, date.year)
                }
            })
        };
        let change = move |date| {
            if self.value.is_none() {
                local.set(Some(date));
            }
            if let Some(cb) = self.on_change {
                cb.run(date);
            }
            if let Some(cb) = self.on_value {
                cb.run(Some(date));
            }
        };
        let prompt = self.label.clone();
        let mut cal = self.calendar.unwrap_or_else(super::calendar::calendar);
        if let Some(initial) = self.initial {
            cal = cal.default_value(initial);
        }
        cal = cal
            .value(value)
            .number_of_months(self.months)
            .disabled(self.disabled);
        cal = cal.focused_value(self.month.unwrap_or_else(|| local_month.into()));
        cal = cal.on_focus_change(move |date| {
            if self.month.is_none() {
                local_month.set(date);
            }
            if let Some(cb) = self.on_month {
                cb.run(date);
            }
        });
        if let Some((first, last)) = self.dob {
            let previous = cal.unavailable;
            cal = cal
                .year_dropdown(first, last)
                .is_date_unavailable(move |d| {
                    d.year < first.min(last)
                        || d.year > first.max(last)
                        || d > today
                        || previous.is_some_and(|test| test.run(d))
                });
            cal.dropdown_bounds = Some((
                DateValue::new(first.min(last), 1, 1),
                DateValue::new(first.max(last), 12, 31).min(today),
            ));
        }
        let unavailable = cal.unavailable;
        if self.range_mode {
            cal = cal.range_value(range).on_range_change(move |chosen| {
                if self.range.is_none() {
                    local_range.set(Some(chosen));
                }
                if let Some(cb) = self.on_range {
                    cb.run(chosen);
                }
                open.set(false);
            });
        }
        // The upstream range recipe fits the popup to both visible months.
        // Keep the established single-month popup dimensions unchanged.
        let picker = super::popover::popover(self.label.clone())
            .content_class(if self.months > 1 { "w-auto p-0" } else { "" })
            .position(super::preview_portal::PopupPlacement {
                align: if self.months > 1 {
                    super::preview_portal::PopupAlign::Start
                } else {
                    super::preview_portal::PopupAlign::Center
                },
                ..Default::default()
            })
            .open(open)
            .trigger(move || {
                if self.range_mode {
                    range
                        .get()
                        .map(|r| format!("{} – {}", format(r.start), format(r.end)))
                        .unwrap_or_else(|| prompt.clone())
                } else {
                    value.get().map(format).unwrap_or_else(|| prompt.clone())
                }
            })
            .child(
                cal.on_select(move |date| {
                    if !self.range_mode {
                        change(date);
                        open.set(false);
                    }
                })
                .render(),
            );
        let field = self.name.map(|name| {
            if self.range_mode {
                (
                    html::input()
                        .attr("type", "hidden")
                        .name(format!("{name}.start"))
                        .attr("value", move || {
                            range.get().map(|r| iso(r.start)).unwrap_or_default()
                        }),
                    html::input()
                        .attr("type", "hidden")
                        .name(format!("{name}.end"))
                        .attr("value", move || {
                            range.get().map(|r| iso(r.end)).unwrap_or_default()
                        }),
                )
                    .into_any()
            } else {
                html::input()
                    .attr("type", "hidden")
                    .name(name)
                    .attr("value", move || value.get().map(iso).unwrap_or_default())
                    .into_any()
            }
        });
        let editor = move |end: bool| {
            let invalid = RwSignal::new(false);
            html::input()
                .attr("type", "text")
                .attr(
                    "aria-label",
                    if self.range_mode {
                        format!("{} {}", self.label, if end { "end" } else { "start" })
                    } else {
                        self.label.clone()
                    },
                )
                .attr("data-slot", "date-picker-input")
                .attr("aria-invalid", move || invalid.get().then_some("true"))
                .disabled(move || self.disabled.get())
                .prop("value", move || {
                    if self.range_mode {
                        range
                            .get()
                            .map(|r| format(if end { r.end } else { r.start }))
                            .unwrap_or_default()
                    } else {
                        value.get().map(format).unwrap_or_default()
                    }
                })
                .on(leptos::ev::change, move |e| {
                    let text = event_target_value(&e);
                    if text.trim().is_empty() && !self.range_mode {
                        if self.value.is_none() {
                            local.set(None);
                        }
                        if let Some(cb) = self.on_value {
                            cb.run(None);
                        }
                        let el = event_target::<leptos::web_sys::HtmlInputElement>(&e);
                        el.set_value(&value.get_untracked().map(format).unwrap_or_default());
                        invalid.set(false);
                        return;
                    }
                    let parsed = locale.with_value(|locale| {
                        chrono::NaiveDate::parse_from_str(
                            &text,
                            if locale == "iso" {
                                "%Y-%m-%d"
                            } else if locale == "en-US" {
                                "%m/%d/%Y"
                            } else {
                                "%d/%m/%Y"
                            },
                        )
                        .ok()
                    });
                    use chrono::Datelike;
                    let parsed = parsed
                        .map(|d| DateValue::new(d.year(), d.month(), d.day()))
                        .filter(|d| !unavailable.is_some_and(|test| test.run(*d)))
                        .filter(|d| {
                            self.dob
                                .is_none_or(|(a, b)| d.year >= a.min(b) && d.year <= a.max(b))
                        });
                    invalid.set(parsed.is_none());
                    if let Some(date) = parsed {
                        if self.range_mode {
                            let previous = range.get_untracked().unwrap_or(DateRange {
                                start: date,
                                end: date,
                            });
                            let chosen = if end {
                                DateRange {
                                    start: previous.start.min(date),
                                    end: date,
                                }
                            } else {
                                DateRange {
                                    start: date,
                                    end: previous.end.max(date),
                                }
                            };
                            if self.range.is_none() {
                                local_range.set(Some(chosen));
                            }
                            if let Some(cb) = self.on_range {
                                cb.run(chosen);
                            }
                        } else {
                            change(date);
                        }
                        let el = event_target::<leptos::web_sys::HtmlInputElement>(&e);
                        let accepted = if self.range_mode {
                            range
                                .get_untracked()
                                .map(|r| if end { r.end } else { r.start })
                        } else {
                            value.get_untracked()
                        };
                        el.set_value(&accepted.map(format).unwrap_or_default());
                    }
                })
        };
        html::div()
            .attr("data-slot", "date-picker")
            .class(date_picker_style().base().classes())
            .child(
                html::fieldset()
                    .class("contents")
                    .disabled(move || self.disabled.get())
                    .child((
                        picker,
                        field,
                        self.editable
                            .then(|| (editor(false), self.range_mode.then(|| editor(true)))),
                    )),
            )
    }
}

#[leptos::component]
pub fn DatePicker(
    #[prop(into)] label: String,
    #[prop(optional)] calendar: Option<super::calendar::CalendarBuilder>,
    #[prop(optional)] on_value_change: Option<Callback<Option<DateValue>>>,
    #[prop(optional, into)] value: Option<Signal<Option<DateValue>>>,
    #[prop(optional, into)] month: Option<Signal<DateValue>>,
    #[prop(optional)] on_month_change: Option<Callback<DateValue>>,
    #[prop(optional)] range: Option<bool>,
    #[prop(optional)] on_range_change: Option<Callback<DateRange>>,
    #[prop(optional)] number_of_months: Option<usize>,
    #[prop(optional)] editable: Option<bool>,
    #[prop(optional, into)] locale: Option<String>,
    #[prop(optional)] date_of_birth: Option<(i32, i32)>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional)] default_value: Option<DateValue>,
    #[prop(optional, into)] name: Option<String>,
    #[prop(optional)] on_change: Option<Callback<DateValue>>,
) -> impl IntoView {
    let mut builder = date_picker(label);
    if let Some(calendar) = calendar {
        builder = builder.calendar(calendar);
    }
    if let Some(on_value_change) = on_value_change {
        builder = builder.on_value_change(move |a| on_value_change.run(a));
    }
    if let Some(value) = value {
        builder = builder.value(value);
    }
    if let Some(month) = month {
        builder = builder.month(month);
    }
    if let Some(on_month_change) = on_month_change {
        builder = builder.on_month_change(move |a| on_month_change.run(a));
    }
    if let Some(range) = range {
        builder = builder.range(range);
    }
    if let Some(on_range_change) = on_range_change {
        builder = builder.on_range_change(move |a| on_range_change.run(a));
    }
    if let Some(number_of_months) = number_of_months {
        builder = builder.number_of_months(number_of_months);
    }
    if let Some(editable) = editable {
        builder = builder.editable(editable);
    }
    if let Some(locale) = locale {
        builder = builder.locale(locale);
    }
    if let Some(date_of_birth) = date_of_birth {
        builder = builder.date_of_birth(date_of_birth.0, date_of_birth.1);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(default_value) = default_value {
        builder = builder.default_value(default_value);
    }
    if let Some(name) = name {
        builder = builder.name(name);
    }
    if let Some(on_change) = on_change {
        builder = builder.on_change(move |a| on_change.run(a));
    }
    builder.render()
}
