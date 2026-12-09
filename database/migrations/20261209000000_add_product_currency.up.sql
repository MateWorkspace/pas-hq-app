-- A product's prices are all in one currency.
--
-- The currency belongs to the product, not to the screen that happens to edit a
-- price: a product sold in rupiah is sold in rupiah at every site, and a free
-- currency field on the pricing page let two tabs disagree and a typo save an
-- amount nobody would look for again. Every seeded price is IDR, so the column
-- starts there and no existing row moves.
--
-- TEXT with a shape check rather than CHAR(3): CHAR blank-pads values and compares
-- them padded, which is a database quirk no caller here needs to know about. The
-- same three-letter uppercase shape is enforced by the application before a write.

BEGIN;

ALTER TABLE products ADD COLUMN currency TEXT NOT NULL DEFAULT 'IDR';

ALTER TABLE products
    ADD CONSTRAINT ck_products_currency CHECK (currency ~ '^[A-Z]{3}$');

COMMENT ON COLUMN products.currency IS
    'ISO 4217 code every price of this product uses. Locked once the product has prices: a price row carries no currency, so changing this would reinterpret the amount.';

COMMIT;
