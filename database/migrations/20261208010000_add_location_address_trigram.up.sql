-- The site search covers the address as well as the name.
--
-- The list's one search box matches `name` or `address`, so the address needs the
-- same trigram index the name already has: `ILIKE '%term%'` has no stable prefix for
-- a B-tree, and a GIN index over trigrams is what answers "contains this text"
-- without a table scan. Without it, searching a street name reads every location.
--
-- `IF NOT EXISTS` keeps this re-runnable against a database where the index was
-- created by hand.

BEGIN;

CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE INDEX IF NOT EXISTS idx_locations_address_trgm
    ON locations USING GIN (address gin_trgm_ops);

COMMIT;
