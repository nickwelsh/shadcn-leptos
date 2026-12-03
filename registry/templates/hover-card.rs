use leptos::prelude::*;
use tailwind_variants::tv;

tv! {
    pub hover_card_style {
        slots: {
            base: "{{hover-card.HoverCard.PopoverPrimitive1}}",
        },
    }
}

pub struct HoverCardBuilder {
    label: String,
    trigger: Children,
}
pub fn hover_card(label: impl Into<String>, trigger: impl IntoView + 'static) -> HoverCardBuilder {
    HoverCardBuilder {
        label: label.into(),
        trigger: Children::to_children(move || trigger),
    }
}
impl HoverCardBuilder {
    pub fn child(self, child: impl IntoView + 'static) -> impl IntoView {
        use leptos_aria_overlay::{HoverCard, HoverCardProps};
        HoverCard(
            HoverCardProps::builder()
                .label(self.label)
                .class(hover_card_style().base().classes())
                .children(self.trigger)
                .content(Children::to_children(move || child))
                .build(),
        )
    }
}
