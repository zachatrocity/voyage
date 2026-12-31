use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::LdLuggage;
use dioxus_free_icons::Icon;

use crate::components::brand::{CategoryCircle, CategoryPill};
use crate::types::Email;
use crate::utils::format_short_date;
use crate::TRIPS;

#[component]
pub fn EmailListItem(email: Email, on_click: EventHandler<String>) -> Element {
    let id = email.id.clone();
    let short_date = format_short_date(&email.date);
    let trip_label = email.trip_id.as_ref().map(|tid| {
        TRIPS
            .read()
            .iter()
            .find(|t| &t.id == tid)
            .map(|t| t.name.clone())
            .unwrap_or_else(|| {
                tid.split(['-', '_'])
                    .filter(|w| !w.is_empty())
                    .map(|w| {
                        let mut chars = w.chars();
                        match chars.next() {
                            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                            None => String::new(),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
    });

    rsx! {
        button {
            r#type: "button",
            class: "w-[calc(100%-2rem)] mx-4 mb-2.5 voyage-card rounded-2xl px-3.5 py-3.5 flex items-start gap-3 text-left transition-all hover:border-primary/40 active:scale-[0.985] cursor-pointer",
            onclick: move |_| on_click.call(id.clone()),

            // Left: solid category medallion
            div { class: "pt-0.5",
                CategoryCircle { category: email.category.clone(), size_px: 40, icon_size: 18 }
            }

            // Middle: 2-line bold subject + clean sender/date
            div { class: "flex-1 min-w-0",
                div { class: "text-sm font-semibold text-foreground leading-snug line-clamp-2",
                    "{email.subject}"
                }
                div { class: "text-xs text-muted mt-1 truncate tabular-nums",
                    if short_date.is_empty() {
                        "{email.sender}"
                    } else {
                        "{email.sender} · {short_date}"
                    }
                }
                // Compact badges row aligned below on narrow screens or inline
                div { class: "flex flex-wrap items-center gap-1.5 mt-2",
                    CategoryPill { category: email.category.clone() }
                    if let Some(label) = &trip_label {
                        span { class: "inline-flex items-center gap-1 rounded-full bg-primary-surface text-primary-surface-foreground text-[11px] font-medium px-2.5 py-0.5 max-w-[170px] truncate",
                            Icon { icon: LdLuggage, width: 11, height: 11, class: "shrink-0" }
                            span { class: "truncate", "{label}" }
                        }
                    } else {
                        span { class: "inline-flex items-center rounded-full border border-border-strong text-muted text-[11px] font-medium px-2.5 py-0.5",
                            "Unlabeled"
                        }
                    }
                }
            }
        }
    }
}
