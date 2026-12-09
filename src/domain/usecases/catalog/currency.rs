use crate::domain::{
    contracts::utility::ExchangeRate,
    models::{AppContext, Currency, entity::Product},
};

use super::super::UsecaseFuture;

/// Currency reference data and conversion.
///
/// The list is static; the rate comes from an external provider behind a cache. A
/// caller that is about to change a product's currency uses the conversion usecase
/// below, not these pieces separately, so the rate and the rewrite stay together.
pub trait ManageCurrency: Send + Sync {
    fn list<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, Vec<Currency>>;

    fn rate<'a>(
        &'a self,
        context: &'a AppContext,
        request: ExchangeRateRequest,
    ) -> UsecaseFuture<'a, ExchangeRate>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExchangeRateRequest {
    pub from: String,
    pub to: String,
}

/// Change one product's currency, converting every price it already has.
pub trait ChangeProductCurrency: Send + Sync {
    fn change_currency<'a>(
        &'a self,
        context: &'a AppContext,
        input: ChangeCurrencyInput,
    ) -> UsecaseFuture<'a, CurrencyChange>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChangeCurrencyInput {
    pub product_id: i64,
    /// The target code; the implementation uppercases and validates it.
    pub currency: String,
}

/// The product after the change, plus what the conversion did.
#[derive(Clone, Debug)]
pub struct CurrencyChange {
    pub product: Product,
    /// `None` when there were no prices to convert (or the code was already set).
    pub conversion: Option<CurrencyConversion>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurrencyConversion {
    pub from: String,
    pub to: String,
    pub rate: bigdecimal::BigDecimal,
    pub date: chrono::NaiveDate,
    pub source: String,
    /// How many price rows were rewritten.
    pub prices: u64,
}
