use dioxus::prelude::*;

use crate::components::brand::{CategoryCircle, ConfirmationChip};
use crate::components::status_badge::StatusBadge;
use crate::types::ItineraryItem;

#[component]
pub fn TimelineItem(
    item: ItineraryItem,
    show_date: bool,
    #[props(default = false)] is_last: bool,
    on_click: EventHandler<String>,
) -> Element {
    let email_id = item.email_id.clone();

    rsx! {
        div { class: "relative flex items-stretch gap-3",
            // Left: continuous vertical teal spine + solid category medallion + horizontal tick
            div { class: "relative w-11 flex flex-col items-center shrink-0",
                // Upper spine connector
                div { class: "w-0.5 bg-primary/35 h-6 shrink-0" }

                // Category icon node + subtle horizontal tick to card
                div { class: "relative flex items-center justify-center z-10",
                    CategoryCircle { category: item.category.clone(), size_px: 40, icon_size: 18 }
                    div { class: "absolute left-full w-3 h-0.5 bg-primary/35" }
                }

                // Lower spine connector
                if !is_last {
                    div { class: "w-0.5 bg-primary/35 flex-1 min-h-6" }
                }
            }

            // Right: compact date label above card + clickable itinerary card
            div { class: "flex-1 min-w-0 pb-4",
                if show_date {
                    p { class: "text-xs font-semibold text-muted tracking-[0.01em] mb-1.5 pl-0.5 tabular-nums",
                        "{item.date}"
                    }
                } else {
                    div { class: "h-2" }
                }

                button {
                    r#type: "button",
                    class: "w-full text-left voyage-card rounded-2xl px-4 py-3.5 transition-all hover:border-primary/40 active:scale-[0.985] cursor-pointer",
                    onclick: move |_| on_click.call(email_id.clone()),

                    div { class: "flex items-start justify-between gap-2.5",
                        div { class: "flex-1 min-w-0",
                            p { class: "text-[15px] font-semibold text-foreground leading-snug line-clamp-2",
                                "{item.title}"
                            }
                            p { class: "text-xs text-muted mt-1 truncate",
                                "{item.detail}"
                            }
                            if let Some(ref sub) = item.sub_detail {
                                p { class: "text-xs text-muted/85 mt-0.5 truncate",
                                    "{sub}"
                                }
                            }
                        }

                        StatusBadge { status: item.status.clone(), compact: true }
                    }

                    if let Some(ref code) = item.confirmation_code {
                        div { class: "mt-2.5",
                            ConfirmationChip { code: code.clone(), compact: true }
                        }
                    }
                }
            }
        }
    }
}
