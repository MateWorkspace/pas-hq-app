//! The currencies a product may be priced in.
//!
//! A curated list rather than every ISO 4217 entry: the pricing screen needs a
//! readable name and a symbol for each choice, and maintaining those for currencies
//! nobody trades is work with no user. The list covers the currencies a shop in this
//! region is likely to quote in, plus the major trade currencies.
//!
//! `minor_units` is the number of decimal places the currency uses in normal
//! circulation: 0 for rupiah, yen, won, dong, peso, and króna; 2 for the rest. It is
//! here for conversion rounding, not for display. Currencies with three minor units
//! are deliberately absent: the price field edits at most two decimals, and a
//! currency the field cannot represent honestly should not be offered.

/// One supported currency.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Currency {
    /// ISO 4217 code, uppercase.
    pub code: &'static str,
    /// "Country + unit", as the dropdown reads it.
    pub name: &'static str,
    /// The short symbol shown when the currency is collapsed. Shared `$` symbols are
    /// disambiguated (`US$`, `S$`) so a symbol alone still identifies the currency.
    pub symbol: &'static str,
    /// Decimal places in normal circulation.
    pub minor_units: u32,
}

/// Every currency the application accepts, alphabetically by code.
pub const CURRENCIES: &[Currency] = &[
    Currency {
        code: "AED",
        name: "United Arab Emirates dirham",
        symbol: "د.إ",
        minor_units: 2,
    },
    Currency {
        code: "ARS",
        name: "Argentine peso",
        symbol: "AR$",
        minor_units: 2,
    },
    Currency {
        code: "AUD",
        name: "Australian dollar",
        symbol: "A$",
        minor_units: 2,
    },
    Currency {
        code: "BDT",
        name: "Bangladeshi taka",
        symbol: "৳",
        minor_units: 2,
    },
    Currency {
        code: "BGN",
        name: "Bulgarian lev",
        symbol: "лв",
        minor_units: 2,
    },
    Currency {
        code: "BRL",
        name: "Brazilian real",
        symbol: "R$",
        minor_units: 2,
    },
    Currency {
        code: "CAD",
        name: "Canadian dollar",
        symbol: "C$",
        minor_units: 2,
    },
    Currency {
        code: "CHF",
        name: "Swiss franc",
        symbol: "CHF",
        minor_units: 2,
    },
    Currency {
        code: "CLP",
        name: "Chilean peso",
        symbol: "CLP$",
        minor_units: 0,
    },
    Currency {
        code: "CNY",
        name: "Chinese yuan",
        symbol: "CN¥",
        minor_units: 2,
    },
    Currency {
        code: "COP",
        name: "Colombian peso",
        symbol: "COL$",
        minor_units: 2,
    },
    Currency {
        code: "CZK",
        name: "Czech koruna",
        symbol: "Kč",
        minor_units: 2,
    },
    Currency {
        code: "DKK",
        name: "Danish krone",
        symbol: "kr",
        minor_units: 2,
    },
    Currency {
        code: "EGP",
        name: "Egyptian pound",
        symbol: "E£",
        minor_units: 2,
    },
    Currency {
        code: "EUR",
        name: "Euro",
        symbol: "€",
        minor_units: 2,
    },
    Currency {
        code: "GBP",
        name: "British pound",
        symbol: "£",
        minor_units: 2,
    },
    Currency {
        code: "GHS",
        name: "Ghanaian cedi",
        symbol: "₵",
        minor_units: 2,
    },
    Currency {
        code: "HKD",
        name: "Hong Kong dollar",
        symbol: "HK$",
        minor_units: 2,
    },
    Currency {
        code: "HUF",
        name: "Hungarian forint",
        symbol: "Ft",
        minor_units: 2,
    },
    Currency {
        code: "IDR",
        name: "Indonesian rupiah",
        symbol: "Rp",
        minor_units: 0,
    },
    Currency {
        code: "ILS",
        name: "Israeli new shekel",
        symbol: "₪",
        minor_units: 2,
    },
    Currency {
        code: "INR",
        name: "Indian rupee",
        symbol: "₹",
        minor_units: 2,
    },
    Currency {
        code: "ISK",
        name: "Icelandic króna",
        symbol: "kr",
        minor_units: 0,
    },
    Currency {
        code: "JPY",
        name: "Japanese yen",
        symbol: "¥",
        minor_units: 0,
    },
    Currency {
        code: "KES",
        name: "Kenyan shilling",
        symbol: "KSh",
        minor_units: 2,
    },
    Currency {
        code: "KRW",
        name: "South Korean won",
        symbol: "₩",
        minor_units: 0,
    },
    Currency {
        code: "LKR",
        name: "Sri Lankan rupee",
        symbol: "Rs",
        minor_units: 2,
    },
    Currency {
        code: "MAD",
        name: "Moroccan dirham",
        symbol: "MAD",
        minor_units: 2,
    },
    Currency {
        code: "MXN",
        name: "Mexican peso",
        symbol: "MX$",
        minor_units: 2,
    },
    Currency {
        code: "MYR",
        name: "Malaysian ringgit",
        symbol: "RM",
        minor_units: 2,
    },
    Currency {
        code: "NGN",
        name: "Nigerian naira",
        symbol: "₦",
        minor_units: 2,
    },
    Currency {
        code: "NOK",
        name: "Norwegian krone",
        symbol: "kr",
        minor_units: 2,
    },
    Currency {
        code: "NZD",
        name: "New Zealand dollar",
        symbol: "NZ$",
        minor_units: 2,
    },
    Currency {
        code: "PEN",
        name: "Peruvian sol",
        symbol: "S/",
        minor_units: 2,
    },
    Currency {
        code: "PHP",
        name: "Philippine peso",
        symbol: "₱",
        minor_units: 2,
    },
    Currency {
        code: "PKR",
        name: "Pakistani rupee",
        symbol: "₨",
        minor_units: 2,
    },
    Currency {
        code: "PLN",
        name: "Polish złoty",
        symbol: "zł",
        minor_units: 2,
    },
    Currency {
        code: "QAR",
        name: "Qatari riyal",
        symbol: "ر.ق",
        minor_units: 2,
    },
    Currency {
        code: "RON",
        name: "Romanian leu",
        symbol: "lei",
        minor_units: 2,
    },
    Currency {
        code: "RUB",
        name: "Russian ruble",
        symbol: "₽",
        minor_units: 2,
    },
    Currency {
        code: "SAR",
        name: "Saudi riyal",
        symbol: "﷼",
        minor_units: 2,
    },
    Currency {
        code: "SEK",
        name: "Swedish krona",
        symbol: "kr",
        minor_units: 2,
    },
    Currency {
        code: "SGD",
        name: "Singapore dollar",
        symbol: "S$",
        minor_units: 2,
    },
    Currency {
        code: "THB",
        name: "Thai baht",
        symbol: "฿",
        minor_units: 2,
    },
    Currency {
        code: "TRY",
        name: "Turkish lira",
        symbol: "₺",
        minor_units: 2,
    },
    Currency {
        code: "TWD",
        name: "New Taiwan dollar",
        symbol: "NT$",
        minor_units: 2,
    },
    Currency {
        code: "UAH",
        name: "Ukrainian hryvnia",
        symbol: "₴",
        minor_units: 2,
    },
    Currency {
        code: "USD",
        name: "United States dollar",
        symbol: "US$",
        minor_units: 2,
    },
    Currency {
        code: "UYU",
        name: "Uruguayan peso",
        symbol: "$U",
        minor_units: 2,
    },
    Currency {
        code: "VND",
        name: "Vietnamese dong",
        symbol: "₫",
        minor_units: 0,
    },
    Currency {
        code: "ZAR",
        name: "South African rand",
        symbol: "R",
        minor_units: 2,
    },
];

/// The supported currency for a code, already uppercase.
pub fn find(code: &str) -> Option<&'static Currency> {
    CURRENCIES.iter().find(|currency| currency.code == code)
}
