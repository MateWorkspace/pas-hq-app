use std::{sync::Arc, time::Duration};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::{
    contracts::{
        caching::{Cache, CacheFuture, CacheKind, EmailVerificationCache, EmailVerificationState},
        utility::Logger,
    },
    models::{AppContext, logger::Meta},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CachedState {
    session_id: String,
    hashed_code: String,
    expires_at: DateTime<Utc>,
    sent_at: DateTime<Utc>,
    attempts: i32,
}

impl From<&EmailVerificationState> for CachedState {
    fn from(value: &EmailVerificationState) -> Self {
        Self {
            session_id: value.session_id.clone(),
            hashed_code: value.hashed_code.clone(),
            expires_at: value.expires_at,
            sent_at: value.sent_at,
            attempts: value.attempts,
        }
    }
}

impl From<CachedState> for EmailVerificationState {
    fn from(value: CachedState) -> Self {
        Self {
            session_id: value.session_id,
            hashed_code: value.hashed_code,
            expires_at: value.expires_at,
            sent_at: value.sent_at,
            attempts: value.attempts,
        }
    }
}

/// Caches the active email-verification challenge by user id.
///
/// Decode failures are logged and treated as misses; the database remains the
/// source of truth.
pub struct CachedEmailVerification {
    cache: Arc<dyn Cache>,
    logger: Arc<dyn Logger>,
    ttl: Duration,
}

impl CachedEmailVerification {
    pub fn new(cache: Arc<dyn Cache>, logger: Arc<dyn Logger>, ttl: Duration) -> Self {
        Self { cache, logger, ttl }
    }

    fn key(user_id: i64) -> String {
        format!("pas_hq:v1:email_verification:user:{user_id}")
    }

    fn warn(&self, context: &AppContext, tag: &str, message: &str) {
        let meta = Meta::from([("ttl_secs".into(), self.ttl.as_secs().into())]);
        self.logger.warn(context, tag, message, Some(&meta));
    }
}

impl EmailVerificationCache for CachedEmailVerification {
    fn get<'a>(
        &'a self,
        context: &'a AppContext,
        user_id: i64,
    ) -> CacheFuture<'a, Option<EmailVerificationState>> {
        let key = Self::key(user_id);
        Box::pin(async move {
            let value = self.cache.get(context, &key).await?;
            match serde_json::from_slice::<CachedState>(&value) {
                Ok(state) => Some(state.into()),
                Err(_) => {
                    self.warn(
                        context,
                        "cache/email_verification/get",
                        "cached email verification state could not be decoded and was ignored",
                    );
                    None
                }
            }
        })
    }

    fn set<'a>(
        &'a self,
        context: &'a AppContext,
        user_id: i64,
        state: &'a EmailVerificationState,
    ) -> CacheFuture<'a, ()> {
        let key = Self::key(user_id);
        let encoded = serde_json::to_vec(&CachedState::from(state)).ok();
        Box::pin(async move {
            let Some(value) = encoded else {
                self.warn(
                    context,
                    "cache/email_verification/set",
                    "email verification state could not be encoded for caching",
                );
                return;
            };

            self.cache
                .set(context, &key, CacheKind::EmailVerification, value)
                .await;
        })
    }

    fn remove<'a>(&'a self, context: &'a AppContext, user_id: i64) -> CacheFuture<'a, ()> {
        let key = Self::key(user_id);
        Box::pin(async move {
            self.cache.remove(context, &key).await;
        })
    }
}
