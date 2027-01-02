use dioxus::prelude::*;

use components::Toast;
use views::{AppShell, EmailDetail, EmailList, Home, Itinerary, Navbar, Settings, Trips};

pub mod api;
mod components;
pub mod config;
pub mod generated;
pub mod notification;
mod types;
pub mod utils;
mod views;

use api::ClassifiersConfig;
use config::{load_config, load_theme};
use types::*;

pub static EMAILS: GlobalSignal<Vec<Email>> = Signal::global(Vec::new);
pub static TRIPS: GlobalSignal<Vec<Trip>> = Signal::global(Vec::new);
pub static SELECTED_EMAIL: GlobalSignal<Option<String>> = Signal::global(|| None);
pub static SELECTED_TRIP: GlobalSignal<Option<String>> = Signal::global(|| None);
pub static EMAIL_LIST_QUERY: GlobalSignal<String> = Signal::global(String::new);
pub static EMAIL_LIST_FILTER: GlobalSignal<String> = Signal::global(|| "all".to_string());
pub static CLASSIFIERS: GlobalSignal<Option<ClassifiersConfig>> = Signal::global(|| None);

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppShell)]
        #[layout(Navbar)]
            #[route("/")]
            Home {},
            #[route("/emails")]
            EmailList {},
            #[route("/trips")]
            Trips {},
            #[route("/settings")]
            Settings {},
        #[end_layout]
        #[route("/itinerary")]
        Itinerary {},
        #[route("/email")]
        EmailDetail {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const APP_ICON_PNG: Asset = asset!("/assets/icons/icon-192.png");
const APPLE_TOUCH_ICON: Asset = asset!("/assets/icons/icon-180.png");
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
const DX_COMPONENTS_CSS: Asset = asset!("/assets/dx-components-theme.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_future(|| async {
        load_theme().await;
        load_config().await;
    });

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "icon", r#type: "image/png", href: APP_ICON_PNG }
        document::Link { rel: "apple-touch-icon", href: APPLE_TOUCH_ICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: DX_COMPONENTS_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1.0, viewport-fit=cover"
        }
        div { class: "min-h-dvh w-full bg-background text-foreground",
            Router::<Route> {}
            Toast {}
        }
    }
}
