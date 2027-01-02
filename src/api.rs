use dioxus::prelude::ReadableExt;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

use crate::config::APP_CONFIG;
use crate::generated::api_types as gen;
use crate::types::{
    ActivityDetails, CarRentalDetails, Category, ConfirmationEntry, CruiseDetails, FlightSegment,
    HotelDetails, TransportDetails, TravelDetails, TripSummary,
};

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub enum ApiError {
    Network(String),
    Decode(String),
    Server { status: u16, message: String },
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::Network(msg) => write!(f, "Network error: {msg}"),
            ApiError::Decode(msg) => write!(f, "Decode error: {msg}"),
            ApiError::Server { status, message } => {
                write!(f, "Server error ({status}): {message}")
            }
        }
    }
}

// ---------------------------------------------------------------------------
// App-facing response types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmailResult {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResults {
    pub emails: Vec<EmailResult>,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TripResponse {
    pub id: String,
    pub name: String,
    pub date_range: String,
    pub email_count: usize,
    pub confirmed_count: usize,
    pub route: Option<String>,
    pub traveler_count: usize,
    pub categories: Vec<Category>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TripsResponse {
    pub trips: Vec<TripResponse>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TripEmailItem {
    pub id: String,
    pub subject: String,
    pub sender: String,
    pub date: String,
    pub category: Category,
    pub tags: Vec<String>,
    pub body_preview: String,
    pub event_date: Option<String>,
    pub event_end_date: Option<String>,
    pub event_time: Option<String>,
    pub date_source: String,
    pub confirmation_code: Option<String>,
    pub travel_details: Option<TravelDetails>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TripEmailsResponse {
    pub trip_id: String,
    pub summary: Option<TripSummary>,
    pub emails: Vec<TripEmailItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssociateTripResponse {
    pub email_id: String,
    pub trip_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailContentResponse {
    pub message_id: String,
    pub body: String,
    pub html_body: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryRule {
    pub domains: Vec<String>,
    pub subject_keywords: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassifiersConfig {
    pub categories: std::collections::HashMap<String, CategoryRule>,
    pub category_titles: std::collections::HashMap<String, String>,
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn diag_trips_config(call: &str) {
    let cfg = APP_CONFIG.read();
    eprintln!(
        "[diag][api::{call}] config server_url={} api_key_present={}",
        cfg.server_url,
        !cfg.api_key.is_empty()
    );
}

fn diag_req_start(call: &str, method: &str, url: &str) {
    eprintln!("[diag][api::{call}] request start method={method} url={url}");
}

fn diag_req_end(call: &str, method: &str, url: &str, status: u16) {
    eprintln!("[diag][api::{call}] request end method={method} url={url} status={status}");
}

fn diag_req_failure(call: &str, method: &str, url: &str, error: &str) {
    eprintln!("[diag][api::{call}] request failure method={method} url={url} error={error}");
}

fn client() -> Result<(reqwest::Client, String), ApiError> {
    let cfg = APP_CONFIG.read();

    if cfg.server_url.trim().is_empty() {
        return Err(ApiError::Server {
            status: 400,
            message: "Server is not configured yet. Open Settings and connect your server."
                .to_string(),
        });
    }

    let mut headers = HeaderMap::new();
    if !cfg.api_key.is_empty() {
        let val =
            HeaderValue::from_str(&cfg.api_key).map_err(|e| ApiError::Network(e.to_string()))?;
        headers.insert("X-API-Key", val);
    }
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .map_err(|e| ApiError::Network(e.to_string()))?;
    let base = format!("{}/api/v1", cfg.server_url.trim_end_matches('/'));
    Ok((client, base))
}

async fn handle_response<T: serde::de::DeserializeOwned>(
    resp: reqwest::Response,
) -> Result<T, ApiError> {
    let status = resp.status().as_u16();
    if !resp.status().is_success() {
        let message = resp.text().await.unwrap_or_default();
        return Err(ApiError::Server { status, message });
    }
    resp.json::<T>()
        .await
        .map_err(|e| ApiError::Decode(e.to_string()))
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.and_then(|s| {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

fn parse_category(value: Option<String>) -> Category {
    match value {
        Some(v) => Category::from_key(&v),
        None => Category::Other,
    }
}

pub fn infer_category(subject: &str, tags: &[String]) -> Category {
    let s = subject.to_ascii_lowercase();
    let has_tag = |needle: &str| {
        tags.iter().any(|t| {
            let tl = t.to_ascii_lowercase();
            !tl.starts_with("trip:") && (tl == needle || tl.contains(needle))
        })
    };

    // 1. Honor explicit category tags from backend/IMAP first (excluding `trip:*` tags)
    if has_tag("cruise") {
        return Category::Cruise;
    }
    if has_tag("car_rental") || has_tag("car-rental") || has_tag("carrental") {
        return Category::CarRental;
    }
    if has_tag("transport")
        || has_tag("rideshare")
        || has_tag("transit")
        || has_tag("shuttle")
        || has_tag("train")
    {
        return Category::Transport;
    }
    if has_tag("activity") {
        return Category::Activity;
    }
    if has_tag("hotel") {
        return Category::Hotel;
    }
    if has_tag("flight") {
        return Category::Flight;
    }

    // 2. Fallback to unambiguous subject keywords (specific before generic)
    if s.contains("cruise") || s.contains("embarkation") || s.contains("stateroom") {
        Category::Cruise
    } else if s.contains("car rental")
        || s.contains("rental")
        || s.contains("hertz")
        || s.contains("avis")
        || s.contains("enterprise")
    {
        Category::CarRental
    } else if s.contains("uber")
        || s.contains("lyft")
        || s.contains("amtrak")
        || s.contains("shuttle")
        || s.contains("airport transfer")
        || s.contains("train ticket")
        || s.contains("rail pass")
    {
        Category::Transport
    } else if s.contains("flight")
        || s.contains("airline")
        || s.contains("boarding")
        || s.contains("e-ticket")
        || s.contains("eticket")
    {
        Category::Flight
    } else if s.contains("park")
        || s.contains("activity")
        || s.contains("ticket")
        || s.contains("tour")
        || s.contains("excursion")
    {
        Category::Activity
    } else if s.contains("hotel")
        || s.contains("resort")
        || s.contains("check-in")
        || s.contains("reservation")
    {
        Category::Hotel
    } else {
        Category::Other
    }
}

fn map_email(raw: gen::EmailResult) -> EmailResult {
    let raw_from = raw.from.unwrap_or_default();
    let (sender, parsed_email) = crate::utils::parse_sender(&raw_from, "");
    let subject = raw.subject.unwrap_or_default();
    let tags = raw.tags.unwrap_or_default();
    let parsed_cat = parse_category(raw.category);
    let category = if parsed_cat == Category::Other {
        infer_category(&subject, &tags)
    } else {
        parsed_cat
    };
    let trip_id = raw.trip_id.filter(|s| !s.trim().is_empty()).or_else(|| {
        tags.iter()
            .find_map(|t| t.strip_prefix("trip:").map(|s| s.to_string()))
    });

    EmailResult {
        id: raw
            .message_id
            .or(raw.thread_id)
            .unwrap_or_else(|| "unknown".to_string()),
        subject,
        sender,
        sender_email: parsed_email.unwrap_or_default(),
        date: raw.date.unwrap_or_default(),
        body_preview: raw.body_preview.unwrap_or_default(),
        category,
        tags,
        trip_id,
    }
}

fn map_trip(raw: gen::TripResponse) -> TripResponse {
    let categories = raw
        .categories
        .unwrap_or_default()
        .into_iter()
        .map(|c| Category::from_key(&c))
        .collect();

    TripResponse {
        id: raw.id.unwrap_or_default(),
        name: raw.name.unwrap_or_default(),
        date_range: raw.date_range.unwrap_or_default(),
        email_count: raw.email_count.unwrap_or(0).max(0) as usize,
        confirmed_count: raw.confirmed_count.unwrap_or(0).max(0) as usize,
        route: non_empty(raw.route),
        traveler_count: raw.traveler_count.unwrap_or(0).max(0) as usize,
        categories,
        start_date: non_empty(raw.start_date),
        end_date: non_empty(raw.end_date),
    }
}

fn map_flight_segment(raw: gen::ExtractorFlightSegment) -> FlightSegment {
    FlightSegment {
        flight_number: non_empty(raw.flight_number),
        airline: non_empty(raw.airline),
        departure_airport: non_empty(raw.departure_airport),
        departure_city: non_empty(raw.departure_city),
        arrival_airport: non_empty(raw.arrival_airport),
        arrival_city: non_empty(raw.arrival_city),
        departure_date: non_empty(raw.departure_date),
        departure_time: non_empty(raw.departure_time),
        arrival_date: non_empty(raw.arrival_date),
        arrival_time: non_empty(raw.arrival_time),
        duration: non_empty(raw.duration),
        seat: non_empty(raw.seat),
    }
}

fn map_hotel_details(raw: gen::ExtractorHotelDetails) -> HotelDetails {
    HotelDetails {
        property_name: non_empty(raw.property_name),
        check_in_date: non_empty(raw.check_in_date),
        check_in_time: non_empty(raw.check_in_time),
        check_out_date: non_empty(raw.check_out_date),
        check_out_time: non_empty(raw.check_out_time),
        nights: raw.nights.filter(|&n| n > 0).map(|n| n as u32),
        room_type: non_empty(raw.room_type),
        address: non_empty(raw.address),
    }
}

fn map_car_rental_details(raw: gen::ExtractorCarRentalDetails) -> CarRentalDetails {
    CarRentalDetails {
        company: non_empty(raw.company),
        pickup_location: non_empty(raw.pickup_location),
        pickup_date: non_empty(raw.pickup_date),
        pickup_time: non_empty(raw.pickup_time),
        return_date: non_empty(raw.return_date),
        return_time: non_empty(raw.return_time),
        vehicle_class: non_empty(raw.vehicle_class),
    }
}

fn map_cruise_details(raw: gen::ExtractorCruiseDetails) -> CruiseDetails {
    CruiseDetails {
        cruise_line: non_empty(raw.cruise_line),
        ship_name: non_empty(raw.ship_name),
        embarkation_port: non_empty(raw.embarkation_port),
        departure_date: non_empty(raw.departure_date),
        return_date: non_empty(raw.return_date),
        stateroom: non_empty(raw.stateroom),
    }
}

fn map_activity_details(raw: gen::ExtractorActivityDetails) -> ActivityDetails {
    ActivityDetails {
        name: non_empty(raw.name),
        venue: non_empty(raw.venue),
        date: non_empty(raw.date),
        end_date: non_empty(raw.end_date),
        time: non_empty(raw.time),
        ticket_type: non_empty(raw.ticket_type),
        quantity: raw.quantity.filter(|&q| q > 0).map(|q| q as u32),
    }
}

fn map_transport_details(raw: gen::ExtractorTransportDetails) -> TransportDetails {
    TransportDetails {
        provider: non_empty(raw.provider),
        pickup_location: non_empty(raw.pickup_location),
        dropoff_location: non_empty(raw.dropoff_location),
        date: non_empty(raw.date),
        time: non_empty(raw.time),
        mode: non_empty(raw.mode),
    }
}

fn map_travel_details(raw: gen::ExtractorTravelDetails) -> TravelDetails {
    TravelDetails {
        event_date: non_empty(raw.event_date),
        event_end_date: non_empty(raw.event_end_date),
        event_time: non_empty(raw.event_time),
        date_source: non_empty(raw.date_source),
        category_hint: non_empty(raw.category_hint),
        confirmation_code: non_empty(raw.confirmation_code),
        title: non_empty(raw.title),
        subtitle: non_empty(raw.subtitle),
        provider: non_empty(raw.provider),
        location: non_empty(raw.location),
        travelers: raw
            .travelers
            .unwrap_or_default()
            .into_iter()
            .filter_map(|t| non_empty(Some(t)))
            .collect(),
        flights: raw
            .flights
            .unwrap_or_default()
            .into_iter()
            .map(map_flight_segment)
            .collect(),
        hotel: raw.hotel.map(map_hotel_details),
        car_rental: raw.car_rental.map(map_car_rental_details),
        cruise: raw.cruise.map(map_cruise_details),
        activity: raw.activity.map(map_activity_details),
        transport: raw.transport.map(map_transport_details),
    }
}

fn map_confirmation_entry(raw: gen::ExtractorConfirmationEntry) -> Option<ConfirmationEntry> {
    let code = non_empty(raw.code)?;
    Some(ConfirmationEntry {
        code,
        category: parse_category(raw.category),
        provider: non_empty(raw.provider),
        label: non_empty(raw.label),
        message_id: non_empty(raw.message_id),
    })
}

fn map_trip_summary(raw: gen::ExtractorTripSummary) -> TripSummary {
    let travelers: Vec<String> = raw
        .travelers
        .unwrap_or_default()
        .into_iter()
        .filter_map(|t| non_empty(Some(t)))
        .collect();
    let traveler_count = raw
        .traveler_count
        .map(|n| n.max(0) as usize)
        .filter(|&n| n > 0)
        .unwrap_or(travelers.len());

    TripSummary {
        route: non_empty(raw.route),
        origin_code: non_empty(raw.origin_code),
        origin_city: non_empty(raw.origin_city),
        dest_code: non_empty(raw.dest_code),
        dest_city: non_empty(raw.dest_city),
        airline_summary: non_empty(raw.airline_summary),
        start_date: non_empty(raw.start_date),
        end_date: non_empty(raw.end_date),
        nights: raw.nights.unwrap_or(0).max(0) as u32,
        travelers,
        traveler_count,
        categories: raw
            .categories
            .unwrap_or_default()
            .into_iter()
            .map(|c| Category::from_key(&c))
            .collect(),
        flights: raw
            .flights
            .unwrap_or_default()
            .into_iter()
            .map(map_flight_segment)
            .collect(),
        stays: raw
            .stays
            .unwrap_or_default()
            .into_iter()
            .map(map_hotel_details)
            .collect(),
        car_rentals: raw
            .car_rentals
            .unwrap_or_default()
            .into_iter()
            .map(map_car_rental_details)
            .collect(),
        cruises: raw
            .cruises
            .unwrap_or_default()
            .into_iter()
            .map(map_cruise_details)
            .collect(),
        activities: raw
            .activities
            .unwrap_or_default()
            .into_iter()
            .map(map_activity_details)
            .collect(),
        transports: raw
            .transports
            .unwrap_or_default()
            .into_iter()
            .map(map_transport_details)
            .collect(),
        confirmations: raw
            .confirmations
            .unwrap_or_default()
            .into_iter()
            .filter_map(map_confirmation_entry)
            .collect(),
    }
}

/// Maps a generated backend `TripEmailItem` into the app-facing `TripEmailItem`.
/// Contract notes:
/// - Backend `item.category` (and `travel_details.category_hint`) take precedence over client-side
///   `infer_category`, eliminating misclassified "Other" compass icons on the timeline.
/// - Top-level `event_date` / `event_end_date` / `event_time` / `date_source` / `confirmation_code`
///   fall back to `travel_details` if omitted by an older backend response.
fn map_trip_email_item(item: gen::TripEmailItem) -> TripEmailItem {
    let subject = item.subject.unwrap_or_default();
    let tags = item.tags.unwrap_or_default();
    let (sender, _) = crate::utils::parse_sender(&item.from.unwrap_or_default(), "");
    let travel_details = item.travel_details.map(map_travel_details);

    let backend_cat = parse_category(item.category);
    let hint_cat = travel_details
        .as_ref()
        .and_then(|d| d.category_hint.as_deref())
        .map(Category::from_key)
        .unwrap_or(Category::Other);
    let category = if backend_cat != Category::Other {
        backend_cat
    } else if hint_cat != Category::Other {
        hint_cat
    } else {
        infer_category(&subject, &tags)
    };

    let event_date = non_empty(item.event_date)
        .or_else(|| travel_details.as_ref().and_then(|d| d.event_date.clone()));
    let event_end_date = non_empty(item.event_end_date).or_else(|| {
        travel_details
            .as_ref()
            .and_then(|d| d.event_end_date.clone())
    });
    let event_time = non_empty(item.event_time)
        .or_else(|| travel_details.as_ref().and_then(|d| d.event_time.clone()));
    let date_source = non_empty(item.date_source)
        .or_else(|| travel_details.as_ref().and_then(|d| d.date_source.clone()))
        .unwrap_or_else(|| {
            if event_date.is_some() {
                "extracted".to_string()
            } else {
                "email".to_string()
            }
        });
    let confirmation_code = non_empty(item.confirmation_code).or_else(|| {
        travel_details
            .as_ref()
            .and_then(|d| d.confirmation_code.clone())
    });

    TripEmailItem {
        id: item
            .message_id
            .or(item.thread_id)
            .unwrap_or_else(|| "unknown".to_string()),
        subject,
        sender,
        date: item.date.unwrap_or_default(),
        category,
        tags,
        body_preview: item.body_preview.unwrap_or_default(),
        event_date,
        event_end_date,
        event_time,
        date_source,
        confirmation_code,
        travel_details,
    }
}

fn map_classifiers(raw: gen::ClassifierClassifiersConfig) -> ClassifiersConfig {
    let categories = raw
        .categories
        .unwrap_or_default()
        .into_iter()
        .map(|(name, rule)| {
            (
                name,
                CategoryRule {
                    domains: rule.domains.unwrap_or_default(),
                    subject_keywords: rule.subject_keywords.unwrap_or_default(),
                },
            )
        })
        .collect();

    ClassifiersConfig {
        categories,
        category_titles: raw.category_titles.unwrap_or_default(),
    }
}

fn unmap_classifiers(cfg: &ClassifiersConfig) -> gen::ClassifierClassifiersConfig {
    let categories = cfg
        .categories
        .iter()
        .map(|(name, rule)| {
            (
                name.clone(),
                gen::ClassifierCategoryRule {
                    domains: Some(rule.domains.clone()),
                    subject_keywords: Some(rule.subject_keywords.clone()),
                },
            )
        })
        .collect();

    gen::ClassifierClassifiersConfig {
        categories: Some(categories),
        category_titles: Some(cfg.category_titles.clone()),
    }
}

// ---------------------------------------------------------------------------
// Public API functions
// ---------------------------------------------------------------------------

pub async fn search_emails(query: &str, limit: Option<u32>) -> Result<SearchResults, ApiError> {
    let (client, base) = client()?;
    let mut url = format!("{base}/search?q={}", urlencoding::encode(query));
    if let Some(l) = limit {
        url.push_str(&format!("&limit={l}"));
    }

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    let raw: gen::SearchResults = handle_response(resp).await?;
    let emails = raw
        .results
        .unwrap_or_default()
        .into_iter()
        .map(map_email)
        .collect::<Vec<_>>();

    Ok(SearchResults {
        total: raw.count.unwrap_or(0).max(0) as usize,
        emails,
    })
}

pub async fn list_travel_emails(limit: Option<u32>) -> Result<SearchResults, ApiError> {
    let (client, base) = client()?;
    let mut url = format!("{base}/emails/travel");
    if let Some(l) = limit {
        url.push_str(&format!("?limit={l}"));
    }

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    if resp.status().as_u16() == 404 {
        return search_emails("*", limit).await;
    }

    let raw: gen::SearchResults = handle_response(resp).await?;
    let emails = raw
        .results
        .unwrap_or_default()
        .into_iter()
        .map(map_email)
        .collect::<Vec<_>>();

    if emails.is_empty() {
        if let Ok(fallback) = search_emails("*", limit).await {
            if !fallback.emails.is_empty() {
                return Ok(fallback);
            }
        }
    }

    Ok(SearchResults {
        total: raw.count.unwrap_or(emails.len() as i64).max(0) as usize,
        emails,
    })
}

pub async fn get_email(id: &str) -> Result<EmailResult, ApiError> {
    let (client, base) = client()?;
    let encoded_id = urlencoding::encode(id);
    let resp = client
        .get(format!("{base}/email/{encoded_id}"))
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    let raw: gen::EmailResult = handle_response(resp).await?;
    Ok(map_email(raw))
}

pub async fn tag_email(id: &str, tag: &str) -> Result<EmailResult, ApiError> {
    let (client, base) = client()?;
    let encoded_id = urlencoding::encode(id);
    let encoded_tag = urlencoding::encode(tag);
    let resp = client
        .post(format!("{base}/email/{encoded_id}/tags/{encoded_tag}"))
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    let raw: gen::EmailResult = handle_response(resp).await?;
    Ok(map_email(raw))
}

pub async fn get_email_content(id: &str) -> Result<EmailContentResponse, ApiError> {
    let (client, base) = client()?;
    let encoded_id = urlencoding::encode(id);
    let resp = client
        .get(format!("{base}/email/{encoded_id}/content"))
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    handle_response(resp).await
}

pub async fn get_classifiers() -> Result<ClassifiersConfig, ApiError> {
    let (client, base) = client()?;
    let resp = client
        .get(format!("{base}/classifiers"))
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    let raw: gen::ClassifierClassifiersConfig = handle_response(resp).await?;
    Ok(map_classifiers(raw))
}

pub async fn update_classifiers(config: &ClassifiersConfig) -> Result<ClassifiersConfig, ApiError> {
    let (client, base) = client()?;
    let resp = client
        .put(format!("{base}/classifiers"))
        .json(&unmap_classifiers(config))
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    let raw: gen::ClassifierClassifiersConfig = handle_response(resp).await?;
    Ok(map_classifiers(raw))
}

pub async fn reset_classifiers() -> Result<ClassifiersConfig, ApiError> {
    let (client, base) = client()?;
    let resp = client
        .post(format!("{base}/classifiers/reset"))
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    let raw: gen::ClassifierClassifiersConfig = handle_response(resp).await?;
    Ok(map_classifiers(raw))
}

pub async fn associate_email_trip(
    email_id: &str,
    trip_id: &str,
) -> Result<AssociateTripResponse, ApiError> {
    let (client, base) = client()?;
    let encoded_email_id = urlencoding::encode(email_id);
    let encoded_trip_id = urlencoding::encode(trip_id);
    let resp = client
        .post(format!("{base}/email/{encoded_email_id}/trip/{encoded_trip_id}"))
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    let raw: gen::AssociateTripResponse = handle_response(resp).await?;
    Ok(AssociateTripResponse {
        email_id: raw.message_id.unwrap_or_else(|| email_id.to_string()),
        trip_id: raw.trip_id.unwrap_or_else(|| trip_id.to_string()),
    })
}

pub async fn list_trips() -> Result<TripsResponse, ApiError> {
    let call = "list_trips";
    let (client, base) = client()?;
    let url = format!("{base}/trips");

    diag_trips_config(call);
    diag_req_start(call, "GET", &url);

    let resp = client.get(&url).send().await.map_err(|e| {
        let msg = e.to_string();
        diag_req_failure(call, "GET", &url, &msg);
        ApiError::Network(msg)
    })?;

    let status = resp.status().as_u16();
    if !resp.status().is_success() {
        let message = resp.text().await.unwrap_or_default();
        diag_req_failure(
            call,
            "GET",
            &url,
            &format!("status={status} body={message}"),
        );
        return Err(ApiError::Server { status, message });
    }
    diag_req_end(call, "GET", &url, status);

    // Swagger currently models GET /trips as an inline object with
    // additionalProperties: array<tripResponse> (not a named TripsResponse).
    let raw: std::collections::HashMap<String, Vec<gen::TripResponse>> =
        resp.json().await.map_err(|e| {
            let msg = e.to_string();
            diag_req_failure(call, "GET", &url, &format!("decode={msg}"));
            ApiError::Decode(msg)
        })?;
    let trips = raw
        .get("trips")
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(map_trip)
        .collect();

    Ok(TripsResponse { trips })
}

pub async fn create_trip(name: &str, date_range: &str) -> Result<TripResponse, ApiError> {
    let call = "create_trip";
    let (client, base) = client()?;
    let url = format!("{base}/trips");

    diag_trips_config(call);
    diag_req_start(call, "POST", &url);

    let resp = client
        .post(&url)
        .json(&gen::CreateTripBody {
            name: Some(name.to_string()),
            date_range: Some(date_range.to_string()),
        })
        .send()
        .await
        .map_err(|e| {
            let msg = e.to_string();
            diag_req_failure(call, "POST", &url, &msg);
            ApiError::Network(msg)
        })?;

    let status = resp.status().as_u16();
    if !resp.status().is_success() {
        let message = resp.text().await.unwrap_or_default();
        diag_req_failure(
            call,
            "POST",
            &url,
            &format!("status={status} body={message}"),
        );
        return Err(ApiError::Server { status, message });
    }
    diag_req_end(call, "POST", &url, status);

    // Swagger currently omits a concrete 200 response schema for POST /trips.
    // Backend returns a trip-like object; we decode as TripResponse by contract.
    let raw: gen::TripResponse = resp.json().await.map_err(|e| {
        let msg = e.to_string();
        diag_req_failure(call, "POST", &url, &format!("decode={msg}"));
        ApiError::Decode(msg)
    })?;
    Ok(map_trip(raw))
}

pub async fn delete_trip(trip_id: &str) -> Result<(), ApiError> {
    let call = "delete_trip";
    let (client, base) = client()?;
    let encoded_trip_id = urlencoding::encode(trip_id);
    let url = format!("{base}/trips/{encoded_trip_id}");

    diag_trips_config(call);
    diag_req_start(call, "DELETE", &url);

    let resp = client.delete(&url).send().await.map_err(|e| {
        let msg = e.to_string();
        diag_req_failure(call, "DELETE", &url, &msg);
        ApiError::Network(msg)
    })?;

    let status = resp.status().as_u16();
    if !resp.status().is_success() {
        let message = resp.text().await.unwrap_or_default();
        diag_req_failure(
            call,
            "DELETE",
            &url,
            &format!("status={status} body={message}"),
        );
        return Err(ApiError::Server { status, message });
    }

    diag_req_end(call, "DELETE", &url, status);
    Ok(())
}

pub async fn get_trip_emails(trip_id: &str) -> Result<TripEmailsResponse, ApiError> {
    let call = "get_trip_emails";
    let (client, base) = client()?;
    let encoded_trip_id = urlencoding::encode(trip_id);
    let url = format!("{base}/trips/{encoded_trip_id}/emails");

    diag_trips_config(call);
    diag_req_start(call, "GET", &url);

    let resp = client.get(&url).send().await.map_err(|e| {
        let msg = e.to_string();
        diag_req_failure(call, "GET", &url, &msg);
        ApiError::Network(msg)
    })?;

    let status = resp.status().as_u16();
    if !resp.status().is_success() {
        let message = resp.text().await.unwrap_or_default();
        diag_req_failure(
            call,
            "GET",
            &url,
            &format!("status={status} body={message}"),
        );
        return Err(ApiError::Server { status, message });
    }
    diag_req_end(call, "GET", &url, status);

    let raw: gen::TripEmailsResponse = resp.json().await.map_err(|e| {
        let msg = e.to_string();
        diag_req_failure(call, "GET", &url, &format!("decode={msg}"));
        ApiError::Decode(msg)
    })?;
    let emails = raw
        .emails
        .unwrap_or_default()
        .into_iter()
        .map(map_trip_email_item)
        .collect();
    let summary = raw.summary.map(map_trip_summary);

    Ok(TripEmailsResponse {
        trip_id: raw.trip_id.unwrap_or_else(|| trip_id.to_string()),
        summary,
        emails,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infer_category_prefers_explicit_non_trip_tags_and_specific_keywords() {
        assert_eq!(
            infer_category(
                "Carnival Horizon Embarkation Boarding Pass - Port Canaveral",
                &[
                    "travel".to_string(),
                    "cruise".to_string(),
                    "trip:caribbean-cruise-2026".to_string(),
                ]
            ),
            Category::Cruise
        );
        assert_eq!(
            infer_category(
                "Car Rental Reservation Confirmed: Enterprise Miami Airport",
                &["travel".to_string(), "car_rental".to_string()]
            ),
            Category::CarRental
        );
        assert_eq!(
            infer_category(
                "Your Uber trip with Alex",
                &["travel".to_string(), "trip:san-diego".to_string()]
            ),
            Category::Transport
        );
        assert_eq!(
            infer_category(
                "Receipt from transit",
                &["travel".to_string(), "shuttle".to_string()]
            ),
            Category::Transport
        );
        // trip:caribbean-cruise-2026 must NOT misclassify a flight as a cruise
        assert_eq!(
            infer_category(
                "Flight Confirmation: DL-442 Boise to Orlando",
                &[
                    "travel".to_string(),
                    "trip:caribbean-cruise-2026".to_string()
                ]
            ),
            Category::Flight
        );
    }

    #[test]
    fn map_trip_email_item_honors_backend_category_before_subject_inference() {
        // Generic subject that infer_category would classify as Other (grey compass),
        // but backend provides category = "flight".
        let raw = gen::TripEmailItem {
            message_id: Some("<msg-1@southwest.com>".to_string()),
            thread_id: None,
            date: Some("2026-12-30T15:00:00Z".to_string()),
            from: Some("Southwest Airlines <no-reply@southwest.com>".to_string()),
            subject: Some("You're going to San Diego! (COU6MM)".to_string()),
            tags: Some(vec!["travel".to_string(), "trip:sd-2027".to_string()]),
            filename: None,
            category: Some("flight".to_string()),
            body_preview: Some("Confirmation #COU6MM".to_string()),
            event_date: Some("2027-03-17".to_string()),
            event_end_date: Some("2027-03-23".to_string()),
            event_time: Some("8:45 PM".to_string()),
            date_source: Some("extracted".to_string()),
            confirmation_code: Some("COU6MM".to_string()),
            travel_details: None,
        };

        let mapped = map_trip_email_item(raw);
        assert_eq!(mapped.category, Category::Flight);
        assert_eq!(mapped.sender, "Southwest Airlines");
        assert_eq!(mapped.event_date.as_deref(), Some("2027-03-17"));
        assert_eq!(mapped.event_end_date.as_deref(), Some("2027-03-23"));
        assert_eq!(mapped.event_time.as_deref(), Some("8:45 PM"));
        assert_eq!(mapped.date_source, "extracted");
        assert_eq!(mapped.confirmation_code.as_deref(), Some("COU6MM"));
    }

    #[test]
    fn map_trip_email_item_falls_back_to_category_hint_and_infer_category() {
        let raw = gen::TripEmailItem {
            message_id: Some("m2".to_string()),
            thread_id: None,
            date: Some("2026-12-30T15:00:00Z".to_string()),
            from: Some("Uber Receipts <noreply@uber.com>".to_string()),
            subject: Some("Your Tuesday evening trip".to_string()),
            tags: Some(vec![]),
            filename: None,
            category: Some("other".to_string()),
            body_preview: None,
            event_date: None,
            event_end_date: None,
            event_time: None,
            date_source: None,
            confirmation_code: None,
            travel_details: Some(gen::ExtractorTravelDetails {
                category_hint: Some("transport".to_string()),
                event_date: Some("2027-03-17".to_string()),
                event_end_date: None,
                event_time: Some("9:15 PM".to_string()),
                date_source: Some("extracted".to_string()),
                confirmation_code: None,
                title: Some("Uber · Airport Pickup".to_string()),
                subtitle: None,
                provider: Some("Uber".to_string()),
                location: None,
                travelers: None,
                flights: None,
                hotel: None,
                car_rental: None,
                cruise: None,
                activity: None,
                transport: Some(gen::ExtractorTransportDetails {
                    provider: Some("Uber".to_string()),
                    pickup_location: Some("SAN Airport".to_string()),
                    dropoff_location: Some("Disneyland Hotel".to_string()),
                    date: Some("2027-03-17".to_string()),
                    time: Some("9:15 PM".to_string()),
                    mode: Some("rideshare".to_string()),
                }),
            }),
        };

        let mapped = map_trip_email_item(raw);
        assert_eq!(mapped.category, Category::Transport);
        assert_eq!(mapped.event_date.as_deref(), Some("2027-03-17"));
        assert_eq!(mapped.date_source, "extracted");
        assert!(mapped
            .travel_details
            .as_ref()
            .and_then(|d| d.transport.as_ref())
            .is_some());
    }

    #[test]
    fn map_trip_preserves_new_summary_fields() {
        let raw = gen::TripResponse {
            id: Some("sd-2027".to_string()),
            name: Some("San Diego & Disneyland".to_string()),
            date_range: Some("".to_string()),
            email_count: Some(5),
            confirmed_count: Some(5),
            created_at: None,
            route: Some("BOI ⇄ SAN".to_string()),
            traveler_count: Some(6),
            categories: Some(vec!["flight".to_string(), "hotel".to_string(), "transport".to_string()]),
            start_date: Some("2027-03-17".to_string()),
            end_date: Some("2027-03-23".to_string()),
        };
        let mapped = map_trip(raw);
        assert_eq!(mapped.route.as_deref(), Some("BOI ⇄ SAN"));
        assert_eq!(mapped.traveler_count, 6);
        assert_eq!(
            mapped.categories,
            vec![Category::Flight, Category::Hotel, Category::Transport]
        );
        assert_eq!(mapped.start_date.as_deref(), Some("2027-03-17"));
        assert_eq!(mapped.end_date.as_deref(), Some("2027-03-23"));
    }
}
