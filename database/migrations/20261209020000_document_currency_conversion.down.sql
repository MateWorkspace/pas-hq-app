-- Restore the note that described the field as locked once priced.

BEGIN;

COMMENT ON COLUMN products.currency IS
    'ISO 4217 code every price of this product uses. Locked once the product has prices: a price row carries no currency, so changing this would reinterpret the amount.';

COMMIT;
