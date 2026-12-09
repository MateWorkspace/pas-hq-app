use hmac::{Hmac, Mac};
use sha2::Sha256;
use uuid::Uuid;

use crate::domain::{
    contracts::utility::otp::{GeneratedOtp, Otp},
    models::EmailVerificationError,
};

/// Number of decimal digits in a verification code.
const OTP_DIGITS: u32 = 6;
const OTP_MODULUS: u32 = 1_000_000;

/// Six-digit codes hashed with HMAC-SHA256 under a server-side secret.
///
/// A bare SHA-256 digest of a six-digit value is reversible by enumeration; the
/// keyed digest means a leaked database alone does not reveal the code.
pub struct HmacSha256Otp {
    secret: Vec<u8>,
}

impl HmacSha256Otp {
    pub fn new(secret: impl Into<String>) -> Self {
        Self {
            secret: secret.into().into_bytes(),
        }
    }
}

impl Otp for HmacSha256Otp {
    fn generate(&self) -> Result<GeneratedOtp, EmailVerificationError> {
        let mut bytes = [0_u8; 4];
        getrandom::fill(&mut bytes).map_err(|_| EmailVerificationError::GenerationFailed)?;
        let value = u32::from_be_bytes(bytes) % OTP_MODULUS;
        let code = format!("{value:0width$}", width = OTP_DIGITS as usize);
        let hash = self.hash(&code)?;
        let session_id = Uuid::new_v4().to_string();

        Ok(GeneratedOtp {
            code,
            hash,
            session_id,
        })
    }

    fn hash(&self, code: &str) -> Result<String, EmailVerificationError> {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.secret)
            .map_err(|_| EmailVerificationError::HashFailed)?;
        mac.update(code.as_bytes());
        let bytes = mac.finalize().into_bytes();

        Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
    }

    fn is_well_formed(&self, code: &str) -> bool {
        code.len() == OTP_DIGITS as usize && code.bytes().all(|byte| byte.is_ascii_digit())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_six_digits_and_unique() {
        let otp = HmacSha256Otp::new("secret");
        let first = otp.generate().unwrap();
        let second = otp.generate().unwrap();

        assert_eq!(first.code.len(), 6);
        assert!(otp.is_well_formed(&first.code));
        assert!(otp.is_well_formed(&second.code));
        assert_ne!(first.code, second.code);
        assert_ne!(first.session_id, second.session_id);
    }

    #[test]
    fn hashing_is_deterministic_and_keyed() {
        let otp = HmacSha256Otp::new("secret");
        let other = HmacSha256Otp::new("other");

        assert_eq!(otp.hash("123456").unwrap(), otp.hash("123456").unwrap());
        assert_ne!(otp.hash("123456").unwrap(), other.hash("123456").unwrap());
        assert_ne!(otp.hash("123456").unwrap(), "123456");
    }

    #[test]
    fn malformed_codes_are_rejected() {
        let otp = HmacSha256Otp::new("secret");

        assert!(!otp.is_well_formed(""));
        assert!(!otp.is_well_formed("12345"));
        assert!(!otp.is_well_formed("1234567"));
        assert!(!otp.is_well_formed("12345a"));
    }
}
