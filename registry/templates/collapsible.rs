use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub collapsible_style {
        slots: {
            base: "{{collapsible.Collapsible.CollapsiblePrimitive1}}",
            trigger: "{{collapsible.CollapsibleTrigger.CollapsibleTriggerPrimitive1}}",
            content: "{{collapsible.CollapsibleContent.CollapsibleContentPrimitive1}}",
        },
    }
}

pub fn collapsible(label: impl Into<String>, content: impl IntoView + 'static) -> impl IntoView {
    use super::accordion::*;
    let label = label.into();
    accordion()
        .class(collapsible_style().base().classes())
        .child(
            accordion_item("disclosure").child((
                accordion_trigger()
                    .class(collapsible_style().trigger().classes())
                    .child(label),
                accordion_content()
                    .class(collapsible_style().content().classes())
                    .child(content),
            )),
        )
}
