-- The SKU code becomes optional again.

BEGIN;

ALTER TABLE product_skus ALTER COLUMN code DROP NOT NULL;

COMMENT ON COLUMN product_skus.code IS
    'Optional immutable business identifier; unique per product when set.';

COMMIT;
