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
}
pub fn date_picker(label: impl Into<String>) -> DatePickerBuilder {
    DatePickerBuilder {
        label: label.into(),
        initial: None,
        name: None,
        on_change: None,
    }
}
fn iso(date: DateValue) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}
impl DatePickerBuilder {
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
        let value = RwSignal::new(self.initial);
        let prompt = self.label.clone();
        let mut cal = super::calendar::calendar();
        if let Some(initial) = self.initial {
            cal = cal.default_value(initial);
        }
        let picker = super::popover::popover(self.label)
            .open(open)
            .trigger(move || value.get().map(iso).unwrap_or_else(|| prompt.clone()))
            .child(
                cal.on_select(move |date| {
                    value.set(Some(date));
                    open.set(false);
                    if let Some(cb) = self.on_change {
                        cb.run(date);
                    }
                })
                .render(),
            );
        let field = self.name.map(|name| {
            html::input()
                .attr("type", "hidden")
                .name(name)
                .attr("value", move || value.get().map(iso).unwrap_or_default())
        });
        html::div()
            .attr("data-slot", "date-picker")
            .class(date_picker_style().base().classes())
            .child((picker, field))
    }
}
