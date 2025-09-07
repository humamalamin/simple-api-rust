use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use sqlx::FromRow;
use validator::{Validate, ValidationError};

fn validate_name(name: &str) -> Result<(), ValidationError> {
    if name.trim().is_empty() {
        return Err(ValidationError::new("name_cannot_be_empty"));
    }

    if name.chars().all(|c|c.is_whitespace()) {
        return Err(ValidationError::new("name_cannot_be_only_whitespace"));
    }

    let invalid_chars = ['&', '*', '<', '>', '?', '|', '"', '`', '\'', ';'];
    if name.chars().any(|c| invalid_chars.contains(&c)) {
        return Err(ValidationError::new("name_contains_invalid_characterss"));
    }

    Ok(())
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Item {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateItemPayload {
    #[validate(length(min=1, max = 255, message = "Name must be between 1 and 255 characters"))]
    #[validate(custom = "validate_name")]
    pub name: String,

    #[validate(length(max = 1000, message = "Description must be less than 1000 characters"))]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateItemPayload {
    #[validate(length(min=1, max = 255, message = "Name must be between 1 and 255 characters"))]
    pub name: Option<String>,

    #[validate(length(max = 1000, message = "Description must be less than 1000 characters"))]
    pub description: Option<String>,
}