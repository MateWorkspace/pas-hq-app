-- A price belongs to a SKU and a scope; its currency belongs to the product.
--
-- Keeping a currency on every price row let one SKU hold amounts in several
-- currencies, which nothing in the app offered and no lookup wanted: a product is
-- sold in one currency, and the pricing screen now reads it from the product. The
-- column and its two uniqueness rules go, and the rules become the scope alone.
--
-- Every existing price is IDR, so dropping the column cannot collapse two rows into
-- one: the old unique keys differed only by currency, and only one currency is in
-- use. The new indexes are created after the drop, against the remaining columns.

BEGIN;

-- The column is dropped, not converted, so a row in any other currency would be
-- silently reinterpreted as the product's IDR default. Fail loudly instead.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM prices WHERE currency <> 'IDR') THEN
        RAISE EXCEPTION
            'prices contain a currency other than IDR; assign product currencies before dropping the column';
    END IF;
END $$;

DROP INDEX IF EXISTS uq_prices_global;
DROP INDEX IF EXISTS uq_prices_location;

ALTER TABLE prices DROP COLUMN currency;

CREATE UNIQUE INDEX uq_prices_global
    ON prices (sku_id) WHERE location_id IS NULL;

CREATE UNIQUE INDEX uq_prices_location
    ON prices (sku_id, location_id) WHERE location_id IS NOT NULL;

COMMENT ON TABLE prices IS
    'The price of a SKU. NULL location_id is the global price; a set location_id overrides it for that site. Lookups always fall back to the global row. The currency is the product''s, not the row''s. Deleting a location cascades its overrides. There is no price history; a price is overwritten in place.';

COMMIT;
