-- The currency column's original note described a lock that no longer exists.
--
-- A comment-only migration: the behaviour lives in the currency usecase, but a
-- schema reader should not be told the field is read-only once priced now that
-- Pricing converts the amounts instead. Kept as its own migration because the
-- earlier files have already run and SQLx checks their checksums.

BEGIN;

COMMENT ON COLUMN products.currency IS
    'ISO 4217 code every price of this product uses. Changed on Pricing, which converts existing amounts at a daily reference rate.';

COMMIT;
