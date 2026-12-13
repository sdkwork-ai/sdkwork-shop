use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Subject and entity ids are snowflake numeric strings (or the tenant
/// sentinel `0` for organization), matching the commerce_shop TEXT
/// columns they are read from — never UUID-typed values that cannot
/// represent real IAM subject ids.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShopProfile {
    pub id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub name: String,
    pub slug: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShopSummary {
    pub id: String,
    pub name: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateShopCommand {
    pub tenant_id: String,
    pub organization_id: String,
    pub user_id: String,
    pub name: String,
    pub slug: String,
}
