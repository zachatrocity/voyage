use dioxus::prelude::*;

use crate::components::brand::CategoryCircle;
use crate::types::Email;
use crate::utils::format_short_date;

#[component]
pub fn SuggestedEmailCard(
    email: Email,
    on_open: EventHandler<String>,
    on_tag: EventHandler<String>,
) -> Element {
    let id_for_open = email.id.clone();
    let id_for_tag = email.id.clone();
    let short_date = format_short_date(&email.date);

    rsx! {
        div { class: "voyage-card rounded-2xl p-3.5 mb-2.5 flex items-center gap-3 transition-colors hover:border-primary/35",
            button {
                r#type: "button",
                class: "flex items-center gap-3 flex-1 min-w-0 text-left active:opacity-80",
                onclick: move |_| on_open.call(id_for_open.clone()),

                CategoryCircle { category: email.category.clone(), size_px: 42, icon_size: 19 }

                div { class: "flex flex-col flex-1 min-w-0",
                    span { class: "text-sm font-semibold text-foreground leading-snug line-clamp-2",
                        "{email.subject}"
                    }
                    span { class: "text-xs text-muted mt-1 truncate tabular-nums",
                        if short_date.is_empty() {
                            "{email.sender}"
                        } else {
                            "{email.sender} · {short_date}"
                        }
                    }
                }
            }

            button {
                r#type: "button",
                class: "min-h-10 px-4 py-2 rounded-full bg-cta hover:bg-cta-hover text-cta-foreground text-xs font-semibold shrink-0 shadow-xs transition-all active:scale-[0.97]",
                aria_label: "Tag email {email.subject} to a trip",
                onclick: move |_| on_tag.call(id_for_tag.clone()),
                "Tag it"
            }
        }
    }
}
