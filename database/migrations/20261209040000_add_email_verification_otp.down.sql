ALTER TABLE base_auths
    DROP CONSTRAINT IF EXISTS ck_base_auths_email_otp_attempts,
    DROP CONSTRAINT IF EXISTS ck_base_auths_email_otp_fields,
    DROP COLUMN IF EXISTS email_otp_attempts,
    DROP COLUMN IF EXISTS email_otp_sent_at,
    DROP COLUMN IF EXISTS email_otp_expires_at,
    DROP COLUMN IF EXISTS email_otp_session_id,
    DROP COLUMN IF EXISTS email_otp_hash;
