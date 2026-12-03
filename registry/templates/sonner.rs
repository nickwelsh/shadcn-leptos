use tailwind_variants::tv;

tv! {
    pub sonner_style {
        slots: {
            base: "toaster group",
        },
    }
}

pub use super::toast::{Toast, ToastPoliteness, ToastQueue, use_toast_queue};
pub fn toaster() -> super::toast::ToasterBuilder {
    super::toast::toaster().class(sonner_style().base().classes())
}
