use serde::Deserialize;

/// Change a product's currency, converting every price it already has.
#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeProductCurrencyRequest {
    pub currency: String,
}

#[derive(utoipa::IntoParams, utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ExchangeRateQuery {
    pub from: String,
    pub to: String,
}
