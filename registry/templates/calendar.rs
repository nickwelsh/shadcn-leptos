use super::icons::CALENDAR_NEXT;
use super::icons::CALENDAR_PREVIOUS;
use super::icons::icon;
use leptos::{html, prelude::*};
pub use leptos_aria_date::DateValue;
use tailwind_variants::tv;

tv! {
    pub calendar_style {
        slots: {
            base: "{{calendar.Calendar.AriaCalendar1}}",
            inner: "relative flex flex-col gap-4 md:flex-row",
            navigation: "absolute inset-x-0 top-0 flex w-full items-center justify-between gap-1",
            month: "flex w-full flex-col gap-4",
            header: "{{calendar.CalendarInner.div3}}",
            label: "{{calendar.CalendarInner.CalendarHeading1}}",
            nav: "{{button.base}} {{button.variant.ghost}} {{button.size.default}} {{calendar.CalendarInner.Button1}}",
            icon: "{{calendar.CalendarInner.IconPlaceholder1}}",
            grid: "{{calendar.CalendarInner.CalendarGrid1}}",
            weekday: "{{calendar.CalendarInner.CalendarHeaderCell1}}",
            day: "{{calendar.cellVariants.base}} focus-visible:outline-ring focus-visible:outline-2",
            content: "{{button.base}} {{button.variant.ghost}} {{button.size.icon}} {{calendar.CalendarInner.div4}}",
        },
        variants: {
            week_number: {
                false => { day: "{{calendar.cellVariants.showWeekNumber.false}}" },
                true => { day: "{{calendar.cellVariants.showWeekNumber.true}}" },
            },
            today: { true => { day: "{{calendar.cellVariants.isToday.true}}" }, false => "" },
            range_start: { true => { day: "{{calendar.cellVariants.isSelectionStart.true}}" }, false => "" },
            range_end: { true => { day: "{{calendar.cellVariants.isSelectionEnd.true}}" }, false => "" },
            unavailable: { true => { day: "{{calendar.cellVariants.isUnavailable.true}}" }, false => "" },
            disabled: { true => { day: "{{calendar.cellVariants.isDisabled.true}}" }, false => "" },
            outside_month: { true => { day: "{{calendar.cellVariants.isOutsideMonth.true}}" }, false => "" },
        },
    }
}

