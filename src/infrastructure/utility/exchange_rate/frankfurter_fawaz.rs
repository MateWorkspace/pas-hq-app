use std::{str::FromStr, sync::Arc, time::Duration};

use bigdecimal::{BigDecimal, Signed, Zero};
use chrono::{NaiveDate, Utc};
use moka::sync::Cache;
use reqwest::Client;
use serde_json::Value;

use crate::domain::{
    contracts::utility::{ExchangeRate, ExchangeRateProvider, Logger},
    models::{AppContext, UsecaseError, logger::Meta},
    usecases::UsecaseFuture,
};

/// How long a fetched rate is reused.
///
/// These are daily reference rates, so asking again on every conversion would be
/// traffic without information. Twelve hours means a change is picked up on the same
/// or the next working day without a restart.
const CACHE_TTL: Duration = Duration::from_secs(12 * 60 * 60);
const CACHE_MAX: u64 = 256;
/// A provider that has not answered in this long is treated as down.
const TIMEOUT: Duration = Duration::from_secs(4);

const FRANKFURTER: &str = "https://api.frankfurter.dev/v2/rate";
const FAWAZ_CDN: &str =
    "https://cdn.jsdelivr.net/npm/@fawazahmed0/currency-api@latest/v1/currencies";
const FAWAZ_MIRROR: &str = "https://latest.currency-api.pages.dev/v1/currencies";

/// Reference rates from two public, keyless providers.
///
/// Frankfurter is asked first because it publishes a documented versioned API and
/// central-bank data. fawazahmed0/exchange-api is the fallback: a community dataset
/// on a CDN, mirrored on a second host. Both are daily reference values; neither is a
/// tradable quote, which is why the caller warns before overwriting prices.
pub struct HttpExchangeRateProvider {
    client: Client,
    cache: Cache<(String, String), ExchangeRate>,
    logger: Arc<dyn Logger>,
}

impl HttpExchangeRateProvider {
    pub fn new(logger: Arc<dyn Logger>) -> Self {
        let client = Client::builder()
            .timeout(TIMEOUT)
            .user_agent(concat!("PAS-HQ/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("the exchange-rate HTTP client is valid");
        let cache = Cache::builder()
            .max_capacity(CACHE_MAX)
            .time_to_live(CACHE_TTL)
            .build();
        Self {
            client,
            cache,
            logger,
        }
    }

    async fn frankfurter(&self, from: &str, to: &str) -> Result<ExchangeRate, String> {
        let url = format!("{FRANKFURTER}/{from}/{to}");
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|error| error.to_string())?;
        if !response.status().is_success() {
            return Err(format!("frankfurter answered {}", response.status()));
        }
        let body: Value = response.json().await.map_err(|error| error.to_string())?;
        let rate = body
            .get("rate")
            .and_then(Value::as_number)
            .ok_or_else(|| "frankfurter response has no rate".to_owned())?;
        let date = body
            .get("date")
            .and_then(Value::as_str)
            .and_then(parse_date)
            .unwrap_or_else(today);
        build(from, to, &rate.to_string(), date, "frankfurter")
    }

    async fn fawaz(&self, base: &str, from: &str, to: &str) -> Result<ExchangeRate, String> {
        let url = format!("{base}/{}.json", from.to_lowercase());
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|error| error.to_string())?;
        if !response.status().is_success() {
            return Err(format!("fawazahmed0 answered {}", response.status()));
        }
        let body: Value = response.json().await.map_err(|error| error.to_string())?;
        let rate = body
            .get(from.to_lowercase())
            .and_then(|rates| rates.get(to.to_lowercase()))
            .and_then(Value::as_number)
            .ok_or_else(|| "fawazahmed0 response has no rate".to_owned())?;
        let date = body
            .get("date")
            .and_then(Value::as_str)
            .and_then(parse_date)
            .unwrap_or_else(today);
        build(from, to, &rate.to_string(), date, "fawazahmed0")
    }

    fn warn(&self, context: &AppContext, provider: &str, reason: &str) {
        let meta = Meta::from([
            ("provider".into(), provider.into()),
            (
                "reason".into(),
                reason.chars().take(160).collect::<String>().into(),
            ),
        ]);
        self.logger.warn(
            context,
            "infrastructure/exchange_rate",
            "a currency provider did not answer",
            Some(&meta),
        );
    }
}

impl ExchangeRateProvider for HttpExchangeRateProvider {
    fn rate<'a>(
        &'a self,
        context: &'a AppContext,
        from: &'a str,
        to: &'a str,
    ) -> UsecaseFuture<'a, ExchangeRate> {
        Box::pin(async move {
            let from = from.trim().to_uppercase();
            let to = to.trim().to_uppercase();
            if from == to {
                return Ok(ExchangeRate {
                    from,
                    to: to.clone(),
                    rate: BigDecimal::from(1),
                    date: today(),
                    source: "identity".to_owned(),
                });
            }

            let key = (from.clone(), to.clone());
            if let Some(cached) = self.cache.get(&key) {
                return Ok(cached);
            }

            match self.frankfurter(&from, &to).await {
                Ok(rate) => {
                    self.cache.insert(key, rate.clone());
                    return Ok(rate);
                }
                Err(reason) => self.warn(context, "frankfurter", &reason),
            }

            if let Ok(rate) = self.fawaz(FAWAZ_CDN, &from, &to).await {
                self.cache.insert(key, rate.clone());
                return Ok(rate);
            }
            if let Ok(rate) = self.fawaz(FAWAZ_MIRROR, &from, &to).await {
                self.cache.insert(key, rate.clone());
                return Ok(rate);
            }

            Err(UsecaseError::ExchangeRateUnavailable { from, to })
        })
    }
}

fn build(
    from: &str,
    to: &str,
    rate: &str,
    date: NaiveDate,
    source: &str,
) -> Result<ExchangeRate, String> {
    let rate = BigDecimal::from_str(rate).map_err(|_| "provider returned an unreadable rate")?;
    if rate.is_negative() || rate.is_zero() {
        return Err("provider returned a non-positive rate".to_owned());
    }
    Ok(ExchangeRate {
        from: from.to_owned(),
        to: to.to_owned(),
        rate,
        date,
        source: source.to_owned(),
    })
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()
}

fn today() -> NaiveDate {
    Utc::now().date_naive()
}
