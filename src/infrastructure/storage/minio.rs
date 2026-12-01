use std::sync::Arc;

use aws_sdk_s3::{Client, presigning::PresigningConfig};

use crate::{
    composition::main::driver::ObjectStorageClient,
    domain::{
        contracts::{
            storage::{ObjectScope, ObjectStorage, StorageFuture},
            utility::Logger,
        },
        models::{AppContext, StorageError, app::AppEnv, logger::Meta},
    },
};

/// Objects in a MinIO bucket.
///
/// The SDK clients arrive already built; the driver resolves endpoints and
/// credentials, and this adapter only decides what to ask them for. That split is
/// why the two clients exist and must not be collapsed:
///
/// * `client` points at the private endpoint and does every write and delete.
/// * `signer` points at the public base and only ever signs read URLs.
///
/// A signature covers the request path and the `Host` it was made for, so each must
/// match what the reader will actually use. Signing against the private endpoint
/// produces a URL no browser can reach; writing through the public base would route
/// every upload through the internet for no benefit.
///
/// `signer` is configured from the base **without** its path prefix. The prefix is
/// applied to the signed URL afterwards, because MinIO validates the path it
/// receives — the path its gateway strips the prefix down to.
pub struct MinioObjectStorage {
    client: Client,
    signer: Client,
    bucket: String,
    base_prefix: String,
    avatar_prefix: String,
    product_prefix: String,
    presign_ttl: std::time::Duration,
    logger: Arc<dyn Logger>,
}

impl MinioObjectStorage {
    /// Wrap the driver's clients with the naming this store uses.
    pub fn new(storage: ObjectStorageClient, env: &AppEnv, logger: Arc<dyn Logger>) -> Self {
        Self {
            client: storage.client,
            signer: storage.signer,
            bucket: env.minio_bucket.clone(),
            base_prefix: env.minio_base_prefix.clone(),
            avatar_prefix: env.minio_avatar_prefix.clone(),
            product_prefix: env.minio_product_prefix.clone(),
            presign_ttl: env.minio_presign_ttl,
            logger,
        }
    }

    /// The folder an object of this scope lives in.
    fn prefix(&self, scope: ObjectScope) -> &str {
        match scope {
            ObjectScope::Avatar => &self.avatar_prefix,
            ObjectScope::ProductImage => &self.product_prefix,
        }
    }

    /// The tag suffix for one operation, so a log line names what was attempted.
    fn tag(operation: &str, scope: ObjectScope) -> String {
        let kind = match scope {
            ObjectScope::Avatar => "avatar",
            ObjectScope::ProductImage => "product_image",
        };
        format!("infrastructure/storage/{kind}/{operation}")
    }
}

impl ObjectStorage for MinioObjectStorage {
    fn configured(&self) -> bool {
        true
    }

    fn store<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
        content: Vec<u8>,
        content_type: &'a str,
    ) -> StorageFuture<'a, ()> {
        Box::pin(async move {
            let object = object_key(self.prefix(scope), key);
            let length = content.len() as i64;
            let tag = Self::tag("store", scope);

            self.client
                .put_object()
                .bucket(&self.bucket)
                .key(&object)
                .content_type(content_type)
                .body(content.into())
                .content_length(length)
                .send()
                .await
                .map_err(|error| {
                    // The driver message can carry a signed URL or the endpoint, so
                    // only its type reaches the log.
                    self.logger.error(
                        context,
                        &tag,
                        "object could not be stored",
                        Some(&Meta::from([(
                            "error_code".into(),
                            StorageError::WriteFailed.code().into(),
                        )])),
                    );
                    // The SDK's display names the endpoint and operation, never the
                    // credentials, which is what an operator needs to tell a wrong
                    // endpoint from a wrong key.
                    self.logger.error(
                        context,
                        &tag,
                        &format!("object write failed: {error}"),
                        None,
                    );
                    StorageError::WriteFailed
                })?;

            Ok(())
        })
    }

    fn remove<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
    ) -> StorageFuture<'a, ()> {
        Box::pin(async move {
            let object = object_key(self.prefix(scope), key);
            let tag = Self::tag("remove", scope);

            self.client
                .delete_object()
                .bucket(&self.bucket)
                .key(&object)
                .send()
                .await
                .map_err(|_| {
                    self.logger.error(
                        context,
                        &tag,
                        "object could not be removed",
                        Some(&Meta::from([(
                            "error_code".into(),
                            StorageError::RemoveFailed.code().into(),
                        )])),
                    );
                    StorageError::RemoveFailed
                })?;

            Ok(())
        })
    }

    fn presigned_url<'a>(
        &'a self,
        _context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
    ) -> StorageFuture<'a, String> {
        Box::pin(async move {
            let object = object_key(self.prefix(scope), key);

            let presigning = PresigningConfig::expires_in(self.presign_ttl)
                .map_err(|_| StorageError::PresignFailed)?;

            let request = self
                .signer
                .get_object()
                .bucket(&self.bucket)
                .key(&object)
                .presigned(presigning)
                .await
                .map_err(|_| StorageError::PresignFailed)?;

            Ok(with_prefix(request.uri(), &self.base_prefix))
        })
    }
}

/// Join the configured folder and a key, tolerating a folder without its slash.
fn object_key(prefix: &str, key: &str) -> String {
    format!("{}/{key}", prefix.trim_matches('/'))
}

/// Insert the public path prefix after the host.
///
/// The URL arrives signed with `/bucket/key`; the gateway serves the bucket behind
/// `/storage`, so the reader needs `/storage/bucket/key`. The query string carries
/// the signature and is left untouched — it is computed over the path MinIO
/// receives, not the path the browser requests.
fn with_prefix(uri: &str, prefix: &str) -> String {
    if prefix.is_empty() {
        return uri.to_owned();
    }

    match uri.split_once("://") {
        None => uri.to_owned(),
        Some((scheme, rest)) => match rest.split_once('/') {
            None => format!("{scheme}://{rest}{prefix}"),
            Some((host, path)) => format!("{scheme}://{host}{prefix}/{path}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::with_prefix;

    #[test]
    fn a_prefix_is_inserted_between_host_and_key() {
        assert_eq!(
            with_prefix(
                "https://gw.test/pas_hq/avatars/a.jpg?X-Amz-Signature=x",
                "/storage"
            ),
            "https://gw.test/storage/pas_hq/avatars/a.jpg?X-Amz-Signature=x"
        );
    }

    #[test]
    fn an_empty_prefix_leaves_the_url_alone() {
        let signed = "https://gw.test/pas_hq/a.jpg?sig=1";
        assert_eq!(with_prefix(signed, ""), signed);
    }

    #[test]
    fn a_port_survives_the_insertion() {
        assert_eq!(
            with_prefix("http://localhost:9000/pas_hq/a.jpg", "/storage"),
            "http://localhost:9000/storage/pas_hq/a.jpg"
        );
    }
}
