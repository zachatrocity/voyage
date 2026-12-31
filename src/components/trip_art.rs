use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DestinationTheme {
    Coastal,
    Park,
    Alpine,
    City,
}

impl DestinationTheme {
    pub fn from_trip_name(name: &str) -> Self {
        let lower = name.to_ascii_lowercase();
        if lower.contains("disney")
            || lower.contains("park")
            || lower.contains("universal")
            || lower.contains("magic")
            || lower.contains("orlando")
        {
            DestinationTheme::Park
        } else if lower.contains("ski")
            || lower.contains("mountain")
            || lower.contains("alps")
            || lower.contains("banff")
            || lower.contains("aspen")
            || lower.contains("tahoe")
            || lower.contains("denver")
        {
            DestinationTheme::Alpine
        } else if lower.contains("cruise")
            || lower.contains("caribbean")
            || lower.contains("beach")
            || lower.contains("island")
            || lower.contains("hawaii")
            || lower.contains("cancun")
            || lower.contains("miami")
            || lower.contains("coast")
        {
            DestinationTheme::Coastal
        } else {
            DestinationTheme::City
        }
    }

    fn hero_gradient(&self) -> &'static str {
        match self {
            DestinationTheme::Coastal => {
                "background: linear-gradient(155deg, #135A63 0%, #176F76 48%, #0E3F4A 100%);"
            }
            DestinationTheme::Park => {
                "background: linear-gradient(155deg, #27345E 0%, #3F477C 52%, #192443 100%);"
            }
            DestinationTheme::Alpine => {
                "background: linear-gradient(155deg, #1E445A 0%, #2D6073 50%, #142F40 100%);"
            }
            DestinationTheme::City => {
                "background: linear-gradient(155deg, #185159 0%, #265D66 50%, #133942 100%);"
            }
        }
    }
}

/// Square illustrated vector destination thumbnail for `TripCard` (64x64).
#[component]
pub fn TripThumbnailArt(trip_name: String) -> Element {
    let theme = DestinationTheme::from_trip_name(&trip_name);
    rsx! {
        div {
            class: "w-16 h-16 rounded-xl overflow-hidden shrink-0 relative border border-black/8 dark:border-white/10 shadow-xs",
            "aria-hidden": "true",
            match theme {
                DestinationTheme::Coastal => rsx! {
                    svg {
                        view_box: "0 0 64 64",
                        class: "w-full h-full",
                        xmlns: "http://www.w3.org/2000/svg",
                        defs {
                            linearGradient { id: "coast-bg", x1: "0", y1: "0", x2: "1", y2: "1",
                                stop { offset: "0%", stop_color: "#22858E" }
                                stop { offset: "100%", stop_color: "#114750" }
                            }
                        }
                        rect { width: "64", height: "64", fill: "url(#coast-bg)" }
                        // Subtle nautical waves
                        path { d: "M-4 48 Q12 43 28 48 T68 48 L68 68 L-4 68 Z", fill: "#0D3A42", opacity: "0.55" }
                        path { d: "M-4 54 Q16 50 32 54 T68 54", stroke: "#7EE0DA", stroke_width: "1.2", fill: "none", opacity: "0.45" }
                        // Sun
                        circle { cx: "48", cy: "16", r: "7", fill: "#F6C88F", opacity: "0.9" }
                        // Island silhouette + palm
                        path { d: "M10 47 C16 37 32 36 42 47 Z", fill: "#D9B382" }
                        path { d: "M24 41 C25 32 28 26 31 22", stroke: "#5D4037", stroke_width: "2", stroke_linecap: "round", fill: "none" }
                        path { d: "M31 22 C26 18 20 20 18 24 M31 22 C35 17 41 19 42 23 M31 22 C28 15 33 13 37 15", stroke: "#4ADE80", stroke_width: "2", stroke_linecap: "round", fill: "none" }
                    }
                },
                DestinationTheme::Park => rsx! {
                    svg {
                        view_box: "0 0 64 64",
                        class: "w-full h-full",
                        xmlns: "http://www.w3.org/2000/svg",
                        defs {
                            linearGradient { id: "park-bg", x1: "0", y1: "0", x2: "0", y2: "1",
                                stop { offset: "0%", stop_color: "#2E3A68" }
                                stop { offset: "100%", stop_color: "#5A5D8F" }
                            }
                        }
                        rect { width: "64", height: "64", fill: "url(#park-bg)" }
                        // Sparkles / stars
                        circle { cx: "15", cy: "14", r: "1.5", fill: "#FDE68A" }
                        circle { cx: "50", cy: "12", r: "1.8", fill: "#FDE68A" }
                        circle { cx: "44", cy: "22", r: "1.2", fill: "#BAE6FD" }
                        // Castle spires silhouette
                        path { d: "M14 58 V36 H22 V28 L26 20 L30 28 V32 H34 V24 L38 15 L42 24 V36 H50 V58 Z", fill: "#EDE9FE", opacity: "0.92" }
                        path { d: "M26 58 V46 C26 42 38 42 38 46 V58 Z", fill: "#3B4272" }
                        rect { x: "0", y: "54", width: "64", height: "10", fill: "#1F274D", opacity: "0.7" }
                    }
                },
                DestinationTheme::Alpine => rsx! {
                    svg {
                        view_box: "0 0 64 64",
                        class: "w-full h-full",
                        xmlns: "http://www.w3.org/2000/svg",
                        defs {
                            linearGradient { id: "alp-bg", x1: "0", y1: "0", x2: "0", y2: "1",
                                stop { offset: "0%", stop_color: "#25596D" }
                                stop { offset: "100%", stop_color: "#153342" }
                            }
                        }
                        rect { width: "64", height: "64", fill: "url(#alp-bg)" }
                        circle { cx: "48", cy: "16", r: "6", fill: "#FDE68A", opacity: "0.85" }
                        path { d: "M-4 58 L20 22 L42 58 Z", fill: "#67A4B5" }
                        path { d: "M20 22 L13 33 L20 30 L27 33 Z", fill: "#F8FAFC" }
                        path { d: "M22 58 L42 28 L66 58 Z", fill: "#2B6A7E" }
                        path { d: "M42 28 L36 37 L42 35 L48 37 Z", fill: "#E2E8F0" }
                    }
                },
                DestinationTheme::City => rsx! {
                    svg {
                        view_box: "0 0 64 64",
                        class: "w-full h-full",
                        xmlns: "http://www.w3.org/2000/svg",
                        defs {
                            linearGradient { id: "city-bg", x1: "0", y1: "0", x2: "1", y2: "1",
                                stop { offset: "0%", stop_color: "#1B6970" }
                                stop { offset: "100%", stop_color: "#103B42" }
                            }
                        }
                        rect { width: "64", height: "64", fill: "url(#city-bg)" }
                        // Topographic arcs + route line
                        circle { cx: "16", cy: "48", r: "22", stroke: "#5EEAD4", stroke_width: "1", fill: "none", opacity: "0.25" }
                        circle { cx: "16", cy: "48", r: "34", stroke: "#5EEAD4", stroke_width: "1", fill: "none", opacity: "0.18" }
                        path { d: "M12 46 Q32 22 52 18", stroke: "#FDBA8C", stroke_width: "2", stroke_dasharray: "3 3", fill: "none" }
                        circle { cx: "12", cy: "46", r: "3.2", fill: "#FDBA8C" }
                        circle { cx: "52", cy: "18", r: "3.5", fill: "#FFFFFF" }
                    }
                },
            }
        }
    }
}

