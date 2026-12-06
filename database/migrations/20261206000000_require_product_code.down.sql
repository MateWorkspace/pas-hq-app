-- Back to an optional code.

BEGIN;

ALTER TABLE products ALTER COLUMN code DROP NOT NULL;

COMMENT ON COLUMN products.code IS
    'Optional internal item code for operations: labels, the counter, imports. Unique across the catalog when set. sku_label, never a join key.';

COMMIT;
