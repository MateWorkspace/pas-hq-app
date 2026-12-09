use std::sync::Arc;

use regex::Regex;

use crate::domain::{
    contracts::{utility::Logger, validator::ProductValidator},
    models::{AppContext, ValidatorError},
};

use crate::domain::models::currency;

use super::shared::{
    ALT_TEXT_MAX_CHARS, BARCODE_PATTERN, CODE_MAX_CHARS, CODE_PATTERN,
    PRODUCT_DESCRIPTION_MAX_CHARS, reject,
};

/// Field rules for product models.
pub struct RegexProductValidator {
    logger: Arc<dyn Logger>,
    code_pattern: Regex,
    barcode_pattern: Regex,
}

impl RegexProductValidator {
    pub fn new(logger: Arc<dyn Logger>) -> Self {
        Self {
            logger,
            code_pattern: Regex::new(CODE_PATTERN).expect("code pattern is valid"),
            barcode_pattern: Regex::new(BARCODE_PATTERN).expect("barcode pattern is valid"),
        }
    }

    fn non_blank(
        &self,
        context: &AppContext,
        tag: &str,
        value: &str,
        error: ValidatorError,
    ) -> Result<(), ValidatorError> {
        if value.trim().is_empty() {
            reject(self.logger.as_ref(), context, tag, error)
        } else {
            Ok(())
        }
    }
}

impl ProductValidator for RegexProductValidator {
    fn brand(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError> {
        self.non_blank(
            context,
            "validator/product/brand",
            value,
            ValidatorError::ProductBrandInvalid,
        )
    }

    fn model(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError> {
        self.non_blank(
            context,
            "validator/product/model",
            value,
            ValidatorError::ProductModelInvalid,
        )
    }

    fn manufacturer(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError> {
        self.non_blank(
            context,
            "validator/product/manufacturer",
            value,
            ValidatorError::ProductManufacturerInvalid,
        )
    }

    fn description(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError> {
        if value.chars().count() > PRODUCT_DESCRIPTION_MAX_CHARS {
            reject(
                self.logger.as_ref(),
                context,
                "validator/product/description",
                ValidatorError::ProductDescriptionTooLong,
            )
        } else {
            Ok(())
        }
    }

    fn code(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError> {
        // Length is checked before the pattern so a 200-character paste reads as
        // "too long" rather than "invalid", which is the true complaint.
        if value.chars().count() > CODE_MAX_CHARS || !self.code_pattern.is_match(value) {
            reject(
                self.logger.as_ref(),
                context,
                "validator/product/code",
                ValidatorError::ProductCodeInvalid,
            )
        } else {
            Ok(())
        }
    }

    fn currency(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError> {
        // The list is the authority, not the three-letter shape: a code without a
        // name and symbol cannot be offered in the pricing dropdown.
        if currency::find(value).is_none() {
            reject(
                self.logger.as_ref(),
                context,
                "validator/product/currency",
                ValidatorError::ProductCurrencyInvalid,
            )
        } else {
            Ok(())
        }
    }

    fn barcode(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError> {
        if !self.barcode_pattern.is_match(value) {
            reject(
                self.logger.as_ref(),
                context,
                "validator/product/barcode",
                ValidatorError::ProductBarcodeInvalid,
            )
        } else {
            Ok(())
        }
    }

    fn alt_text(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError> {
        if value.chars().count() > ALT_TEXT_MAX_CHARS {
            reject(
                self.logger.as_ref(),
                context,
                "validator/product/alt_text",
                ValidatorError::ImageAltTextTooLong,
            )
        } else {
            Ok(())
        }
    }
}