/// Full-bleed illustrated cartographic hero background with compass rose watermark + protective scrim.
#[component]
pub fn TripHeroBackground(trip_name: String) -> Element {
    let theme = DestinationTheme::from_trip_name(&trip_name);
    let grad = theme.hero_gradient();
    rsx! {
        div {
            class: "absolute inset-0 pointer-events-none select-none overflow-hidden",
            style: "{grad}",
            "aria-hidden": "true",
            svg {
                view_box: "0 0 420 220",
                preserve_aspect_ratio: "xMidYMid slice",
                class: "w-full h-full opacity-35",
                xmlns: "http://www.w3.org/2000/svg",
                // Cartographic contour rings
                path { d: "M-20 175 C55 130 140 165 230 120 C310 80 375 110 445 75", stroke: "#99F6E4", stroke_width: "1.2", fill: "none", opacity: "0.45" }
                path { d: "M-20 198 C75 155 165 188 265 145 C340 112 395 135 445 115", stroke: "#99F6E4", stroke_width: "1", fill: "none", opacity: "0.35" }
                path { d: "M10 35 C95 62 175 24 270 55 C340 78 390 48 440 30", stroke: "#E2E8F0", stroke_width: "1", fill: "none", opacity: "0.28" }
                // Dashed sea/flight route line
                path { d: "M35 160 Q180 65 348 82", stroke: "#FDE68A", stroke_width: "1.6", stroke_dasharray: "5 5", fill: "none", opacity: "0.65" }
                circle { cx: "35", cy: "160", r: "3.5", fill: "#FDE68A", opacity: "0.8" }
                // Soft coastal landmass silhouettes
                path { d: "M270 220 C295 185 345 165 420 175 L420 220 Z", fill: "#E7D5B8", opacity: "0.26" }
                path { d: "M140 22 C175 10 220 18 242 36 C215 48 165 42 140 22 Z", fill: "#E7D5B8", opacity: "0.22" }
                // Compass rose watermark top-right
                g { transform: "translate(345, 58)", stroke: "#FFFFFF", fill: "none", opacity: "0.45",
                    circle { cx: "0", cy: "0", r: "28", stroke_width: "1.1" }
                    circle { cx: "0", cy: "0", r: "21", stroke_width: "0.8", stroke_dasharray: "2 3" }
                    path { d: "M0 -34 L5 -5 L34 0 L5 5 L0 34 L-5 5 L-34 0 L-5 -5 Z", stroke_width: "1.1", fill: "#FFFFFF", fill_opacity: "0.14" }
                    path { d: "M-16 -16 L16 16 M16 -16 L-16 16", stroke_width: "0.8", opacity: "0.6" }
                }
            }
            // Protective bottom-to-top scrim guarantees >8:1 white headline legibility
            div {
                class: "absolute inset-0",
                style: "background: linear-gradient(180deg, rgba(10, 26, 34, 0.25) 0%, rgba(10, 26, 34, 0.55) 100%);",
            }
        }
    }
}
