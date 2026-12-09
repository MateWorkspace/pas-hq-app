use std::sync::Arc;

use crate::domain::{
    contracts::{utility::Logger, validator::EmailVerificationValidator},
    models::{AppContext, ValidatorError},
};

use super::shared::reject;

/// Six ASCII digits, nothing else.
pub struct RegexEmailVerificationValidator {
    logger: Arc<dyn Logger>,
}

impl RegexEmailVerificationValidator {
    pub fn new(logger: Arc<dyn Logger>) -> Self {
        Self { logger }
    }
}

impl EmailVerificationValidator for RegexEmailVerificationValidator {
    fn otp(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError> {
        let valid = value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_digit());
        if valid {
            return Ok(());
        }

        reject(
            self.logger.as_ref(),
            context,
            "validator/email_verification/otp",
            ValidatorError::EmailOtpFormatInvalid,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::logger::{Format, Level};
    use crate::infrastructure::utility::logger::WriterLogger;

    fn validator() -> RegexEmailVerificationValidator {
        RegexEmailVerificationValidator::new(Arc::new(WriterLogger::new(
            std::io::sink(),
            Format::Json,
            Level::None,
        )))
    }

    #[test]
    fn accepts_exactly_six_digits() {
        assert!(validator().otp(&AppContext::default(), "012345").is_ok());
    }

    #[test]
    fn rejects_anything_else() {
        for value in ["", "12345", "1234567", "12345a", " 12345"] {
            assert!(matches!(
                validator().otp(&AppContext::default(), value),
                Err(ValidatorError::EmailOtpFormatInvalid)
            ));
        }
    }
}
