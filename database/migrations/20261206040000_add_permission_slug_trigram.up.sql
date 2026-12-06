-- Trigram index for the permission slug, which the search now matches too.
--
-- The permission filter is one box read against `name` and `slug`, so the slug
-- needs the same GIN trigram index the name already has. Without it half of every
-- search would still read the table.
--
-- Separate from the previous migration because that one is already applied, and an
-- applied migration is never edited.

BEGIN;

CREATE INDEX IF NOT EXISTS idx_permissions_slug_trgm
    ON permissions USING GIN (slug gin_trgm_ops);

COMMIT;
