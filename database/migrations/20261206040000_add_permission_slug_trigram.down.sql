-- Drop the permission slug trigram index.

BEGIN;

DROP INDEX IF EXISTS idx_permissions_slug_trgm;

COMMIT;
