use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdCircleAlert, LdCircleCheck, LdX};
use dioxus_free_icons::Icon;

use crate::notification::{NotificationKind, NOTIFICATION};

#[component]
pub fn Toast() -> Element {
    let notification = NOTIFICATION();
    let notif_id = notification.as_ref().map(|n| n.id);

    // Dismiss only if this exact notification ID is still active (fixes timer race).
    use_effect(use_reactive!(|(notif_id,)| {
        if let Some(id) = notif_id {
            spawn(async move {
                crate::utils::sleep_ms(3_800).await;
                if NOTIFICATION.read().as_ref().map(|n| n.id) == Some(id) {
                    *NOTIFICATION.write() = None;
                }
            });
        }
    }));

    match notification {
        Some(notif) => {
            let toast_class = match notif.kind {
                NotificationKind::Error => {
                    "bg-danger text-white border border-white/15"
                }
                NotificationKind::Success => {
                    "bg-primary-surface text-primary-surface-foreground border border-white/15"
                }
                NotificationKind::Info => {
                    "bg-card text-foreground border border-border-strong"
                }
            };

            let close_btn_class = match notif.kind {
                NotificationKind::Info => "text-muted hover:text-foreground",
                _ => "text-white/85 hover:text-white",
            };

            rsx! {
                div {
                    class: "fixed bottom-20 left-4 right-4 z-[80] flex justify-center pointer-events-none",
                    role: "status",
                    aria_live: "polite",
                    div { class: "pointer-events-auto w-full max-w-md rounded-2xl voyage-elevated px-4 py-2.5 flex items-center gap-3 animate-sheet-up {toast_class}",
                        match notif.kind {
                            NotificationKind::Error => rsx! {
                                Icon { icon: LdCircleAlert, width: 18, height: 18, class: "shrink-0" }
                            },
                            NotificationKind::Success => rsx! {
                                Icon { icon: LdCircleCheck, width: 18, height: 18, class: "shrink-0" }
                            },
                            NotificationKind::Info => rsx! {},
                        }
                        span { class: "flex-1 text-sm font-medium leading-snug", "{notif.message}" }
                        button {
                            r#type: "button",
                            class: "w-9 h-9 -mr-1.5 rounded-full flex items-center justify-center transition-colors shrink-0 {close_btn_class}",
                            aria_label: "Dismiss notification",
                            onclick: move |_| {
                                *NOTIFICATION.write() = None;
                            },
                            Icon { icon: LdX, width: 16, height: 16 }
                        }
                    }
                }
            }
        }
        None => rsx! {},
    }
}
