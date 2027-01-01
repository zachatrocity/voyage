use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdArrowLeft, LdPlane, LdShare2};
use dioxus_free_icons::Icon;

use crate::components::trip_art::TripHeroBackground;
use crate::notification::{notify_error, notify_success};
use crate::types::Trip;
use crate::utils::share_or_copy;
use crate::Route;

#[component]
pub fn HeroHeader(trip: Trip) -> Element {
    let navigator = use_navigator();
    let trip_for_share = trip.clone();
    let email_word = if trip.email_count == 1 {
        "email"
    } else {
        "emails"
    };

    let on_share = move |_| {
        let t = trip_for_share.clone();
        spawn(async move {
            let mut origin_eval =
                document::eval("dioxus.send(window.location.origin || '');");
            let origin = origin_eval.recv::<String>().await.unwrap_or_default();
            let deep_link = if origin.is_empty() {
                None
            } else {
                Some(format!(
                    "{}/itinerary?trip_id={}",
                    origin.trim_end_matches('/'),
                    t.id
                ))
            };
            let summary = format!("{} ({})", t.name, t.date_range);
            match share_or_copy(&t.name, &summary, deep_link.as_deref())
                .await
                .as_str()
            {
                "shared" | "cancelled" => {}
                "copied" => notify_success("Trip link copied to clipboard"),
                _ => notify_error("Unable to share trip on this device"),
            }
        });
    };

    rsx! {
        header { class: "relative overflow-hidden text-white pt-safe",
            TripHeroBackground { trip_name: trip.name.clone() }

            div { class: "relative max-w-lg mx-auto px-4 pt-3 pb-6",
                // Back + Share row (44x44 accessible tap targets)
                div { class: "flex items-center justify-between mb-4 -mx-2",
                    button {
                        r#type: "button",
                        class: "w-11 h-11 rounded-full flex items-center justify-center text-white/90 hover:bg-white/15 transition-colors active:scale-[0.95]",
                        aria_label: "Go back",
                        onclick: move |_| {
                            if navigator.can_go_back() {
                                navigator.go_back();
                            } else {
                                navigator.push(Route::Trips {});
                            }
                        },
                        Icon { icon: LdArrowLeft, width: 22, height: 22 }
                    }

                    button {
                        r#type: "button",
                        class: "w-11 h-11 rounded-full flex items-center justify-center text-white/90 hover:bg-white/15 transition-colors active:scale-[0.95]",
                        aria_label: "Share trip",
                        onclick: on_share,
                        Icon { icon: LdShare2, width: 20, height: 20 }
                    }
                }

                // Trip title
                h1 { class: "text-[26px] font-bold tracking-[-0.02em] leading-tight text-white mb-1.5 drop-shadow-xs",
                    "{trip.name}"
                }

                // Date range row with crisp vector plane
                div { class: "flex items-center gap-1.5 text-sm text-white/90 font-medium mb-4 tabular-nums",
                    Icon { icon: LdPlane, width: 15, height: 15, class: "shrink-0 text-white/85" }
                    span {
                        if trip.date_range.trim().is_empty() {
                            "Dates TBD"
                        } else {
                            "{trip.date_range}"
                        }
                    }
                }

                // Crisp high-contrast white stat pills (matches original comps in both themes!)
                div { class: "flex flex-wrap items-center gap-2",
                    span { class: "inline-flex items-center bg-white text-[#114A50] text-xs font-semibold rounded-full px-3.5 py-1 shadow-xs tabular-nums",
                        "{trip.email_count} {email_word} tagged"
                    }
                    span { class: "inline-flex items-center bg-white text-[#114A50] text-xs font-semibold rounded-full px-3.5 py-1 shadow-xs tabular-nums",
                        "{trip.confirmed_count} confirmed"
                    }
                }
            }
        }
    }
}
