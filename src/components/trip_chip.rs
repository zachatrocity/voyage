use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::LdCheck;
use dioxus_free_icons::Icon;

use crate::types::Trip;

#[component]
pub fn TripChip(trip: Trip, selected: bool, on_click: EventHandler<String>) -> Element {
    let trip_id = trip.id.clone();

    if selected {
        rsx! {
            button {
                r#type: "button",
                class: "inline-flex items-center gap-1.5 min-h-10 bg-primary-surface text-primary-surface-foreground rounded-full px-3.5 py-2 text-sm font-semibold shadow-xs transition-all active:scale-[0.97]",
                aria_pressed: "true",
                onclick: move |_| on_click.call(trip_id.clone()),
                Icon { icon: LdCheck, width: 14, height: 14 }
                "{trip.name}"
            }
        }
    } else {
        rsx! {
            button {
                r#type: "button",
                class: "inline-flex items-center min-h-10 border border-border-strong text-foreground hover:border-primary rounded-full px-3.5 py-2 text-sm font-medium bg-card transition-all active:scale-[0.97]",
                aria_pressed: "false",
                onclick: move |_| on_click.call(trip_id.clone()),
                "{trip.name}"
            }
        }
    }
}
