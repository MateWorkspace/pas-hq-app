-- The SKU code becomes required.
--
-- It is generated from the product's code as `{product.code}-NN`, so every
-- combination has one the moment it exists; there is no state where a SKU is real
-- and unlabelled. The barcode stays optional: not every combination is printed.
--
-- Existing rows are numbered in id order under their product's prefix, skipping any
-- suffix already taken so the per-product unique index still holds.

BEGIN;

WITH numbered AS (
    SELECT
        id,
        product_id,
        ROW_NUMBER() OVER (PARTITION BY product_id ORDER BY id) AS n
    FROM product_skus
    WHERE code IS NULL
),
named AS (
    SELECT
        numbered.id,
        COALESCE(p.code, 'P' || numbered.product_id)
            || '-' || LPAD(numbered.n::TEXT, 2, '0') AS generated
    FROM numbered
    JOIN products AS p ON p.id = numbered.product_id
)
UPDATE product_skus AS s
SET code = named.generated
FROM named
WHERE s.id = named.id
  AND NOT EXISTS (
      SELECT 1 FROM product_skus AS taken
      WHERE taken.product_id = s.product_id
        AND taken.code = named.generated
  );

ALTER TABLE product_skus ALTER COLUMN code SET NOT NULL;

COMMENT ON COLUMN product_skus.code IS
    'Internal item code, generated as {product.code}-NN. Required and unique per product.';

COMMIT;
