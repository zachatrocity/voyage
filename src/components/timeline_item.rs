use dioxus::prelude::*;

use crate::components::brand::{CategoryCircle, ConfirmationChip};
use crate::components::status_badge::StatusBadge;
use crate::types::ItineraryItem;

#[component]
pub fn TimelineItem(
    item: ItineraryItem,
    show_date: bool,
    #[props(default = false)] is_first: bool,
    #[props(default = false)] is_last: bool,
    on_click: EventHandler<String>,
) -> Element {
    let email_id = item.email_id.clone();
    let upper_spine_cls = if is_first {
        "w-0.5 bg-transparent h-6 shrink-0"
    } else {
        "w-0.5 bg-primary/35 h-6 shrink-0"
    };
    let date_label_cls = if item.is_fallback_date {
        "text-xs font-medium italic text-muted truncate"
    } else {
        "text-xs font-bold text-primary tracking-[0.01em] truncate"
    };
    let show_footer = item.confirmation_code.is_some() || item.badge_label.is_some();

    rsx! {
        div { class: "relative flex items-stretch gap-3",
            // Left: continuous vertical teal spine + solid category medallion + horizontal tick
            div { class: "relative w-11 flex flex-col items-center shrink-0",
                // Upper spine connector (transparent on first item so no stray line pokes out top)
                div { class: "{upper_spine_cls}" }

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

            // Right: extracted/fallback date header above card + clickable itinerary card
            div { class: "flex-1 min-w-0 pb-4",
                if show_date && !item.date.is_empty() {
                    div { class: "flex items-baseline justify-between gap-2 mb-1.5 pl-0.5 tabular-nums",
                        p { class: "{date_label_cls}",
                            "{item.date}"
                        }
                        if let Some(ref meta) = item.date_meta {
                            span { class: "text-[11px] font-medium text-muted shrink-0",
                                "{meta}"
                            }
                        }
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
                            if !item.detail.is_empty() {
                                p { class: "text-xs text-muted mt-1 line-clamp-2 leading-relaxed",
                                    "{item.detail}"
                                }
                            }
                            if let Some(ref sub) = item.sub_detail {
                                p { class: "text-xs text-muted/85 mt-0.5 line-clamp-1",
                                    "{sub}"
                                }
                            }
                        }

                        StatusBadge { status: item.status.clone(), compact: true }
                    }

                    if show_footer {
                        div { class: "mt-2.5 flex flex-wrap items-center gap-1.5",
                            if let Some(ref code) = item.confirmation_code {
                                ConfirmationChip { code: code.clone(), compact: true }
                            }
                            if let Some(ref badge) = item.badge_label {
                                span { class: "inline-flex items-center rounded-full px-2 py-0.5 text-[11px] font-medium {item.category.pill_class()}",
                                    "{badge}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
