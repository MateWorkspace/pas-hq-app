use std::{sync::Arc, time::Duration};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::{
    contracts::{
        caching::{Cache, CacheFuture, CacheKind, PasswordResetCache, PasswordResetState},
        utility::Logger,
    },
    models::{AppContext, logger::Meta},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CachedState {
    session_id: String,
    otp_hash: String,
    expires_at: DateTime<Utc>,
    sent_at: DateTime<Utc>,
    attempts: i32,
    verified_at: Option<DateTime<Utc>>,
}

impl From<&PasswordResetState> for CachedState {
    fn from(value: &PasswordResetState) -> Self {
        Self {
            session_id: value.session_id.clone(),
            otp_hash: value.otp_hash.clone(),
            expires_at: value.expires_at,
            sent_at: value.sent_at,
            attempts: value.attempts,
            verified_at: value.verified_at,
        }
    }
}

impl From<CachedState> for PasswordResetState {
    fn from(value: CachedState) -> Self {
        Self {
            session_id: value.session_id,
            otp_hash: value.otp_hash,
            expires_at: value.expires_at,
            sent_at: value.sent_at,
            attempts: value.attempts,
            verified_at: value.verified_at,
        }
    }
}

/// Caches the active password-reset challenge by session id.
///
/// Decode failures are logged and treated as misses; the database is authoritative.
pub struct CachedPasswordReset {
    cache: Arc<dyn Cache>,
    logger: Arc<dyn Logger>,
    ttl: Duration,
}

impl CachedPasswordReset {
    pub fn new(cache: Arc<dyn Cache>, logger: Arc<dyn Logger>, ttl: Duration) -> Self {
        Self { cache, logger, ttl }
    }

    fn key(session_id: &str) -> String {
        format!("pas_hq:v1:password_reset:session:{session_id}")
    }

    fn warn(&self, context: &AppContext, tag: &str, message: &str) {
        let meta = Meta::from([("ttl_secs".into(), self.ttl.as_secs().into())]);
        self.logger.warn(context, tag, message, Some(&meta));
    }
}

impl PasswordResetCache for CachedPasswordReset {
    fn get<'a>(
        &'a self,
        context: &'a AppContext,
        session_id: &'a str,
    ) -> CacheFuture<'a, Option<PasswordResetState>> {
        let key = Self::key(session_id);
        Box::pin(async move {
            let value = self.cache.get(context, &key).await?;
            match serde_json::from_slice::<CachedState>(&value) {
                Ok(state) => Some(state.into()),
                Err(_) => {
                    self.warn(
                        context,
                        "cache/password_reset/get",
                        "cached password reset state could not be decoded and was ignored",
                    );
                    None
                }
            }
        })
    }

    fn set<'a>(
        &'a self,
        context: &'a AppContext,
        session_id: &'a str,
        state: &'a PasswordResetState,
    ) -> CacheFuture<'a, ()> {
        let key = Self::key(session_id);
        let encoded = serde_json::to_vec(&CachedState::from(state)).ok();
        Box::pin(async move {
            let Some(value) = encoded else {
                self.warn(
                    context,
                    "cache/password_reset/set",
                    "password reset state could not be encoded for caching",
                );
                return;
            };

            self.cache
                .set(context, &key, CacheKind::PasswordReset, value)
                .await;
        })
    }

    fn remove<'a>(&'a self, context: &'a AppContext, session_id: &'a str) -> CacheFuture<'a, ()> {
        let key = Self::key(session_id);
        Box::pin(async move {
            self.cache.remove(context, &key).await;
        })
    }
}
