-- The Administration API keys screen includes deletion.
--
-- The original role seed withheld apikey:delete from admin as a deliberate
-- guard against destroying credentials. The screen now offers that action, so
-- the role receives the same delete grant as the other API-key operations while
-- role deletion remains super-only.

BEGIN;

INSERT INTO role_permission (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.slug = 'admin'
  AND p.slug = 'apikey:delete';

COMMIT;
