-- The extension stays: other objects in the database use it.

BEGIN;

DROP INDEX IF EXISTS idx_locations_address_trgm;

COMMIT;
