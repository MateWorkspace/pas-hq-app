use serde::Deserialize;

use crate::domain::usecases::auth::password_reset::{
    CompletePasswordReset, RequestPasswordReset, ResendPasswordReset, VerifyPasswordReset,
};

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestPasswordResetRequest {
    pub identifier: String,
}

impl From<RequestPasswordResetRequest> for RequestPasswordReset {
    fn from(value: RequestPasswordResetRequest) -> Self {
        Self {
            identifier: value.identifier,
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResendPasswordResetRequest {
    pub session_id: String,
}

impl From<ResendPasswordResetRequest> for ResendPasswordReset {
    fn from(value: ResendPasswordResetRequest) -> Self {
        Self {
            session_id: value.session_id,
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyPasswordResetRequest {
    pub session_id: String,
    pub otp: String,
}

impl From<VerifyPasswordResetRequest> for VerifyPasswordReset {
    fn from(value: VerifyPasswordResetRequest) -> Self {
        Self {
            session_id: value.session_id,
            otp: value.otp,
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompletePasswordResetRequest {
    pub session_id: String,
    pub new_password: String,
}

impl From<CompletePasswordResetRequest> for CompletePasswordReset {
    fn from(value: CompletePasswordResetRequest) -> Self {
        Self {
            session_id: value.session_id,
            new_password: value.new_password,
        }
    }
}
