-- Reverting the address column loses every address written since it shipped.

BEGIN;

ALTER TABLE locations DROP COLUMN address;

COMMIT;
