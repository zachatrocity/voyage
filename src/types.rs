use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Flight,
    Hotel,
    CarRental,
    Transport,
    Cruise,
    Activity,
    Other,
}

impl Category {
    pub fn key(&self) -> &'static str {
        match self {
            Category::Flight => "flight",
            Category::Hotel => "hotel",
            Category::CarRental => "car_rental",
            Category::Transport => "transport",
            Category::Cruise => "cruise",
            Category::Activity => "activity",
            Category::Other => "other",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "flight" | "flights" => Category::Flight,
            "hotel" | "hotels" | "lodging" | "stay" => Category::Hotel,
            "car_rental" | "carrental" | "car-rental" | "car" => Category::CarRental,
            "transport" | "rideshare" | "transit" | "shuttle" | "train" => Category::Transport,
            "cruise" | "cruises" => Category::Cruise,
            "activity" | "activities" | "park" | "theme_park" => Category::Activity,
            _ => Category::Other,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Category::Flight => "Flight",
            Category::Hotel => "Hotel",
            Category::CarRental => "Car Rental",
            Category::Transport => "Transport",
            Category::Cruise => "Cruise",
            Category::Activity => "Activity",
            Category::Other => "Travel",
        }
    }

    pub fn plural_label(&self) -> &'static str {
        match self {
            Category::Flight => "Flights",
            Category::Hotel => "Hotels",
            Category::CarRental => "Car Rental",
            Category::Transport => "Transport",
            Category::Cruise => "Cruises",
            Category::Activity => "Activities",
            Category::Other => "Other",
        }
    }

    /// High-contrast solid icon badge classes (WCAG AA+ in both light and dark modes).
    pub fn icon_circle_class(&self) -> &'static str {
        match self {
            Category::Flight => "bg-[#15656C] text-white dark:bg-[#14585F] dark:text-[#99F6E4]",
            Category::Hotel => "bg-[#C85627] text-white dark:bg-[#C6572A] dark:text-white",
            Category::CarRental => "bg-[#B45309] text-white dark:bg-[#9A5B13] dark:text-[#FEF08A]",
            Category::Transport => "bg-[#1B7A56] text-white dark:bg-[#166547] dark:text-[#A7F3D0]",
            Category::Cruise => "bg-[#1D5F8A] text-white dark:bg-[#1C4D70] dark:text-[#BAE6FD]",
            Category::Activity => "bg-[#6D4C9E] text-white dark:bg-[#5B3E87] dark:text-[#E9D5FF]",
            Category::Other => "bg-[#5C554F] text-white dark:bg-[#334155] dark:text-[#CBD5E1]",
        }
    }

    /// Accessible tinted pill surface + ink pair (WCAG AA+ in light & dark modes).
    pub fn pill_class(&self) -> &'static str {
        match self {
            Category::Flight => {
                "bg-[#15656C]/12 text-[#115056] dark:bg-[#2DD4BF]/15 dark:text-[#5EEAD4]"
            }
            Category::Hotel => {
                "bg-[#C85627]/12 text-[#9A3E18] dark:bg-[#EA7D4F]/18 dark:text-[#FDBA8C]"
            }
            Category::CarRental => {
                "bg-[#B45309]/12 text-[#854D0E] dark:bg-[#F59E0B]/16 dark:text-[#FCD34D]"
            }
            Category::Transport => {
                "bg-[#1B7A56]/12 text-[#135D41] dark:bg-[#34D399]/16 dark:text-[#6EE7B7]"
            }
            Category::Cruise => {
                "bg-[#1D5F8A]/12 text-[#164A6C] dark:bg-[#38BDF8]/16 dark:text-[#7DD3FC]"
            }
            Category::Activity => {
                "bg-[#6D4C9E]/12 text-[#52357B] dark:bg-[#A78BFA]/16 dark:text-[#D8B4FE]"
            }
            Category::Other => "bg-surface-subtle text-muted",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ItineraryStatus {
    Confirmed,
    Pending,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Email {
    pub id: String,
    pub subject: String,
    pub sender: String,
    pub sender_email: String,
    pub date: String,
    pub body_preview: String,
    pub category: Category,
    pub tags: Vec<String>,
    pub trip_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trip {
    pub id: String,
    pub name: String,
    pub date_range: String,
    pub email_count: usize,
    pub confirmed_count: usize,
    #[serde(default)]
    pub route: Option<String>,
    #[serde(default)]
    pub traveler_count: usize,
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
}

impl From<&crate::api::TripResponse> for Trip {
    fn from(t: &crate::api::TripResponse) -> Self {
        Self {
            id: t.id.clone(),
            name: t.name.clone(),
            date_range: t.date_range.clone(),
            email_count: t.email_count,
            confirmed_count: t.confirmed_count,
            route: t.route.clone(),
            traveler_count: t.traveler_count,
            categories: t.categories.clone(),
            start_date: t.start_date.clone(),
            end_date: t.end_date.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FlightSegment {
    pub flight_number: Option<String>,
    pub airline: Option<String>,
    pub departure_airport: Option<String>,
    pub departure_city: Option<String>,
    pub arrival_airport: Option<String>,
    pub arrival_city: Option<String>,
    pub departure_date: Option<String>,
    pub departure_time: Option<String>,
    pub arrival_date: Option<String>,
    pub arrival_time: Option<String>,
    pub duration: Option<String>,
    pub seat: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct HotelDetails {
    pub property_name: Option<String>,
    pub check_in_date: Option<String>,
    pub check_in_time: Option<String>,
    pub check_out_date: Option<String>,
    pub check_out_time: Option<String>,
    pub nights: Option<u32>,
    pub room_type: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CarRentalDetails {
    pub company: Option<String>,
    pub pickup_location: Option<String>,
    pub pickup_date: Option<String>,
    pub pickup_time: Option<String>,
    pub return_date: Option<String>,
    pub return_time: Option<String>,
    pub vehicle_class: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CruiseDetails {
    pub cruise_line: Option<String>,
    pub ship_name: Option<String>,
    pub embarkation_port: Option<String>,
    pub departure_date: Option<String>,
    pub return_date: Option<String>,
    pub stateroom: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ActivityDetails {
    pub name: Option<String>,
    pub venue: Option<String>,
    pub date: Option<String>,
    pub end_date: Option<String>,
    pub time: Option<String>,
    pub ticket_type: Option<String>,
    pub quantity: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TransportDetails {
    pub provider: Option<String>,
    pub pickup_location: Option<String>,
    pub dropoff_location: Option<String>,
    pub date: Option<String>,
    pub time: Option<String>,
    pub mode: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TravelDetails {
    pub event_date: Option<String>,
    pub event_end_date: Option<String>,
    pub event_time: Option<String>,
    pub date_source: Option<String>,
    pub category_hint: Option<String>,
    pub confirmation_code: Option<String>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub provider: Option<String>,
    pub location: Option<String>,
    pub travelers: Vec<String>,
    pub flights: Vec<FlightSegment>,
    pub hotel: Option<HotelDetails>,
    pub car_rental: Option<CarRentalDetails>,
    pub cruise: Option<CruiseDetails>,
    pub activity: Option<ActivityDetails>,
    pub transport: Option<TransportDetails>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfirmationEntry {
    pub code: String,
    pub category: Category,
    pub provider: Option<String>,
    pub label: Option<String>,
    pub message_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TripSummary {
    pub route: Option<String>,
    pub origin_code: Option<String>,
    pub origin_city: Option<String>,
    pub dest_code: Option<String>,
    pub dest_city: Option<String>,
    pub airline_summary: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub nights: u32,
    pub travelers: Vec<String>,
    pub traveler_count: usize,
    pub categories: Vec<Category>,
    pub flights: Vec<FlightSegment>,
    pub stays: Vec<HotelDetails>,
    pub car_rentals: Vec<CarRentalDetails>,
    pub cruises: Vec<CruiseDetails>,
    pub activities: Vec<ActivityDetails>,
    pub transports: Vec<TransportDetails>,
    pub confirmations: Vec<ConfirmationEntry>,
}

impl TripSummary {
    /// Returns true if the summary contains any meaningful extracted info to display.
    pub fn has_useful_info(&self) -> bool {
        self.route.is_some()
            || (self.origin_code.is_some() && self.dest_code.is_some())
            || !self.flights.is_empty()
            || !self.travelers.is_empty()
            || !self.stays.is_empty()
            || !self.car_rentals.is_empty()
            || !self.cruises.is_empty()
            || !self.activities.is_empty()
            || !self.transports.is_empty()
            || !self.confirmations.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItineraryItem {
    pub id: String,
    pub trip_id: String,
    pub email_id: String,
    pub title: String,
    pub detail: String,
    pub sub_detail: Option<String>,
    pub confirmation_code: Option<String>,
    pub date: String,
    pub date_meta: Option<String>,
    pub is_fallback_date: bool,
    pub badge_label: Option<String>,
    pub category: Category,
    pub status: ItineraryStatus,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transport_category_round_trips_and_aliases() {
        assert_eq!(Category::Transport.key(), "transport");
        assert_eq!(Category::Transport.label(), "Transport");
        assert_eq!(Category::Transport.plural_label(), "Transport");
        for alias in [
            "transport",
            "rideshare",
            "transit",
            "shuttle",
            "train",
            "SHUTTLE",
        ] {
            assert_eq!(Category::from_key(alias), Category::Transport);
        }
    }

    #[test]
    fn trip_summary_has_useful_info_checks_all_buckets() {
        let empty = TripSummary::default();
        assert!(!empty.has_useful_info());

        let with_route = TripSummary {
            route: Some("BOI ⇄ SAN".to_string()),
            ..Default::default()
        };
        assert!(with_route.has_useful_info());

        let with_transport = TripSummary {
            transports: vec![TransportDetails {
                provider: Some("Uber".to_string()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(with_transport.has_useful_info());
    }
}
