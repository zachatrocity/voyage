use dioxus::prelude::*;

use crate::components::brand::{CategoryCircle, CategoryPill, ConfirmationChip};
use crate::types::Email;
use crate::utils::{extract_confirmation_code, format_email_date_lines, parse_sender};

#[component]
pub fn EmailDetailCard(
    email: Email,
    full_body: Option<String>,
    full_html: Option<String>,
    loading_full_body: bool,
) -> Element {
    let clean_html = full_html.filter(|h| !h.trim().is_empty());
    let body_text = full_body
        .filter(|b| !b.trim().is_empty())
        .unwrap_or_else(|| email.body_preview.clone());
    let (date_line, time_line) = format_email_date_lines(&email.date);
    let (display_sender, display_email) = parse_sender(&email.sender, &email.sender_email);

    let confirmation_code = extract_confirmation_code(&format!(
        "{}\n{}\n{}",
        email.subject, email.body_preview, body_text
    ));

    rsx! {
        article { class: "voyage-card rounded-2xl mx-4 mt-4 p-5",
            // Sender + 2-line date/time row
            div { class: "flex items-start gap-3 mb-4",
                CategoryCircle { category: email.category.clone(), size_px: 44, icon_size: 20 }

                div { class: "flex-1 min-w-0",
                    p { class: "text-sm font-bold text-foreground truncate", "{display_sender}" }
                    if let Some(addr) = display_email {
                        p { class: "text-xs text-muted truncate mt-0.5", "{addr}" }
                    }
                }

                div { class: "text-right shrink-0 tabular-nums",
                    p { class: "text-xs font-medium text-muted", "{date_line}" }
                    if let Some(time) = time_line {
                        p { class: "text-xs text-muted/85 mt-0.5", "{time}" }
                    }
                }
            }

            // Bold display subject (matches comps' prominent 22px hierarchy)
            h1 { class: "text-[22px] font-bold text-foreground leading-snug tracking-[-0.015em] mb-3",
                "{email.subject}"
            }

            // Category pill + copyable PNR confirmation code strip
            div { class: "flex flex-wrap items-center gap-2 pb-4 mb-4 border-b border-border",
                CategoryPill { category: email.category.clone() }
                if let Some(code) = confirmation_code {
                    ConfirmationChip { code }
                }
            }

            // Natural full-page body (no nested max-h scroll trap!)
            div {
                if loading_full_body {
                    div { class: "space-y-2.5 animate-pulse py-1",
                        div { class: "h-3.5 w-full rounded bg-surface-subtle" }
                        div { class: "h-3.5 w-11/12 rounded bg-surface-subtle" }
                        div { class: "h-3.5 w-4/5 rounded bg-surface-subtle" }
                    }
                }

                if let Some(html) = clean_html {
                    div {
                        class: "voyage-email-html voyage-email-html-frame",
                        dangerous_inner_html: "{html}",
                    }
                } else {
                    p { class: "text-[15px] text-foreground/90 leading-[1.65] whitespace-pre-wrap break-words",
                        "{body_text}"
                    }
                }
            }
        }
    }
}