use chrono::{Datelike, Utc};
use leptos_aria_calendar::CalendarMonth;
use leptos_aria_date::DateDuration;
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
fn iso(d: DateValue) -> String {
    format!("{:04}-{:02}-{:02}", d.year, d.month, d.day)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DateRange {
    pub start: DateValue,
    pub end: DateValue,
}
pub struct CalendarBuilder {
    initial: Option<DateValue>,
    callback: Option<Callback<DateValue>>,
    range: Option<Signal<Option<DateRange>>>,
    show_week_number: bool,
    disabled: Signal<bool>,
    unavailable: Option<Callback<DateValue, bool>>,
}
pub fn calendar() -> CalendarBuilder {
    CalendarBuilder {
        initial: None,
        callback: None,
        range: None,
        show_week_number: false,
        disabled: Signal::default(),
        unavailable: None,
    }
}
impl CalendarBuilder {
    pub fn show_week_number(mut self, value: bool) -> Self {
        self.show_week_number = value;
        self
    }
    pub fn disabled(mut self, value: impl Into<Signal<bool>>) -> Self {
        self.disabled = value.into();
        self
    }
    pub fn is_date_unavailable(
        mut self,
        test: impl Fn(DateValue) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.unavailable = Some(Callback::new(test));
        self
    }
    pub fn default_value(mut self, date: DateValue) -> Self {
        self.initial = Some(date);
        self
    }
    pub fn on_select(mut self, f: impl Fn(DateValue) + Send + Sync + 'static) -> Self {
        self.callback = Some(Callback::new(f));
        self
    }
    pub fn render(self) -> impl IntoView {
        let now = Utc::now().date_naive();
        let today = DateValue::new(now.year(), now.month(), now.day());
        let focused = RwSignal::new(self.initial.unwrap_or(today));
        let selected = RwSignal::new(self.initial);
        let grid_focused = RwSignal::new(false);
        let month = Memo::new(move |_| CalendarMonth::containing(focused.get()));
        let root = NodeRef::<html::Table>::new();
        let unavailable = move |day| self.unavailable.is_some_and(|test| test.run(day));
        let select = move |day| {
            if self.disabled.get_untracked()
                || unavailable(day)
                || day.month != month.get_untracked().month
            {
                return;
            }
            focused.set(day);
            selected.set(Some(day));
            if let Some(cb) = self.callback {
                cb.run(day);
            }
        };
        let nav = move |back: bool| {
            html::button()
                .disabled(move || self.disabled.get())
                .attr("type", "button")
                .attr(
                    "aria-label",
                    if back { "Previous month" } else { "Next month" },
                )
                .class(calendar_style().nav().classes())
                .on(leptos::ev::click, move |_| {
                    focused.update(|d| *d = d.add(DateDuration::months(if back { -1 } else { 1 })))
                })
                .child(icon(
                    if back {
                        CALENDAR_PREVIOUS
                    } else {
                        CALENDAR_NEXT
                    },
                    calendar_style().icon().classes(),
                ))
        };
        let month_name = move || {
            let m = month.get();
            format!("{} {}", MONTHS[m.month as usize - 1], m.year)
        };
        let days = move || {
            let m = month.get();
            let first = DateValue::new(m.year, m.month, 1);
            let start = first.add(DateDuration::days(-(first.weekday() as i32)));
            let weeks = (first.weekday() + first.month_length()).div_ceil(7);
            (0..weeks)
                .map(|week| {
                    let week_number = self.show_week_number.then(|| {
                        let thursday = start.add(DateDuration::days((week * 7 + 4) as i32));
                        let date = chrono::NaiveDate::from_ymd_opt(
                            thursday.year,
                            thursday.month,
                            thursday.day,
                        );
                        html::th()
                            .attr("scope", "row")
                            .class(calendar_style().weekday().classes())
                            .child(date.map(|day| day.iso_week().week().to_string()))
                    });
                    html::tr().child(week_number).child(
                        (0..7)
                            .map(|offset| {
                                let day = start.add(DateDuration::days((week * 7 + offset) as i32));
                                let outside = day.month != m.month;
                                let active = move || {
                                    if self.disabled.get() || unavailable(day) || outside {
                                        return false;
                                    }
                                    self.range.map_or_else(
                                        || selected.get() == Some(day),
                                        |range| {
                                            range
                                                .get()
                                                .is_some_and(|r| day >= r.start && day <= r.end)
                                        },
                                    )
                                };
                                let range = move || self.range.and_then(|signal| signal.get());
                                let from = move || range().is_some_and(|r| r.start == day);
                                let to = move || range().is_some_and(|r| r.end == day);
                                html::td()
                                    .attr("role", "gridcell")
                                    .attr("aria-label", iso(day))
                                    .attr("aria-current", (day == today).then_some("date"))
                                    .attr("aria-disabled", move || {
                                        (self.disabled.get() || unavailable(day) || outside)
                                            .then_some("true")
                                    })
                                    .attr(
                                        "data-outside-month",
                                        (day.month != m.month).then_some(""),
                                    )
                                    .attr("data-calendar-day", iso(day))
                                    .attr("aria-selected", move || active().to_string())
                                    .attr("data-selected", move || active().to_string())
                                    .attr("tabindex", move || {
                                        if !self.disabled.get() && focused.get() == day {
                                            "0"
                                        } else {
                                            "-1"
                                        }
                                    })
                                    .on(leptos::ev::focus, move |_| grid_focused.set(true))
                                    .on(leptos::ev::blur, move |_| grid_focused.set(false))
                                    .on(leptos::ev::click, move |_| select(day))
                                    .on(leptos::ev::keydown, move |e| {
                                        if self.disabled.get_untracked() {
                                            return;
                                        }
                                        let next = match e.key().as_str() {
                                            "Enter" | " " => {
                                                e.prevent_default();
                                                select(day);
                                                return;
                                            }
                                            "ArrowDown" => day.add(DateDuration::days(7)),
                                            "ArrowUp" => day.add(DateDuration::days(-7)),
                                            "ArrowLeft" => day.add(DateDuration::days(-1)),
                                            "ArrowRight" => day.add(DateDuration::days(1)),
                                            "Home" => {
                                                day.add(DateDuration::days(-(day.weekday() as i32)))
                                            }
                                            "End" => day
                                                .add(DateDuration::days(6 - day.weekday() as i32)),
                                            "PageDown" => day.add(DateDuration::months(1)),
                                            "PageUp" => day.add(DateDuration::months(-1)),
                                            _ => return,
                                        };
                                        e.prevent_default();
                                        focused.set(next);
                                        queue_microtask(move || {
                                            use leptos::wasm_bindgen::JsCast;
                                            if let Some(cell) =
                                                root.get_untracked().and_then(|el| {
                                                    el.query_selector(&format!(
                                                        "[data-calendar-day='{}']",
                                                        iso(next)
                                                    ))
                                                    .ok()
                                                    .flatten()
                                                })
                                            {
                                                if let Some(cell) =
                                                    cell.dyn_ref::<leptos::web_sys::HtmlElement>()
                                                {
                                                    let _ = cell.focus();
                                                }
                                            }
                                        });
                                    })
                                    .child(
                                        html::div()
                                            .attr("data-selected", move || {
                                                active().then_some("true")
                                            })
                                            .attr("data-focused", move || {
                                                (grid_focused.get() && focused.get() == day)
                                                    .then_some("true")
                                            })
                                            .class(move || {
                                                calendar_style()
                                                    .week_number(self.show_week_number)
                                                    .today(day == today)
                                                    .range_start(from())
                                                    .range_end(to())
                                                    .unavailable(unavailable(day))
                                                    .disabled(self.disabled.get() || outside)
                                                    .outside_month(outside)
                                                    .day()
                                                    .classes()
                                            })
                                            .child(
                                                html::div()
                                                    .attr("data-selected-single", move || {
                                                        (self.range.is_none() && active())
                                                            .to_string()
                                                    })
                                                    .attr("data-range-start", move || {
                                                        from().to_string()
                                                    })
                                                    .attr("data-range-end", move || {
                                                        to().to_string()
                                                    })
                                                    .attr("data-range-middle", move || {
                                                        (self.range.is_some()
                                                            && active()
                                                            && !from()
                                                            && !to())
                                                        .to_string()
                                                    })
                                                    .class(calendar_style().content().classes())
                                                    .child(day.day.to_string()),
                                            ),
                                    )
                            })
                            .collect_view(),
                    )
                })
                .collect_view()
        };
        let header = html::div()
            .class(calendar_style().header().classes())
            .child(
                html::h2()
                    .attr("aria-live", "polite")
                    .class(calendar_style().label().classes())
                    .child(month_name),
            );
        let weekdays = ["S", "M", "T", "W", "T", "F", "S"].map(|day| {
            html::th()
                .attr("scope", "col")
                .class(calendar_style().weekday().classes())
                .child(day)
        });
        html::div()
            .attr("data-slot", "calendar")
            .class(calendar_style().base().classes())
            .child(
                html::div()
                    .class(calendar_style().inner().classes())
                    .child((
                        html::header()
                            .class(calendar_style().navigation().classes())
                            .child((nav(true), nav(false))),
                        html::div()
                            .class(calendar_style().month().classes())
                            .child((
                                header,
                                html::table()
                                    .node_ref(root)
                                    .attr("role", "grid")
                                    .attr("cellpadding", "0")
                                    .attr("aria-label", month_name)
                                    .class(calendar_style().grid().classes())
                                    .child((
                                        html::thead().child(
                                            html::tr()
                                                .child(self.show_week_number.then(|| {
                                                    html::th()
                                                        .attr("scope", "col")
                                                        .attr("aria-label", "Week number")
                                                        .class(calendar_style().weekday().classes())
                                                        .child("#")
                                                }))
                                                .child(weekdays),
                                        ),
                                        html::tbody().child(days),
                                    )),
                            )),
                    )),
            )
    }
}
pub fn range_calendar(
    initial: DateValue,
    on_select: impl Fn(DateRange) + Send + Sync + 'static,
) -> impl IntoView {
    let first = RwSignal::new(None::<DateValue>);
    let range = RwSignal::new(None::<DateRange>);
    let mut cal = calendar().default_value(initial).on_select(move |day| {
        if let Some(start) = first.get_untracked() {
            let chosen = DateRange {
                start: start.min(day),
                end: start.max(day),
            };
            range.set(Some(chosen));
            first.set(None);
            on_select(chosen);
        } else {
            first.set(Some(day));
            range.set(Some(DateRange {
                start: day,
                end: day,
            }));
        }
    });
    cal.range = Some(range.into());
    cal.render()
}
