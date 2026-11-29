BEGIN;

DELETE FROM role_permission
WHERE permission_id IN (SELECT id FROM permissions WHERE slug = 'user:reset_password');

DELETE FROM permissions WHERE slug = 'user:reset_password';

COMMIT;
