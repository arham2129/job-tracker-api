use serde::{Deserialize, Serialize};

use crate::error::ApiError;

pub const STATUSES: [&str; 4] = ["applied", "interview", "offer", "rejected"];

#[derive(Serialize, sqlx::FromRow)]
pub struct Application {
    pub id: i64,
    pub company: String,
    pub role: String,
    pub status: String,
}

#[derive(Deserialize)]
pub struct NewApplication {
    pub company: String,
    pub role: String,
    pub status: Option<String>,
}

impl NewApplication {
    /// Trims the text fields, fills in the default status and rejects bad input.
    pub fn validate(self) -> Result<(String, String, String), ApiError> {
        let company = self.company.trim().to_string();
        let role = self.role.trim().to_string();
        let status = self.status.unwrap_or_else(|| "applied".into());

        if company.is_empty() || role.is_empty() {
            return Err(ApiError::Invalid("company and role are required"));
        }
        if !STATUSES.contains(&status.as_str()) {
            return Err(ApiError::Invalid(
                "status must be applied, interview, offer or rejected",
            ));
        }
        Ok((company, role, status))
    }
}

#[derive(Deserialize)]
pub struct Filter {
    pub after_id: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<String>,
}
