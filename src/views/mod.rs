//! The views module contains the components for all Layouts and Routes for our app.

mod app_shell;
pub use app_shell::AppShell;

mod home;
pub use home::Home;

mod navbar;
pub use navbar::Navbar;

mod trips;
pub use trips::Trips;

mod itinerary;
pub use itinerary::Itinerary;

mod email_detail;
pub use email_detail::EmailDetail;

mod email_list;
pub use email_list::EmailList;

mod settings;
pub use settings::Settings;
