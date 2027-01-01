use crate::components::bottom_nav::BottomNavBar;
use crate::config::{APP_CONFIG, CONFIG_LOADED};
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Navbar() -> Element {
    let route: Route = use_route();
    let nav = navigator();

    // Redirect to Settings only after localStorage config finishes loading (avoids startup flash).
    let route_for_effect = route.clone();
    use_effect(move || {
        if CONFIG_LOADED()
            && APP_CONFIG.read().server_url.trim().is_empty()
            && route_for_effect != (Route::Settings {})
        {
            nav.replace(Route::Settings {});
        }
    });

    let active_tab = match route {
        Route::Home {} => "home",
        Route::EmailList {} => "emails",
        Route::Trips {} => "trips",
        Route::Itinerary {} => "trips",
        Route::EmailDetail {} => "emails",
        Route::Settings {} => "settings",
    };

    rsx! {
        div { class: "flex flex-col min-h-dvh bg-background",
            main { class: "flex-1 pb-20",
                Outlet::<Route> {}
            }
            BottomNavBar { active_tab: active_tab.to_string() }
        }
    }
}
