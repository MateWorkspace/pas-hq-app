use std::sync::Arc;

use crate::{
    application::shared::permissions::PRICE_SET,
    domain::{
        contracts::{
            repository::{price::PriceRepository, product::ProductRepository},
            utility::{ExchangeRateProvider, Logger, Transactor},
        },
        models::{
            AppContext, Currency, RepositoryError, UsecaseError, ValidatorError, currency,
            logger::Meta,
        },
        usecases::{
            UsecaseFuture,
            catalog::currency::{
                ChangeCurrencyInput, ChangeProductCurrency, CurrencyChange, CurrencyConversion,
                ExchangeRateRequest, ManageCurrency,
            },
            shared::PermissionGuard,
        },
    },
    infrastructure::utility::transactor::PgTransactor,
};

/// Static currency reference data and the provider-backed rate.
pub struct CurrencyManagement {
    rates: Arc<dyn ExchangeRateProvider>,
    logger: Arc<dyn Logger>,
}

impl CurrencyManagement {
    pub fn new(rates: Arc<dyn ExchangeRateProvider>, logger: Arc<dyn Logger>) -> Self {
        Self { rates, logger }
    }
}

impl ManageCurrency for CurrencyManagement {
    fn list<'a>(&'a self, _context: &'a AppContext) -> UsecaseFuture<'a, Vec<Currency>> {
        Box::pin(async move { Ok(currency::CURRENCIES.to_vec()) })
    }

    fn rate<'a>(
        &'a self,
        context: &'a AppContext,
        request: ExchangeRateRequest,
    ) -> UsecaseFuture<'a, crate::domain::contracts::utility::ExchangeRate> {
        Box::pin(async move {
            let from = request.from.trim().to_uppercase();
            let to = request.to.trim().to_uppercase();
            for code in [&from, &to] {
                if currency::find(code).is_none() {
                    return Err(UsecaseError::Validation(
                        ValidatorError::ProductCurrencyInvalid,
                    ));
                }
            }

            self.rates
                .rate(context, &from, &to)
                .await
                .inspect_err(|error| {
                    let meta = Meta::from([
                        ("from".into(), from.clone().into()),
                        ("to".into(), to.clone().into()),
                        ("error_code".into(), error.code().into()),
                    ]);
                    self.logger.error(
                        context,
                        "application/catalog/currency/rate",
                        "rate unavailable",
                        Some(&meta),
                    );
                })
        })
    }
}

/// Change a product's currency, converting every amount it already carries.
pub struct ProductCurrencyConversion {
    products: Arc<dyn ProductRepository>,
    prices: Arc<dyn PriceRepository>,
    rates: Arc<dyn ExchangeRateProvider>,
    transactor: Arc<PgTransactor>,
    permission_guard: Arc<dyn PermissionGuard>,
    logger: Arc<dyn Logger>,
}

impl ProductCurrencyConversion {
    pub fn new(
        products: Arc<dyn ProductRepository>,
        prices: Arc<dyn PriceRepository>,
        rates: Arc<dyn ExchangeRateProvider>,
        transactor: Arc<PgTransactor>,
        permission_guard: Arc<dyn PermissionGuard>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            products,
            prices,
            rates,
            transactor,
            permission_guard,
            logger,
        }
    }

    fn log_repository_error(&self, context: &AppContext, tag: &str, error: &RepositoryError) {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        self.logger
            .error(context, tag, &error.to_string(), Some(&meta));
    }
}

