ALTER TABLE base_auths
    ADD COLUMN email_otp_hash TEXT,
    ADD COLUMN email_otp_session_id TEXT,
    ADD COLUMN email_otp_expires_at TIMESTAMPTZ,
    ADD COLUMN email_otp_sent_at TIMESTAMPTZ,
    ADD COLUMN email_otp_attempts INTEGER NOT NULL DEFAULT 0;

UPDATE base_auths AS b
SET
    email_otp_hash = e.otp_hash,
    email_otp_session_id = e.session_id,
    email_otp_expires_at = e.expires_at,
    email_otp_sent_at = e.sent_at,
    email_otp_attempts = e.attempts
FROM email_verifications AS e
WHERE e.user_id = b.user_id;

ALTER TABLE base_auths
    ADD CONSTRAINT ck_base_auths_email_otp_fields
        CHECK (
            (email_otp_hash IS NULL
                AND email_otp_session_id IS NULL
                AND email_otp_expires_at IS NULL
                AND email_otp_sent_at IS NULL)
            OR
            (email_otp_hash IS NOT NULL
                AND email_otp_session_id IS NOT NULL
                AND email_otp_expires_at IS NOT NULL
                AND email_otp_sent_at IS NOT NULL)
        ),
    ADD CONSTRAINT ck_base_auths_email_otp_attempts
        CHECK (email_otp_attempts >= 0);

DROP TABLE IF EXISTS email_verifications;
