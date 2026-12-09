use serde::Deserialize;

/// Change a product's currency, converting every price it already has.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeProductCurrencyRequest {
    pub currency: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExchangeRateQuery {
    pub from: String,
    pub to: String,
}
