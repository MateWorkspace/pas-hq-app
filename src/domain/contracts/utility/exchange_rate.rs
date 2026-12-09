use bigdecimal::BigDecimal;
use chrono::NaiveDate;

use crate::domain::{models::AppContext, usecases::UsecaseFuture};

/// One reference exchange rate.
#[derive(Clone, Debug, PartialEq)]
pub struct ExchangeRate {
    pub from: String,
    pub to: String,
    pub rate: BigDecimal,
    /// The day the providers published the rate, not the day it was fetched.
    pub date: NaiveDate,
    /// Which provider answered, for the audit log.
    pub source: String,
}

/// Resolve how many `to` units one `from` unit buys.
///
/// Implementations try their providers in fallback order and must answer with a
/// positive rate or [`UsecaseError::ExchangeRateUnavailable`]. A cache belongs inside
/// the implementation: these are reference rates published about once a day, not
/// live quotes.
pub trait ExchangeRateProvider: Send + Sync {
    fn rate<'a>(
        &'a self,
        context: &'a AppContext,
        from: &'a str,
        to: &'a str,
    ) -> UsecaseFuture<'a, ExchangeRate>;
}