impl ChangeProductCurrency for ProductCurrencyConversion {
    fn change_currency<'a>(
        &'a self,
        context: &'a AppContext,
        input: ChangeCurrencyInput,
    ) -> UsecaseFuture<'a, CurrencyChange> {
        Box::pin(async move {
            self.permission_guard.require(context, &[PRICE_SET]).await?;

            let tag = "application/catalog/currency/change";
            let target = input.currency.trim().to_uppercase();
            let Some(target_currency) = currency::find(&target) else {
                return Err(UsecaseError::Validation(
                    ValidatorError::ProductCurrencyInvalid,
                ));
            };

            let product = match self
                .products
                .find_by_id(context, None, input.product_id)
                .await
            {
                Ok(Some(product)) => product,
                Ok(None) => {
                    return Err(UsecaseError::Repository(RepositoryError::ProductNotFound));
                }
                Err(error) => {
                    self.log_repository_error(context, tag, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            if product.currency == target {
                return Ok(CurrencyChange {
                    product,
                    conversion: None,
                });
            }

            // An unpriced product has nothing to convert; the rate is not needed.
            if !product.has_prices {
                let from = product.currency.clone();
                let product = self
                    .products
                    .set_currency(
                        context,
                        None,
                        input.product_id,
                        target.clone(),
                        context.actor_id(),
                    )
                    .await
                    .map_err(|error| {
                        self.log_repository_error(context, tag, &error);
                        UsecaseError::Repository(error)
                    })?;
                let meta = Meta::from([
                    ("product_id".into(), input.product_id.into()),
                    ("from".into(), from.into()),
                    ("to".into(), target.into()),
                ]);
                self.logger
                    .info(context, tag, "product currency changed", Some(&meta));
                return Ok(CurrencyChange {
                    product,
                    conversion: None,
                });
            }

            let rate = self
                .rates
                .rate(context, &product.currency, &target)
                .await
                .inspect_err(|error| {
                    let meta = Meta::from([
                        ("product_id".into(), input.product_id.into()),
                        ("error_code".into(), error.code().into()),
                    ]);
                    self.logger
                        .error(context, tag, "currency conversion refused", Some(&meta));
                })?;

            let from = product.currency.clone();
            let scale = target_currency.minor_units as i32;
            let products = Arc::clone(&self.products);
            let prices = Arc::clone(&self.prices);
            let scoped = context.clone();
            let actor = context.actor_id();
            let product_id = input.product_id;
            let target_for_tx = target.clone();
            let rate_for_tx = rate.rate.clone();
            let rate_source = rate.source.clone();
            let rate_date = rate.date;

            let result = self
                .transactor
                .with_tx(move |executor| {
                    let products = Arc::clone(&products);
                    let prices = Arc::clone(&prices);
                    let scoped = scoped.clone();
                    let from = from.clone();
                    let target = target_for_tx.clone();
                    let rate_source = rate_source.clone();
                    let rate_for_tx = rate_for_tx.clone();

                    Box::pin(async move {
                        let converted = prices
                            .convert_for_product(
                                &scoped,
                                Some(executor),
                                product_id,
                                rate_for_tx.clone(),
                                scale,
                                actor,
                            )
                            .await
                            .map_err(UsecaseError::Repository)?;

                        let product = products
                            .set_currency(
                                &scoped,
                                Some(executor),
                                product_id,
                                target.clone(),
                                actor,
                            )
                            .await
                            .map_err(UsecaseError::Repository)?;

                        Ok::<CurrencyChange, UsecaseError>(CurrencyChange {
                            product,
                            conversion: Some(CurrencyConversion {
                                from,
                                to: target,
                                rate: rate_for_tx,
                                date: rate_date,
                                source: rate_source,
                                prices: converted,
                            }),
                        })
                    })
                })
                .await?;

            if let Some(conversion) = &result.conversion {
                let meta = Meta::from([
                    ("product_id".into(), product_id.into()),
                    ("from".into(), conversion.from.clone().into()),
                    ("to".into(), conversion.to.clone().into()),
                    ("rate".into(), conversion.rate.to_string().into()),
                    ("date".into(), conversion.date.to_string().into()),
                    ("source".into(), conversion.source.clone().into()),
                    ("prices".into(), (conversion.prices as i64).into()),
                ]);
                self.logger
                    .info(context, tag, "product currency converted", Some(&meta));
            }

            Ok(result)
        })
    }
}
