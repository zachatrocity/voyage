use dioxus::prelude::*;

use crate::components::trip_art::TripThumbnailArt;
use crate::types::Trip;
use crate::utils::format_summary_date_range;

#[component]
pub fn TripCard(
    trip: Trip,
    #[props(default = false)] carousel: bool,
    on_click: EventHandler<String>,
) -> Element {
    let pct = if trip.email_count > 0 {
        ((trip.confirmed_count as f64 / trip.email_count as f64) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let pct_rounded = pct.round() as u32;
    let width_style = format!("width: {pct_rounded}%;");
    let trip_id = trip.id.clone();

    let email_word = if trip.email_count == 1 {
        "email"
    } else {
        "emails"
    };
    let traveler_word = if trip.traveler_count == 1 {
        "traveler"
    } else {
        "travelers"
    };

    let container_width = if carousel {
        "w-[82%] min-w-[272px] max-w-[320px] shrink-0 snap-start"
    } else {
        "w-full"
    };

    let title_clearance = if carousel { "" } else { "pr-8" };

    let display_dates = {
        let trimmed = trip.date_range.trim();
        if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("Dates TBD") {
            trimmed.to_string()
        } else {
            format_summary_date_range(trip.start_date.as_deref(), trip.end_date.as_deref())
                .unwrap_or_else(|| "Dates TBD".to_string())
        }
    };

    let route = trip
        .route
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let has_rich = route.is_some() || trip.traveler_count > 0;

    rsx! {
        button {
            r#type: "button",
            class: "voyage-card rounded-2xl p-4 text-left flex flex-col gap-3 transition-all hover:border-primary/40 active:scale-[0.985] cursor-pointer {container_width}",
            onclick: move |_| on_click.call(trip_id.clone()),

            // Top row: destination SVG artwork + title/dates
            div { class: "flex items-start gap-3.5 w-full",
                TripThumbnailArt { trip_name: trip.name.clone() }
                div { class: "flex-1 min-w-0 pt-0.5 {title_clearance}",
                    h3 { class: "text-[15px] font-bold text-foreground leading-snug line-clamp-2",
                        "{trip.name}"
                    }
                    p { class: "text-xs text-muted mt-1 tabular-nums truncate",
                        "{display_dates}"
                    }
                }
            }

            // Stat pills: show route + travelers + subtle confirmed count when available
            div { class: "flex flex-wrap items-center gap-2",
                if has_rich {
                    if let Some(r) = route {
                        span { class: "inline-flex items-center rounded-full bg-primary-surface text-primary-surface-foreground text-[11px] font-semibold px-2.5 py-1 tabular-nums",
                            "{r}"
                        }
                    }
                    if trip.traveler_count > 0 {
                        span { class: "inline-flex items-center rounded-full bg-primary/14 text-primary text-[11px] font-semibold px-2.5 py-1 tabular-nums",
                            "{trip.traveler_count} {traveler_word}"
                        }
                    }
                    if trip.confirmed_count > 0 || trip.email_count == 0 {
                        span { class: "inline-flex items-center rounded-full bg-surface-subtle text-muted text-[11px] font-medium px-2.5 py-1 tabular-nums",
                            "{trip.confirmed_count} confirmed"
                        }
                    } else {
                        span { class: "inline-flex items-center rounded-full bg-surface-subtle text-muted text-[11px] font-medium px-2.5 py-1 tabular-nums",
                            "{trip.email_count} {email_word}"
                        }
                    }
                } else {
                    span { class: "inline-flex items-center rounded-full bg-primary-surface text-primary-surface-foreground text-[11px] font-semibold px-2.5 py-1 tabular-nums",
                        "{trip.email_count} {email_word}"
                    }
                    span { class: "inline-flex items-center rounded-full bg-primary/14 text-primary text-[11px] font-semibold px-2.5 py-1 tabular-nums",
                        "{trip.confirmed_count} confirmed"
                    }
                }
            }

            // Progress bar with right-aligned % label (fixes invalid HTML `width` attr bug)
            div { class: "w-full",
                div { class: "flex items-center justify-end mb-1",
                    span { class: "text-[11px] font-semibold text-primary tabular-nums",
                        "{pct_rounded}%"
                    }
                }
                div { class: "w-full h-1.5 rounded-full bg-surface-subtle overflow-hidden",
                    div {
                        class: "h-full rounded-full bg-primary transition-all duration-300",
                        style: "{width_style}",
                    }
                }
            }
        }
    }
}
