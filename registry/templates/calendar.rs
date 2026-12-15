use super::icons::CALENDAR_NEXT;
use super::icons::CALENDAR_PREVIOUS;
use super::icons::icon;
use super::select::{SelectOption, select as styled_select, select_style};
use leptos::{html, prelude::*};
pub use leptos_aria_date::DateValue;
use leptos_aria_list_box::{ListBoxOption, ListBoxOptionProps};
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
            day: "{{calendar.cellVariants.base}}",
            content: "{{button.base}} {{button.variant.ghost}} {{button.size.icon}} {{calendar.CalendarInner.div4}}",
            caption_select: "relative [&_[data-slot=select-content]]:min-w-0 [&_[data-slot=select-content]]:max-h-none",
            caption_group: "{{select.SelectGroup.ListBoxSectionPrimitive1}}",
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
// Custom list children retain Select's selection, typeahead and focus context.
// The month picker groups its items; the year picker shows a moving 20-year window.
fn caption_option(
    value: String,
    label: String,
    selected: Signal<Option<String>>,
    open: RwSignal<bool>,
) -> impl IntoView {
    let styles = select_style();
    let key = value.clone();
    let hovered = value.clone();
    let accessible_label = label.clone();
    let focused = expect_context::<leptos_aria_list_box::ListBoxContext>().focused_key;
    ListBoxOption(
        ListBoxOptionProps::builder()
            .value(value)
            .class(styles.item().classes())
            .children(Children::to_children(move || {
                (
                    html::span().class(styles.text().classes()).child(label),
                    html::span()
                        .class(styles.indicator().classes())
                        .hidden(move || selected.get().as_ref() != Some(&key))
                        .child(icon(
                            super::icons::SELECT_ITEM_CHECK,
                            styles.check().classes(),
                        )),
                )
            }))
            .build(),
    )
    .add_any_attr(leptos::attr::custom::custom_attribute(
        "data-slot",
        "select-item",
    ))
    .add_any_attr(leptos::attr::aria_label(accessible_label))
    .add_any_attr(leptos::attr::tabindex("-1"))
    .add_any_attr(leptos::tachys::html::event::on(
        leptos::ev::pointermove,
        move |_| {
            if focused.with_untracked(|key| key.as_ref() != Some(&hovered)) {
                focused.set(Some(hovered.clone()));
            }
        },
    ))
    .add_any_attr(leptos::tachys::html::event::on(
        leptos::ev::click,
        move |_| open.set(false),
    ))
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
    value: Option<Signal<Option<DateValue>>>,
    focus: Option<Signal<DateValue>>,
    on_focus: Option<Callback<DateValue>>,
    dates: Option<Signal<Vec<DateValue>>>,
    on_dates: Option<Callback<Vec<DateValue>>>,
    on_range: Option<Callback<DateRange>>,
    range_mode: bool,
    non_contiguous: bool,
    months: usize,
    dropdowns: Option<(i32, i32)>,
    pub(crate) dropdown_bounds: Option<(DateValue, DateValue)>,
    outside_days: bool,
    day_content: Option<Callback<DateValue, AnyView>>,
    show_week_number: bool,
    disabled: Signal<bool>,
    pub(crate) unavailable: Option<Callback<DateValue, bool>>,
}
pub fn calendar() -> CalendarBuilder {
    CalendarBuilder {
        initial: None,
        callback: None,
        range: None,
        value: None,
        focus: None,
        on_focus: None,
        dates: None,
        on_dates: None,
        on_range: None,
        range_mode: false,
        non_contiguous: false,
        months: 1,
        dropdowns: None,
        dropdown_bounds: None,
        outside_days: true,
        day_content: None,
        show_week_number: false,
        disabled: Signal::default(),
        unavailable: None,
    }
}
impl CalendarBuilder {
    pub fn allows_non_contiguous_ranges(mut self, allow: bool) -> Self {
        self.non_contiguous = allow;
        self
    }
    pub fn value(mut self, value: impl Into<Signal<Option<DateValue>>>) -> Self {
        self.value = Some(value.into());
        self
    }
    pub fn focused_value(mut self, value: impl Into<Signal<DateValue>>) -> Self {
        self.focus = Some(value.into());
        self
    }
    pub fn on_focus_change(mut self, f: impl Fn(DateValue) + Send + Sync + 'static) -> Self {
        self.on_focus = Some(Callback::new(f));
        self
    }
    /// Controlled disjoint selection. The parent may accept or reject proposals.
    pub fn values(mut self, value: impl Into<Signal<Vec<DateValue>>>) -> Self {
        self.dates = Some(value.into());
        self
    }
    pub fn on_values_change(mut self, f: impl Fn(Vec<DateValue>) + Send + Sync + 'static) -> Self {
        self.on_dates = Some(Callback::new(f));
        self
    }
    pub fn range_value(mut self, value: impl Into<Signal<Option<DateRange>>>) -> Self {
        self.range_mode = true;
        self.range = Some(value.into());
        self
    }
    pub fn range(mut self, enabled: bool) -> Self {
        self.range_mode = enabled;
        self
    }
    pub fn on_range_change(mut self, f: impl Fn(DateRange) + Send + Sync + 'static) -> Self {
        self.range_mode = true;
        self.on_range = Some(Callback::new(f));
        self
    }
    pub fn number_of_months(mut self, count: usize) -> Self {
        self.months = count.max(1);
        self
    }
    pub fn year_dropdown(mut self, first: i32, last: i32) -> Self {
        self.dropdowns = Some((first.min(last), first.max(last)));
        self.dropdown_bounds = Some((
            DateValue::new(first.min(last), 1, 1),
            DateValue::new(first.max(last), 12, 31),
        ));
        self
    }
    pub fn show_outside_days(mut self, show: bool) -> Self {
        self.outside_days = show;
        self
    }
    pub fn day_content<V: IntoView + 'static>(
        mut self,
        f: impl Fn(DateValue) -> V + Send + Sync + 'static,
    ) -> Self {
        self.day_content = Some(Callback::new(move |d| f(d).into_any()));
        self
    }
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
    pub fn render(mut self) -> impl IntoView {
        let now = Utc::now().date_naive();
        let today = DateValue::new(now.year(), now.month(), now.day());
        let initial = self
            .initial
            .or_else(|| self.value.and_then(|v| v.get_untracked()))
            .or_else(|| self.range.and_then(|r| r.get_untracked()).map(|r| r.start))
            .or_else(|| self.dates.and_then(|v| v.get_untracked().first().copied()))
            .unwrap_or(today);
        let local_focus = RwSignal::new(initial);
        let focused = self.focus.unwrap_or_else(|| local_focus.into());
        let anchor = RwSignal::new(None::<DateValue>);
        let unavailable = move |day| self.unavailable.is_some_and(|test| test.run(day));
        let constrain = move |day: DateValue| {
            if self.non_contiguous {
                return day;
            }
            let Some(start) = anchor.get_untracked() else {
                return day;
            };
            let direction = if day < start { -1 } else { 1 };
            let mut current = start;
            while current != day {
                let next = current.add(DateDuration::days(direction));
                if unavailable(next) {
                    return current;
                }
                current = next;
            }
            day
        };
        let range_disabled = move |day| {
            self.range_mode
                && !self.non_contiguous
                && anchor.get().is_some()
                && constrain(day) != day
        };
        let visible = RwSignal::new(CalendarMonth::containing(focused.get_untracked()));
        Effect::new(move |_| {
            let day = focused.get();
            let first = visible.get_untracked();
            let delta = (day.year - first.year) * 12 + day.month as i32 - first.month as i32;
            if delta < 0 || delta >= self.months as i32 {
                visible.set(CalendarMonth::containing(day));
            }
        });
        let focus = move |day| {
            let day = constrain(day);
            if self.focus.is_none() {
                local_focus.set(day);
            }
            if let Some(cb) = self.on_focus {
                cb.run(day);
            }
            if focused.get_untracked() == day {
                let first = visible.get_untracked();
                let delta = (day.year - first.year) * 12 + day.month as i32 - first.month as i32;
                if delta < 0 || delta >= self.months as i32 {
                    visible.set(CalendarMonth::containing(day));
                }
            }
        };
        let local_selected = RwSignal::new(self.initial);
        let selected = self.value.unwrap_or_else(|| local_selected.into());
        let local_range = RwSignal::new(None::<DateRange>);
        let uncontrolled_range = self.range.is_none();
        if self.range_mode && self.range.is_none() {
            self.range = Some(local_range.into());
        }
        let grid_focused = RwSignal::new(false);
        let month = visible;
        static NEXT_CAPTION: std::sync::atomic::AtomicUsize =
            std::sync::atomic::AtomicUsize::new(0);
        let caption_id = NEXT_CAPTION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = NodeRef::<html::Div>::new();
        let restore_focus = move || {
            use leptos::wasm_bindgen::JsCast;
            if self.disabled.get_untracked() {
                return;
            }
            if let Some(cell) = root.get_untracked().and_then(|el| {
                el.query_selector(&format!(
                    "[data-calendar-day='{}']:not([data-outside-month]) > div",
                    iso(focused.get_untracked())
                ))
                .ok()
                .flatten()
            }) {
                if let Some(cell) = cell.dyn_ref::<leptos::web_sys::HtmlElement>() {
                    let _ = cell.focus();
                }
            }
        };
        Effect::new(move |previous: Option<DateValue>| {
            let day = focused.get();
            if previous.is_some_and(|d| d != day) && grid_focused.get_untracked() {
                queue_microtask(restore_focus);
            }
            day
        });
        let select = move |day| {
            if self.disabled.get_untracked() || unavailable(day) || range_disabled(day) {
                return;
            }
            let day = constrain(day);
            focus(day);
            if self.value.is_none() {
                local_selected.set(Some(day));
            }
            if let Some(dates) = self.dates {
                let mut next = dates.get_untracked();
                if next.contains(&day) {
                    next.retain(|d| *d != day);
                } else {
                    next.push(day);
                }
                if let Some(cb) = self.on_dates {
                    cb.run(next);
                }
            }
            if self.range_mode {
                let start = anchor.get_untracked().unwrap_or(day);
                let chosen = DateRange {
                    start: start.min(day),
                    end: start.max(day),
                };
                if uncontrolled_range {
                    local_range.set(Some(chosen));
                }
                if anchor.get_untracked().is_some() {
                    anchor.set(None);
                    if let Some(cb) = self.on_range {
                        cb.run(chosen);
                    }
                } else {
                    anchor.set(Some(day));
                }
            }
            if let Some(cb) = self.callback {
                cb.run(day);
            }
        };
        let nav = move |back: bool| {
            html::button()
                .disabled(move || {
                    self.disabled.get()
                        || range_disabled(focused.get().add(DateDuration::months(if back {
                            -1
                        } else {
                            1
                        })))
                })
                .attr("type", "button")
                .attr(
                    "aria-label",
                    if back { "Previous month" } else { "Next month" },
                )
                .class(calendar_style().nav().classes())
                .on(leptos::ev::click, move |_| {
                    let before = visible.get_untracked();
                    let target = focused.get_untracked().add(DateDuration::months(if back {
                        -1
                    } else {
                        1
                    }));
                    focus(target);
                    if focused.get_untracked() == target {
                        visible.set(CalendarMonth::containing(
                            DateValue::new(before.year, before.month, 1)
                                .add(DateDuration::months(if back { -1 } else { 1 })),
                        ));
                    }
                })
                .child(icon(
                    if back {
                        CALENDAR_PREVIOUS
                    } else {
                        CALENDAR_NEXT
                    },
                    calendar_style().icon().classes(),
                ))
                .into_any()
        };
        let month_view = move |offset: usize| {
            let visible_month = move || {
                let m = month.get();
                CalendarMonth::containing(
                    DateValue::new(m.year, m.month, 1).add(DateDuration::months(offset as i32)),
                )
            };
            let month_name = move || {
                let m = visible_month();
                format!("{} {}", MONTHS[m.month as usize - 1], m.year)
            };
            let days = move || {
                let m = visible_month();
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
                        html::tr()
                            .child(week_number)
                            .child(
                                (0..7)
                                    .map(|offset| {
                                        let day = start
                                            .add(DateDuration::days((week * 7 + offset) as i32));
                                        let outside = day.month != m.month;
                                        let range = move || {
                                            if self.range_mode {
                                                if let Some(start) = anchor.get() {
                                                    let end = focused.get();
                                                    return Some(DateRange {
                                                        start: start.min(end),
                                                        end: start.max(end),
                                                    });
                                                }
                                            }
                                            self.range.and_then(|signal| signal.get())
                                        };
                                        let active = move || {
                                            if self.disabled.get()
                                                || unavailable(day)
                                                || outside
                                                || range_disabled(day)
                                            {
                                                return false;
                                            }
                                            if self.range.is_some() {
                                                range()
                                                    .is_some_and(|r| day >= r.start && day <= r.end)
                                            } else {
                                                self.dates.map_or_else(
                                                    || selected.get() == Some(day),
                                                    |dates| dates.get().contains(&day),
                                                )
                                            }
                                        };
                                        let from = move || range().is_some_and(|r| r.start == day);
                                        let to = move || range().is_some_and(|r| r.end == day);
                                        html::td()
                                            .style((
                                                "visibility",
                                                if outside && !self.outside_days {
                                                    "hidden"
                                                } else {
                                                    "visible"
                                                },
                                            ))
                                            .attr("role", "gridcell")
                                            .attr("aria-label", iso(day))
                                            .attr("aria-current", (day == today).then_some("date"))
                                            .attr("aria-disabled", move || {
                                                (self.disabled.get()
                                                    || unavailable(day)
                                                    || outside
                                                    || range_disabled(day))
                                                .then_some("true")
                                            })
                                            .attr(
                                                "data-outside-month",
                                                (day.month != m.month).then_some(""),
                                            )
                                            .attr("data-calendar-day", iso(day))
                                            .attr("aria-selected", move || active().to_string())
                                            .attr("data-selected", move || active().to_string())
                                            // Range presses restore focus after selection, as
                                            // usePress does, without a native pointer-focus step
                                            // clearing the keyboard-visible outline first.
                                            .on(leptos::ev::mousedown, move |e| {
                                                let keyboard_focus = leptos::web_sys::window()
                                                    .and_then(|w| w.document())
                                                    .and_then(|d| d.active_element())
                                                    .is_some_and(|el| {
                                                        el.matches(":focus-visible")
                                                            .unwrap_or(false)
                                                    });
                                                if self.range_mode || keyboard_focus {
                                                    e.prevent_default();
                                                }
                                            })
                                            .on(leptos::ev::click, move |_| {
                                                if !outside {
                                                    select(day);
                                                    queue_microtask(restore_focus);
                                                }
                                            })
                                            .on(leptos::ev::keydown, move |e| {
                                                if self.disabled.get_untracked() {
                                                    return;
                                                }
                                                let next = match e.key().as_str() {
                                                    "Enter" | " " => {
                                                        e.prevent_default();
                                                        if !outside {
                                                            select(day);
                                                        }
                                                        return;
                                                    }
                                                    "ArrowDown" => day.add(DateDuration::days(7)),
                                                    "ArrowUp" => day.add(DateDuration::days(-7)),
                                                    "ArrowLeft" => day.add(DateDuration::days(-1)),
                                                    "ArrowRight" => day.add(DateDuration::days(1)),
                                                    "Home" => day.add(DateDuration::days(
                                                        -(day.weekday() as i32),
                                                    )),
                                                    "End" => day.add(DateDuration::days(
                                                        6 - day.weekday() as i32,
                                                    )),
                                                    "PageDown" => day.add(DateDuration::months(1)),
                                                    "PageUp" => day.add(DateDuration::months(-1)),
                                                    _ => return,
                                                };
                                                e.prevent_default();
                                                focus(next);
                                                queue_microtask(restore_focus);
                                            })
                                            .child(
                                                html::div()
                                                    .attr("role", "button")
                                                    .attr("tabindex", move || {
                                                        if !self.disabled.get()
                                                            && !outside
                                                            && focused.get() == day
                                                        {
                                                            "0"
                                                        } else {
                                                            "-1"
                                                        }
                                                    })
                                                    .on(leptos::ev::focus, move |_| {
                                                        grid_focused.set(true)
                                                    })
                                                    .on(leptos::ev::blur, move |_| {
                                                        grid_focused.set(false)
                                                    })
                                                    .attr("data-selected", move || {
                                                        active().then_some("true")
                                                    })
                                                    .attr("data-focused", move || {
                                                        (grid_focused.get()
                                                            && !outside
                                                            && focused.get() == day)
                                                            .then_some("true")
                                                    })
                                                    .class(move || {
                                                        calendar_style()
                                                            .week_number(self.show_week_number)
                                                            .today(day == today)
                                                            .range_start(from())
                                                            .range_end(to())
                                                            .unavailable(unavailable(day))
                                                            .disabled(
                                                                self.disabled.get()
                                                                    || outside
                                                                    || range_disabled(day),
                                                            )
                                                            .outside_month(outside)
                                                            .day()
                                                            .classes()
                                                    })
                                                    .child(
                                                        html::div()
                                                            .attr(
                                                                "data-selected-single",
                                                                move || {
                                                                    (self.range.is_none()
                                                                        && active())
                                                                    .to_string()
                                                                },
                                                            )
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
                                                            .class(
                                                                calendar_style()
                                                                    .content()
                                                                    .classes(),
                                                            )
                                                            .child(self.day_content.map_or_else(
                                                                || day.day.to_string().into_any(),
                                                                |f| f.run(day),
                                                            ))
                                                            .into_any(),
                                                    )
                                                    .into_any(),
                                            )
                                            .into_any()
                                    })
                                    .collect_view(),
                            )
                            .into_any()
                    })
                    .collect_view()
            };
            let header = html::div()
                .class(calendar_style().header().classes())
                .child(
                    html::h2()
                        .attr("aria-live", "polite")
                        .hidden(self.dropdowns.is_some())
                        .class(calendar_style().label().classes())
                        .child(month_name),
                )
                .child(self.dropdowns.map(|(first, last)| {
                    let month_value = Signal::derive(move || Some(focused.get().month.to_string()));
                    let year_value = Signal::derive(move || Some(focused.get().year.to_string()));
                    let month_open = RwSignal::new(false);
                    let year_open = RwSignal::new(false);
                    // The pinned YearPicker carries full dates, not just years.
                    // Clamping its window to a bound can change month/day too.
                    let year_window = move || {
                        let date = focused.get();
                        let (min, max) = self
                            .dropdown_bounds
                            .unwrap_or((DateValue::new(first, 1, 1), DateValue::new(last, 12, 31)));
                        let mut low = date.add(DateDuration::new().with_years(-10));
                        let mut high = date.add(DateDuration::new().with_years(9));
                        if high > max {
                            high = max;
                            low = high.add(DateDuration::new().with_years(-19));
                        }
                        if low < min {
                            low = min;
                            high = low.add(DateDuration::new().with_years(19)).min(max);
                        }
                        (low, high)
                    };
                    (
                        styled_select(format!("calendar-{caption_id}-{offset}-month"), "Month")
                            .class(calendar_style().caption_select().classes())
                            .placement(super::select::PopupPlacement {
                                align: super::select::PopupAlign::Center,
                                ..Default::default()
                            })
                            .disabled(self.disabled)
                            .value(month_value)
                            .open(month_open)
                            .on_open_change(move |open| month_open.set(open))
                            .on_change(move |value| {
                                if let Ok(m) = value.parse::<u32>() {
                                    let d = focused.get_untracked();
                                    focus(DateValue::new(d.year, m, d.day));
                                }
                            })
                            .list_content(move || {
                                html::div()
                                    .attr("data-slot", "select-group")
                                    .class(calendar_style().caption_group().classes())
                                    .child(
                                        MONTHS
                                            .into_iter()
                                            .enumerate()
                                            .map(|(i, name)| {
                                                caption_option(
                                                    (i + 1).to_string(),
                                                    name[..3].to_string(),
                                                    month_value,
                                                    month_open,
                                                )
                                            })
                                            .collect_view(),
                                    )
                                    .into_any()
                            })
                            .options(MONTHS.into_iter().enumerate().map(|(i, name)| {
                                SelectOption::new((i + 1).to_string(), &name[..3])
                            })),
                        styled_select(format!("calendar-{caption_id}-{offset}-year"), "Year")
                            .class(calendar_style().caption_select().classes())
                            .placement(super::select::PopupPlacement {
                                align: super::select::PopupAlign::Center,
                                ..Default::default()
                            })
                            .disabled(self.disabled)
                            .value(year_value)
                            .open(year_open)
                            .on_open_change(move |open| year_open.set(open))
                            .on_change(move |value| {
                                if let Ok(y) = value.parse::<i32>() {
                                    let start = year_window().0;
                                    focus(
                                        start.add(DateDuration::new().with_years(y - start.year)),
                                    );
                                }
                            })
                            .list_content(move || {
                                let (low, high) = year_window();
                                (low.year..=high.year)
                                    .map(|y| {
                                        caption_option(
                                            y.to_string(),
                                            y.to_string(),
                                            year_value,
                                            year_open,
                                        )
                                    })
                                    .collect_view()
                                    .into_any()
                            })
                            .options(
                                (first..=last)
                                    .map(|y| SelectOption::new(y.to_string(), y.to_string())),
                            ),
                    )
                }))
                .into_any();
            let weekdays = ["S", "M", "T", "W", "T", "F", "S"].map(|day| {
                html::th()
                    .attr("scope", "col")
                    .class(calendar_style().weekday().classes())
                    .child(day)
            });
            html::div()
                .class(calendar_style().month().classes())
                .child((
                    header,
                    html::table()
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
                        ))
                        .into_any(),
                ))
                .into_any()
        };
        html::div()
            .node_ref(root)
            .attr("data-slot", "calendar")
            .class(calendar_style().base().classes())
            .child(
                html::div()
                    .class(calendar_style().inner().classes())
                    .child(
                        html::header()
                            .class(calendar_style().navigation().classes())
                            .child((nav(true), nav(false))),
                    )
                    .child((0..self.months).map(month_view).collect_view()),
            )
            .into_any()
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

