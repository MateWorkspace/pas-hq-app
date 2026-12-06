-- Trigram indexes for the substring searches.
--
-- Every list filter is an `ILIKE '%term%'`, which no B-tree index can serve: the
-- pattern has no stable prefix, so the planner would read the whole table. A GIN
-- index over trigrams is the one that can answer "contains this text" without one,
-- and it needs the `pg_trgm` extension.
--
-- Indexed are exactly the columns the repositories search, no more: a GIN trigram
-- index is not free on write, and an unsearched column would tax every insert for
-- nothing. Each name matches the query helper that uses it.
--
-- `IF NOT EXISTS` lets this re-run against a database where the extension was
-- created by hand, which is common when someone has been benchmarking.

BEGIN;

CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- products: name_contains matches all four, brand_contains matches brand alone.
CREATE INDEX IF NOT EXISTS idx_products_model_trgm
    ON products USING GIN (model gin_trgm_ops);
CREATE INDEX IF NOT EXISTS idx_products_brand_trgm
    ON products USING GIN (brand gin_trgm_ops);
CREATE INDEX IF NOT EXISTS idx_products_manufacturer_trgm
    ON products USING GIN (manufacturer gin_trgm_ops);
CREATE INDEX IF NOT EXISTS idx_products_code_trgm
    ON products USING GIN (code gin_trgm_ops);

-- users, roles, permissions, and locations each filter on their name.
CREATE INDEX IF NOT EXISTS idx_users_name_trgm
    ON users USING GIN (name gin_trgm_ops);
CREATE INDEX IF NOT EXISTS idx_roles_name_trgm
    ON roles USING GIN (name gin_trgm_ops);
CREATE INDEX IF NOT EXISTS idx_permissions_name_trgm
    ON permissions USING GIN (name gin_trgm_ops);
CREATE INDEX IF NOT EXISTS idx_locations_name_trgm
    ON locations USING GIN (name gin_trgm_ops);

COMMIT;
