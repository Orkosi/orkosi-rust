// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// The appointment book of a product: services, team, free times, appointments and clients
///
/// Reached with [`Client::bookings`].
#[derive(Clone, Copy, Debug)]
pub struct Bookings<'a> {
    pub(super) client: &'a Client,
}

impl Bookings<'_> {
    /// The services that can be booked
    ///
    /// `GET /bookings/services`
    ///
    /// Query: `product_id`
    pub fn list_booking_services(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/bookings/services", query, None)
    }

    /// The team members that can be given an appointment
    ///
    /// `GET /bookings/staff`
    ///
    /// Query: `product_id`
    pub fn list_booking_staff(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/bookings/staff", query, None)
    }

    /// The free times of a service, day by day
    ///
    /// `GET /bookings/availability`
    ///
    /// Query: `product_id`, `service_id`, `staff_id`, `from`, `days`
    pub fn get_booking_availability(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/bookings/availability", query, None)
    }

    /// The appointments, by start time
    ///
    /// `GET /bookings/appointments`
    ///
    /// Query: `product_id`, `from`, `to`, `status`, `staff_id`, `include_cancelled`, `limit`, `offset`
    pub fn list_booking_appointments(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/bookings/appointments", query, None)
    }

    /// Book a client into a free time
    ///
    /// `POST /bookings/appointments`
    ///
    /// Query: `product_id`
    pub fn create_booking_appointment(&self, body: &Value, query: &Value) -> Result<Value, Error> {
        Client::request(
            self.client,
            "POST",
            "/bookings/appointments",
            query,
            Some(body),
        )
    }

    /// One appointment, by its id or its reference code
    ///
    /// `GET /bookings/appointments/{id}`
    ///
    /// Query: `product_id`
    pub fn get_booking_appointment(&self, id: impl Display, query: &Value) -> Result<Value, Error> {
        let path = format!("/bookings/appointments/{}", encode(id));
        Client::request(self.client, "GET", &path, query, None)
    }

    /// Move an appointment, hand it to someone else, mark it or edit its note
    ///
    /// `PATCH /bookings/appointments/{id}`
    ///
    /// Query: `product_id`
    pub fn update_booking_appointment(
        &self,
        id: impl Display,
        body: &Value,
        query: &Value,
    ) -> Result<Value, Error> {
        let path = format!("/bookings/appointments/{}", encode(id));
        Client::request(self.client, "PATCH", &path, query, Some(body))
    }

    /// Cancel an appointment
    ///
    /// `POST /bookings/appointments/{id}/cancel`
    ///
    /// Query: `product_id`
    pub fn cancel_booking_appointment(
        &self,
        id: impl Display,
        body: &Value,
        query: &Value,
    ) -> Result<Value, Error> {
        let path = format!("/bookings/appointments/{}/cancel", encode(id));
        Client::request(self.client, "POST", &path, query, Some(body))
    }

    /// The clients of the business, by name
    ///
    /// `GET /bookings/clients`
    ///
    /// Query: `product_id`, `q`, `limit`, `offset`
    pub fn list_booking_clients(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/bookings/clients", query, None)
    }
}
