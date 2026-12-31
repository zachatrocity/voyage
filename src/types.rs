use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Flight,
    Hotel,
    CarRental,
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
            Category::Cruise => "cruise",
            Category::Activity => "activity",
            Category::Other => "other",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "flight" | "flights" => Category::Flight,
            "hotel" | "hotels" => Category::Hotel,
            "car_rental" | "carrental" | "car-rental" | "car" => Category::CarRental,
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
    pub category: Category,
    pub status: ItineraryStatus,
}
