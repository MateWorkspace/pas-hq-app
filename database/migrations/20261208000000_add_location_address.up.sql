-- A site's postal address, as text.
--
-- The coordinates say where a building is; the address says what to write on a
-- delivery, and the two are edited independently: a pin dropped on the map can sit
-- exactly right while the address is corrected by hand, and reverse-geocoding an
-- address never overwrites a coordinate the owner moved.
--
-- One free-text column rather than street/city/province/postcode parts. The
-- address formats of the region this ships in do not decompose cleanly, nothing
-- reads the parts, and the only consumer is a label. An empty string is the
-- "not written down yet" state, matching `description`.

BEGIN;

ALTER TABLE locations ADD COLUMN address TEXT NOT NULL DEFAULT '';

COMMENT ON COLUMN locations.address IS
    'Postal address as one line or a short block, for labels and deliveries. Free text: no part is queried, so it is not decomposed. Independent of the coordinates.';

COMMIT;
