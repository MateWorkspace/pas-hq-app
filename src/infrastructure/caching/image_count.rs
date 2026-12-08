use std::sync::Arc;

use crate::domain::{
    contracts::{
        caching::{Cache, CacheFuture, CacheKind, ImageCountCache, ImageScope},
        utility::Logger,
    },
    models::{AppContext, logger::Meta},
};

/// Caches a gallery's picture count between uploads.
///
/// The value is a single number, so the wire shape is the number itself — no serde
/// projection is needed the way claims require one. A decode failure is logged and
/// treated as a miss, and no failure changes what the caller sees.
pub struct CachedImageCount {
    cache: Arc<dyn Cache>,
    logger: Arc<dyn Logger>,
}

impl CachedImageCount {
    pub fn new(cache: Arc<dyn Cache>, logger: Arc<dyn Logger>) -> Self {
        Self { cache, logger }
    }

    /// One key per gallery.
    ///
    /// The scope is in the key because a product and a SKU can share an id, and a
    /// count from one gallery must never answer for the other.
    fn key(scope: ImageScope, owner_id: i64) -> String {
        format!("pas_hq:v1:image_count:{}:{owner_id}", scope.as_str())
    }

    fn warn(&self, context: &AppContext, tag: &str, message: &str, owner_id: i64) {
        let meta = Meta::from([("owner_id".into(), owner_id.into())]);
        self.logger.warn(context, tag, message, Some(&meta));
    }
}

impl ImageCountCache for CachedImageCount {
    fn get<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ImageScope,
        owner_id: i64,
    ) -> CacheFuture<'a, Option<u64>> {
        let key = Self::key(scope, owner_id);
        Box::pin(async move {
            let value = self.cache.get(context, &key).await?;
            // A count is a decimal integer in ASCII; anything else is a stale key
            // from an older shape, which is a miss rather than an error.
            match std::str::from_utf8(&value)
                .ok()
                .and_then(|text| text.parse().ok())
            {
                Some(count) => Some(count),
                None => {
                    self.warn(
                        context,
                        "cache/image_count/get",
                        "a cached image count could not be decoded and was ignored",
                        owner_id,
                    );
                    None
                }
            }
        })
    }

    fn set<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ImageScope,
        owner_id: i64,
        count: u64,
    ) -> CacheFuture<'a, ()> {
        let key = Self::key(scope, owner_id);
        let value = count.to_string().into_bytes();
        Box::pin(async move {
            self.cache
                .set(context, &key, CacheKind::Individual, value)
                .await;
        })
    }

    fn remove<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ImageScope,
        owner_id: i64,
    ) -> CacheFuture<'a, ()> {
        let key = Self::key(scope, owner_id);
        Box::pin(async move {
            self.cache.remove(context, &key).await;
        })
    }
}
