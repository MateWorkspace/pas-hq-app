-- The product item code becomes required.
--
-- It is the operational identifier: what goes on a shelf label, at the counter,
-- and into an import. A product without one could not be labelled, so the column
-- stops accepting NULL. Existing rows are given a generated code first, in the same
-- format the dashboard proposes (PAS- three digits, zero padded), skipping any value
-- already taken so the unique index still holds.

BEGIN;

-- Backfill only the rows that have none, in id order so the numbering is stable.
WITH numbered AS (
    SELECT
        id,
        ROW_NUMBER() OVER (ORDER BY id) AS n
    FROM products
    WHERE code IS NULL
)
UPDATE products AS p
SET code = 'PAS-' || LPAD((numbered.n + 999)::TEXT, 3, '0')
FROM numbered
WHERE p.id = numbered.id
  AND NOT EXISTS (
      SELECT 1 FROM products AS taken
      WHERE taken.code = 'PAS-' || LPAD((numbered.n + 999)::TEXT, 3, '0')
  );

ALTER TABLE products ALTER COLUMN code SET NOT NULL;

COMMENT ON COLUMN products.code IS
    'Internal item code for operations: labels, the counter, imports. Required and unique across the catalog. The dashboard proposes one on create; sku_label, never a join key.';

COMMIT;
