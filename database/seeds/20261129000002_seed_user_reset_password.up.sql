BEGIN;

INSERT INTO permissions (slug, name, description)
VALUES ('user:reset_password', 'Reset user passwords', 'Replace a user password without the current password.');

INSERT INTO role_permission (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.slug = 'super' AND p.slug = 'user:reset_password';

COMMIT;
