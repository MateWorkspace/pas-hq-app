use std::sync::Arc;

use aws_credential_types::Credentials;
use aws_sdk_s3::{Client, config::Region, presigning::PresigningConfig};

use crate::domain::{
    contracts::{storage::AvatarStorage, storage::StorageFuture, utility::Logger},
    models::{AppContext, StorageError, app::AppEnv, logger::Meta},
};

/// User avatars in a MinIO bucket.
///
/// **Two clients, deliberately, and they are not interchangeable.**
///
/// * `client` points at the private endpoint and does every write and delete.
/// * `signer` points at the public base and only ever signs read URLs.
///
/// A signature covers the request path and the `Host` it was made for, so the two
/// must agree with what the reader will actually use. Signing against the private
/// endpoint produces a URL no browser can reach; signing against the public base
/// while writing through it would route every upload through the internet for no
/// benefit. Keeping them separate is the whole point of the split.
///
/// `signer` is built from the base **without** its path prefix. The prefix is
/// applied to the signed URL afterwards, because MinIO validates the path it
/// receives — which is the path with the prefix stripped by the gateway. Putting
/// the prefix into the endpoint would sign a path MinIO never sees.
pub struct MinioAvatarStorage {
    client: Client,
    signer: Client,
    bucket: String,
    base_prefix: String,
    avatar_prefix: String,
    presign_ttl: std::time::Duration,
    logger: Arc<dyn Logger>,
}

impl MinioAvatarStorage {
    /// Build the adapter, or `None` when object storage is not configured.
    pub async fn new(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<Option<Self>, StorageError> {
        if !env.minio_enabled() {
            return Ok(None);
        }

        let credentials = Credentials::new(
            env.minio_access_key.clone(),
            env.minio_secret_key.clone(),
            None,
            None,
            "pas-hq-app",
        );

        let client = build_client(&env.minio_uri, &env.minio_region, &credentials);
        let signer = build_client(&env.minio_base_url, &env.minio_region, &credentials);

        Ok(Some(Self {
            client,
            signer,
            bucket: env.minio_bucket.clone(),
            base_prefix: env.minio_base_prefix.clone(),
            avatar_prefix: env.minio_avatar_prefix.clone(),
            presign_ttl: env.minio_presign_ttl,
            logger,
        }))
    }
}

/// One SDK client pointed at `endpoint`, with path-style addressing.
///
/// MinIO serves buckets as path segments (`host/bucket/key`), so virtual-hosted
/// addressing would produce `bucket.host/key` and fail DNS.
fn build_client(endpoint: &str, region: &str, credentials: &Credentials) -> Client {
    let config = aws_sdk_s3::Config::builder()
        .behavior_version_latest()
        .region(Region::new(region.to_owned()))
        .credentials_provider(credentials.clone())
        .endpoint_url(endpoint)
        .force_path_style(true)
        .build();

    Client::from_conf(config)
}

impl AvatarStorage for MinioAvatarStorage {
    fn configured(&self) -> bool {
        true
    }

    fn store<'a>(
        &'a self,
        context: &'a AppContext,
        key: &'a str,
        content: Vec<u8>,
        content_type: &'a str,
    ) -> StorageFuture<'a, ()> {
        Box::pin(async move {
            let object = object_key(&self.avatar_prefix, key);
            let length = content.len() as i64;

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
                        "infrastructure/storage/avatar/store",
                        "avatar object could not be stored",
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
                        "infrastructure/storage/avatar/store",
                        &format!("avatar write failed: {error}"),
                        None,
                    );
                    StorageError::WriteFailed
                })?;

            Ok(())
        })
    }

    fn remove<'a>(&'a self, context: &'a AppContext, key: &'a str) -> StorageFuture<'a, ()> {
        Box::pin(async move {
            let object = object_key(&self.avatar_prefix, key);

            self.client
                .delete_object()
                .bucket(&self.bucket)
                .key(&object)
                .send()
                .await
                .map_err(|_| {
                    self.logger.error(
                        context,
                        "infrastructure/storage/avatar/remove",
                        "avatar object could not be removed",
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
        key: &'a str,
    ) -> StorageFuture<'a, String> {
        Box::pin(async move {
            let object = object_key(&self.avatar_prefix, key);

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
