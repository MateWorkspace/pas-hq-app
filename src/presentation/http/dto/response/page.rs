use serde::Serialize;

use crate::domain::usecases::Page;

#[derive(utoipa::ToSchema, Clone, Copy, Debug, Serialize)]
pub struct PageResponse {
    pub limit: u32,
    pub offset: u32,
    /// How many rows the filter matches, so a client can size its paginator.
    pub total: u64,
}

impl PageResponse {
    /// Pair the requested page with the total reported by the repository.
    ///
    /// The total is passed by value rather than read from the slice so the caller
    /// can still consume the items while building the response body.
    pub fn new(page: Page, total: u64) -> Self {
        Self {
            limit: page.limit,
            offset: page.offset,
            total,
        }
    }
}
