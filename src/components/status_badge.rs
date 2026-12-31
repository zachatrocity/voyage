use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdCircleCheck, LdHourglass};
use dioxus_free_icons::Icon;

use crate::types::ItineraryStatus;

#[component]
pub fn StatusBadge(
    status: ItineraryStatus,
    #[props(default = false)] compact: bool,
) -> Element {
    match status {
        ItineraryStatus::Confirmed => {
            if compact {
                rsx! {
                    span {
                        class: "inline-flex items-center justify-center w-6 h-6 rounded-full bg-success/15 text-success shrink-0",
                        title: "Confirmed",
                        aria_label: "Confirmed",
                        Icon { icon: LdCircleCheck, width: 15, height: 15 }
                    }
                }
            } else {
                rsx! {
                    span { class: "inline-flex items-center gap-1 rounded-full bg-success/15 text-success px-2.5 py-0.5 text-xs font-medium whitespace-nowrap",
                        Icon { icon: LdCircleCheck, width: 12, height: 12 }
                        "Confirmed"
                    }
                }
            }
        }
        ItineraryStatus::Pending => {
            if compact {
                rsx! {
                    span {
                        class: "inline-flex items-center justify-center w-6 h-6 rounded-full bg-warning/15 text-warning shrink-0",
                        title: "Pending",
                        aria_label: "Pending",
                        Icon { icon: LdHourglass, width: 14, height: 14 }
                    }
                }
            } else {
                rsx! {
                    span { class: "inline-flex items-center gap-1 rounded-full bg-warning/15 text-warning px-2.5 py-0.5 text-xs font-medium whitespace-nowrap",
                        Icon { icon: LdHourglass, width: 12, height: 12 }
                        "Pending"
                    }
                }
            }
        }
    }
}
