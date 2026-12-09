-- Reverting gives every price its own currency, backfilled as IDR.

BEGIN;

DROP INDEX IF EXISTS uq_prices_global;
DROP INDEX IF EXISTS uq_prices_location;

ALTER TABLE prices ADD COLUMN currency TEXT NOT NULL DEFAULT 'IDR';
ALTER TABLE prices ALTER COLUMN currency DROP DEFAULT;

CREATE UNIQUE INDEX uq_prices_global
    ON prices (sku_id, currency) WHERE location_id IS NULL;

CREATE UNIQUE INDEX uq_prices_location
    ON prices (sku_id, currency, location_id) WHERE location_id IS NOT NULL;

COMMIT;
