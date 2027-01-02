use dioxus::prelude::*;

use crate::config::{APP_CONFIG, CONFIG_LOADED};
use crate::Route;

const BACK_BRIDGE_JS: &str = r##"
window.__voyageSendBack = () => dioxus.send("back");
window.__voyageHandleBack = () => {
    const modals = document.querySelectorAll('[aria-modal="true"]');
    if (modals.length > 0) {
        const topModal = modals[modals.length - 1];
        if (typeof topModal.click === "function") {
            topModal.click();
        }
        return true;
    }

    const menu = document.querySelector('[role="menu"]');
    if (menu) {
        const host = menu.closest('[data-voyage-menu-backdrop="true"]');
        if (host && typeof host.click === "function") {
            host.click();
            return true;
        }
    }

    if (window.__voyageCanGoBack === true && typeof window.__voyageSendBack === "function") {
        window.__voyageSendBack();
        return true;
    }

    return false;
};
await new Promise(() => {});
"##;

#[derive(Debug, Clone, PartialEq)]
pub enum BackAction {
    /// Let the host OS handle back (minimize/close the app).
    Exit,
    /// Pop the router back stack.
    GoBack,
    /// Replace current route with its logical parent when history is empty.
    Replace(Route),
}

pub fn resolve_back_action(
    route: &Route,
    can_go_back: bool,
    config_loaded: bool,
    server_configured: bool,
) -> BackAction {
    match route {
        Route::Home {} => BackAction::Exit,
        Route::Settings {} if config_loaded && !server_configured => BackAction::Exit,
        Route::Itinerary {} => {
            if can_go_back {
                BackAction::GoBack
            } else {
                BackAction::Replace(Route::Trips {})
            }
        }
        Route::EmailDetail {} => {
            if can_go_back {
                BackAction::GoBack
            } else {
                BackAction::Replace(Route::EmailList {})
            }
        }
        Route::EmailList {} | Route::Trips {} | Route::Settings {} => {
            if can_go_back {
                BackAction::GoBack
            } else {
                BackAction::Replace(Route::Home {})
            }
        }
    }
}

/// Root router layout mounted across all routes to bridge native Android back gestures
/// with Dioxus in-app navigation and open modal/sheet dismissal.
#[component]
pub fn AppShell() -> Element {
    let route: Route = use_route();
    let nav = use_navigator();
    let mut current_route = use_signal(|| route.clone());
    if *current_route.peek() != route {
        current_route.set(route.clone());
    }

    // Keep JS aware of whether back navigation should stay in-app or exit.
    use_effect(move || {
        let active_route = current_route();
        let config_loaded = CONFIG_LOADED();
        let server_configured = !APP_CONFIG.read().server_url.trim().is_empty();
        let can_handle = resolve_back_action(
            &active_route,
            nav.can_go_back(),
            config_loaded,
            server_configured,
        ) != BackAction::Exit;

        let _ = document::eval(&format!(
            "window.__voyageCanGoBack = {};",
            if can_handle { "true" } else { "false" }
        ));
    });

    // Long-lived JS <-> Rust channel for native Android back button / edge-swipe gestures.
    use_future(move || async move {
        let mut eval = document::eval(BACK_BRIDGE_JS);
        while eval.recv::<String>().await.is_ok() {
            let active_route = current_route.peek().clone();
            let config_loaded = *CONFIG_LOADED.peek();
            let server_configured = !APP_CONFIG.peek().server_url.trim().is_empty();
            match resolve_back_action(
                &active_route,
                nav.can_go_back(),
                config_loaded,
                server_configured,
            ) {
                BackAction::GoBack => nav.go_back(),
                BackAction::Replace(target) => {
                    nav.replace(target);
                }
                BackAction::Exit => {}
            }
        }
    });

    rsx! {
        Outlet::<Route> {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_always_exits_app() {
        assert_eq!(
            resolve_back_action(&Route::Home {}, false, true, true),
            BackAction::Exit
        );
        assert_eq!(
            resolve_back_action(&Route::Home {}, true, true, true),
            BackAction::Exit
        );
    }

    #[test]
    fn unconfigured_settings_exits_instead_of_looping() {
        assert_eq!(
            resolve_back_action(&Route::Settings {}, false, true, false),
            BackAction::Exit
        );
        assert_eq!(
            resolve_back_action(&Route::Settings {}, true, true, false),
            BackAction::Exit
        );
    }

    #[test]
    fn detail_routes_go_back_or_fallback_to_parent() {
        assert_eq!(
            resolve_back_action(&Route::Itinerary {}, true, true, true),
            BackAction::GoBack
        );
        assert_eq!(
            resolve_back_action(&Route::Itinerary {}, false, true, true),
            BackAction::Replace(Route::Trips {})
        );
        assert_eq!(
            resolve_back_action(&Route::EmailDetail {}, true, true, true),
            BackAction::GoBack
        );
        assert_eq!(
            resolve_back_action(&Route::EmailDetail {}, false, true, true),
            BackAction::Replace(Route::EmailList {})
        );
    }

    #[test]
    fn secondary_tabs_go_back_or_fallback_to_home() {
        for route in [Route::Trips {}, Route::EmailList {}, Route::Settings {}] {
            assert_eq!(
                resolve_back_action(&route, true, true, true),
                BackAction::GoBack
            );
            assert_eq!(
                resolve_back_action(&route, false, true, true),
                BackAction::Replace(Route::Home {})
            );
        }
    }
}
