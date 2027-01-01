use dioxus::prelude::*;

#[component]
pub fn BottomSheet(children: Element) -> Element {
    rsx! {
        div { class: "fixed inset-x-0 bottom-0 z-40 flex justify-center pointer-events-none",
            div { class: "pointer-events-auto w-full max-w-lg bg-card rounded-t-3xl voyage-sheet border-t border-border pb-safe",
                // Drag handle
                div { class: "flex justify-center pt-3 pb-1.5",
                    div { class: "w-10 h-1 rounded-full bg-border-strong" }
                }
                // Content slot
                div { class: "px-5 pb-5",
                    {children}
                }
            }
        }
    }
}
