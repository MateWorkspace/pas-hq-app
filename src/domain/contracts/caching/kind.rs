/// The cached value shape used to select an adapter's expiration policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CacheKind {
    Individual,
    List,
    /// Resolved API-key claims, which have their own configured lifetime.
    ApiKey,
    /// Active email-verification challenges, bounded by the OTP expiry.
    EmailVerification,
    /// Active password-reset challenges, bounded by the reset expiry.
    PasswordReset,
}
