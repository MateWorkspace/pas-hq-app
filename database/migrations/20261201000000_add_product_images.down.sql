BEGIN;

DROP TABLE product_sku_images;
DROP TABLE product_images;

DROP INDEX uq_products_barcode;
DROP INDEX uq_products_code;

ALTER TABLE products DROP COLUMN barcode;
ALTER TABLE products DROP COLUMN code;

COMMIT;
