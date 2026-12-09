-- Reverting the currency column returns pricing to the currency chosen per screen.

BEGIN;

ALTER TABLE products DROP COLUMN currency;

COMMIT;
