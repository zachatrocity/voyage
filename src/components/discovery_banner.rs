use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::LdChevronRight;
use dioxus_free_icons::Icon;

#[component]
pub fn DiscoveryBanner(
    count: usize,
    reviewing: bool,
    on_toggle_review: EventHandler<()>,
) -> Element {
    if count == 0 && !reviewing {
        return rsx! {};
    }

    let email_word = if count == 1 { "email" } else { "emails" };

    rsx! {
        div { class: "mx-4 mb-3 rounded-2xl bg-primary-surface text-primary-surface-foreground border border-white/10 px-4 py-3.5 flex items-center justify-between gap-3 shadow-sm",
            div { class: "min-w-0",
                if reviewing {
                    p { class: "text-sm font-semibold leading-snug",
                        "Reviewing {count} untagged travel {email_word}"
                    }
                    p { class: "text-xs text-white/75 mt-0.5",
                        "Tap any email to assign it to a trip"
                    }
                } else {
                    p { class: "text-sm font-semibold leading-snug tabular-nums",
                        "We found {count} travel {email_word} — review?"
                    }
                }
            }

            button {
                r#type: "button",
                class: "inline-flex items-center gap-1 min-h-10 px-4 py-2 rounded-full bg-cta hover:bg-cta-hover text-cta-foreground text-xs font-semibold shrink-0 transition-all active:scale-[0.97]",
                onclick: move |_| on_toggle_review.call(()),
                if reviewing {
                    "Show all"
                } else {
                    span { "Review" }
                    Icon { icon: LdChevronRight, width: 14, height: 14 }
                }
            }
        }
    }
}