#[leptos::component]
pub fn Calendar(
    #[prop(optional)] allows_non_contiguous_ranges: Option<bool>,
    #[prop(optional, into)] value: Option<Signal<Option<DateValue>>>,
    #[prop(optional, into)] focused_value: Option<Signal<DateValue>>,
    #[prop(optional)] on_focus_change: Option<Callback<DateValue>>,
    #[prop(optional, into)] values: Option<Signal<Vec<DateValue>>>,
    #[prop(optional)] on_values_change: Option<Callback<Vec<DateValue>>>,
    #[prop(optional)] range: Option<bool>,
    #[prop(optional)] on_range_change: Option<Callback<DateRange>>,
    #[prop(optional)] number_of_months: Option<usize>,
    #[prop(optional)] year_dropdown: Option<(i32, i32)>,
    #[prop(optional)] show_outside_days: Option<bool>,
    #[prop(optional)] day_content: Option<Callback<DateValue, AnyView>>,
    #[prop(optional)] show_week_number: Option<bool>,
    #[prop(optional, into)] disabled: Option<Signal<bool>>,
    #[prop(optional)] is_date_unavailable: Option<Callback<DateValue, bool>>,
    #[prop(optional)] default_value: Option<DateValue>,
    #[prop(optional)] on_select: Option<Callback<DateValue>>,
) -> impl IntoView {
    let mut builder = calendar();
    if let Some(allows_non_contiguous_ranges) = allows_non_contiguous_ranges {
        builder = builder.allows_non_contiguous_ranges(allows_non_contiguous_ranges);
    }
    if let Some(value) = value {
        builder = builder.value(value);
    }
    if let Some(focused_value) = focused_value {
        builder = builder.focused_value(focused_value);
    }
    if let Some(on_focus_change) = on_focus_change {
        builder = builder.on_focus_change(move |a| on_focus_change.run(a));
    }
    if let Some(values) = values {
        builder = builder.values(values);
    }
    if let Some(on_values_change) = on_values_change {
        builder = builder.on_values_change(move |a| on_values_change.run(a));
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
    if let Some(year_dropdown) = year_dropdown {
        builder = builder.year_dropdown(year_dropdown.0, year_dropdown.1);
    }
    if let Some(show_outside_days) = show_outside_days {
        builder = builder.show_outside_days(show_outside_days);
    }
    if let Some(day_content) = day_content {
        builder = builder.day_content(move |a| day_content.run(a));
    }
    if let Some(show_week_number) = show_week_number {
        builder = builder.show_week_number(show_week_number);
    }
    if let Some(disabled) = disabled {
        builder = builder.disabled(disabled);
    }
    if let Some(is_date_unavailable) = is_date_unavailable {
        builder = builder.is_date_unavailable(move |a| is_date_unavailable.run(a));
    }
    if let Some(default_value) = default_value {
        builder = builder.default_value(default_value);
    }
    if let Some(on_select) = on_select {
        builder = builder.on_select(move |a| on_select.run(a));
    }
    builder.render()
}

#[leptos::component]
pub fn RangeCalendar(initial: DateValue, on_select: Callback<DateRange>) -> impl IntoView {
    range_calendar(initial, move |a| on_select.run(a))
}
