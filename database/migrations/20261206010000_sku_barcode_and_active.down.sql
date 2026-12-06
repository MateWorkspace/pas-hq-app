-- Restore the product barcode and drop the SKU columns.
--
-- The values are not restored: the forward migration dropped them deliberately, so
-- the column comes back empty.

BEGIN;

ALTER TABLE products ADD COLUMN barcode TEXT;
CREATE UNIQUE INDEX uq_products_barcode ON products (barcode);

DROP INDEX IF EXISTS uq_product_skus_product_id_barcode;
ALTER TABLE product_skus DROP COLUMN barcode;
ALTER TABLE product_skus DROP COLUMN is_active;

COMMIT;
