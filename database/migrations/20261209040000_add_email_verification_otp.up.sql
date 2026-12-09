ALTER TABLE base_auths
    ADD COLUMN email_otp_hash TEXT,
    ADD COLUMN email_otp_session_id TEXT,
    ADD COLUMN email_otp_expires_at TIMESTAMPTZ,
    ADD COLUMN email_otp_sent_at TIMESTAMPTZ,
    ADD COLUMN email_otp_attempts INTEGER NOT NULL DEFAULT 0;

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

COMMENT ON COLUMN base_auths.email_otp_hash IS
    'Keyed digest of the active email-verification code; never exposed by APIs.';
COMMENT ON COLUMN base_auths.email_otp_session_id IS
    'Verification session that the submitted code must name; replaced on every send.';
COMMENT ON COLUMN base_auths.email_otp_expires_at IS
    'Moment after which the active verification code is no longer accepted.';
COMMENT ON COLUMN base_auths.email_otp_sent_at IS
    'When the active code was issued; used to enforce the resend interval.';
COMMENT ON COLUMN base_auths.email_otp_attempts IS
    'Failed verification attempts for the active code; the challenge is discarded at the limit.';
