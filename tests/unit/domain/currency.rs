use std::collections::HashSet;

use pas_hq_app::domain::models::currency::{self, CURRENCIES};

#[test]
fn codes_are_unique_uppercase_iso_shapes() {
    let mut seen = HashSet::new();
    for currency in CURRENCIES {
        assert!(
            seen.insert(currency.code),
            "duplicate currency code {}",
            currency.code
        );
        assert_eq!(
            currency.code.len(),
            3,
            "{} is not three letters",
            currency.code
        );
        assert!(
            currency
                .code
                .chars()
                .all(|character| character.is_ascii_uppercase()),
            "{} is not uppercase",
            currency.code
        );
        assert!(!currency.name.is_empty(), "{} has no name", currency.code);
        assert!(
            !currency.symbol.is_empty(),
            "{} has no symbol",
            currency.code
        );
    }
}

#[test]
fn the_list_has_the_currencies_the_business_prices_in() {
    for code in [
        "IDR", "USD", "EUR", "SGD", "MYR", "JPY", "CNY", "GBP", "AUD",
    ] {
        assert!(currency::find(code).is_some(), "{code} is missing");
    }
}

#[test]
fn minor_units_stay_within_what_the_price_field_can_show() {
    for currency in CURRENCIES {
        assert!(
            currency.minor_units <= 2,
            "{} needs {} decimals, more than the price field edits",
            currency.code,
            currency.minor_units
        );
    }
    assert_eq!(
        currency::find("IDR").map(|currency| currency.minor_units),
        Some(0)
    );
    assert_eq!(
        currency::find("USD").map(|currency| currency.minor_units),
        Some(2)
    );
}

#[test]
fn lookup_is_case_sensitive_because_callers_uppercase_first() {
    assert!(currency::find("idr").is_none());
    assert!(currency::find("IDR").is_some());
    assert!(currency::find("").is_none());
}
