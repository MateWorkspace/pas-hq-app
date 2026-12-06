-- SKU-level barcode, and an active flag per combination.
--
-- A barcode belongs to the thing on the shelf, which is the SKU, not the product:
-- two sizes of one model carry different printed codes. The product column is
-- dropped rather than migrated — nothing reads it yet (this is development data),
-- and keeping a second barcode on the product would invite the same value being
-- entered in two places.
--
-- `is_active` exists because a generated combination is not automatically sold: a
-- design produces every permutation, and some are never stocked. Inactive SKUs keep
-- their prices and stock; they are hidden from the top of the list rather than
-- deleted, so a combination can be switched back on without being rebuilt.

BEGIN;

ALTER TABLE product_skus ADD COLUMN barcode TEXT;
ALTER TABLE product_skus ADD COLUMN is_active BOOLEAN NOT NULL DEFAULT TRUE;

-- The same scope `code` already uses: unique within a product, so two models may
-- legitimately print the same supplier barcode.
CREATE UNIQUE INDEX uq_product_skus_product_id_barcode
    ON product_skus (product_id, barcode);

COMMENT ON COLUMN product_skus.barcode IS
    'Printed EAN/UPC for this combination. Unique within the product. Separate from `code`, which is the internal item code.';
COMMENT ON COLUMN product_skus.is_active IS
    'Whether this combination is currently sold. Generated combinations default to true; deactivating keeps prices and stock.';

ALTER TABLE products DROP COLUMN barcode;

COMMIT;
