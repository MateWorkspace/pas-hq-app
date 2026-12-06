-- Drop the trigram indexes.
--
-- The extension is left in place: other objects in the database may use it, and
-- dropping a shared extension to undo one migration is a larger act than this
-- down step should take.

BEGIN;

DROP INDEX IF EXISTS idx_products_model_trgm;
DROP INDEX IF EXISTS idx_products_brand_trgm;
DROP INDEX IF EXISTS idx_products_manufacturer_trgm;
DROP INDEX IF EXISTS idx_products_code_trgm;
DROP INDEX IF EXISTS idx_users_name_trgm;
DROP INDEX IF EXISTS idx_roles_name_trgm;
DROP INDEX IF EXISTS idx_permissions_name_trgm;
DROP INDEX IF EXISTS idx_locations_name_trgm;

COMMIT;
