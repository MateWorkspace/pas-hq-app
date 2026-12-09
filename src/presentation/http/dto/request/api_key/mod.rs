use serde::Deserialize;

use crate::{
    domain::usecases::{
        access::api_key::{CreateApiKey, ListApiKeys},
        profile::api_key::CreateOwnApiKey,
    },
    presentation::http::dto::request::page::page_from,
};

/// The administrator list's paging plus its one search term.
///
/// Limits are declared flat here rather than flattened from `PageQuery`: the query
/// extractor uses `serde_urlencoded`, which cannot deserialize flattened structs.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListApiKeysQuery {
    #[serde(default)]
    pub limit: u32,
    #[serde(default)]
    pub offset: u32,
    pub name_contains: Option<String>,
}

impl ListApiKeysQuery {
    pub(crate) fn into_list(self) -> ListApiKeys {
        ListApiKeys {
            name_contains: self
                .name_contains
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty()),
            page: page_from(self.limit, self.offset),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateOwnApiKeyRequest {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

impl From<CreateOwnApiKeyRequest> for CreateOwnApiKey {
    fn from(value: CreateOwnApiKeyRequest) -> Self {
        Self {
            name: value.name,
            description: value.description,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateApiKeyRequest {
    pub user_id: i64,
    pub name: String,
    #[serde(default)]
    pub description: String,
}

impl From<CreateApiKeyRequest> for CreateApiKey {
    fn from(value: CreateApiKeyRequest) -> Self {
        Self {
            user_id: value.user_id,
            name: value.name,
            description: value.description,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetActiveRequest {
    pub is_active: bool,
}
