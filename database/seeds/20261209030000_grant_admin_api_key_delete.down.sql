BEGIN;

DELETE FROM role_permission
WHERE role_id = (SELECT id FROM roles WHERE slug = 'admin')
  AND permission_id = (SELECT id FROM permissions WHERE slug = 'apikey:delete');

COMMIT;
