//! Object-storage bucket provisioning for the driver.
//!
//! The adapter in `infrastructure::storage` stores objects; it never decides whether
//! the bucket exists. That decision belongs to startup, where a failure can stop the
//! process with a clear cause instead of surfacing on the first upload.

use std::error::Error;

use aws_credential_types::Credentials;
use aws_sdk_s3::{
    Client as S3Client,
    config::Region,
    error::SdkError,
    operation::{create_bucket::CreateBucketError, head_bucket::HeadBucketError},
    types::{BucketLocationConstraint, CreateBucketConfiguration},
};

/// One SDK client pointed at `endpoint`, with path-style addressing.
pub(super) fn client(endpoint: &str, region: &str, credentials: &Credentials) -> S3Client {
    let config = aws_sdk_s3::Config::builder()
        .behavior_version_latest()
        .region(Region::new(region.to_owned()))
        .credentials_provider(credentials.clone())
        .endpoint_url(endpoint)
        .force_path_style(true)
        .build();

    S3Client::from_conf(config)
}

/// Confirm the configured bucket exists, creating it when it does not.
///
/// `HeadBucket` is the only portable existence check: a missing bucket surfaces as
/// a `NotFound` service error. Anything else — a bad credential, a wrong endpoint,
/// a network fault — is a startup failure, because guessing past it would hide a
/// misconfiguration until the first upload. Returns `true` when the bucket was
/// created by this call.
pub(super) async fn ensure(
    client: &S3Client,
    bucket: &str,
    region: &str,
) -> Result<bool, BucketError> {
    match client.head_bucket().bucket(bucket).send().await {
        Ok(_) => Ok(false),
        Err(error) if missing(&error) => {
            create(client, bucket, region).await?;
            Ok(true)
        }
        Err(error) => Err(BucketError(Box::new(error))),
    }
}

/// True when the `HeadBucket` failure means the bucket is absent, not unreachable.
fn missing(error: &SdkError<HeadBucketError>) -> bool {
    match error.as_service_error() {
        Some(service) => service.is_not_found(),
        // Some S3-compatible servers answer `HEAD` with a bare 404 and no body, which
        // the SDK cannot turn into a typed `NotFound`; the status is the only signal.
        None => error
            .raw_response()
            .is_some_and(|response| response.status().as_u16() == 404),
    }
}

/// Create the bucket the deployment asked for, tolerating a concurrent creator.
///
/// `us-east-1` must omit the location configuration: AWS rejects an explicit
/// constraint for that region, while every other region requires one.
async fn create(client: &S3Client, bucket: &str, region: &str) -> Result<(), BucketError> {
    let mut request = client.create_bucket().bucket(bucket);

    if region != "us-east-1" {
        request = request.create_bucket_configuration(
            CreateBucketConfiguration::builder()
                .location_constraint(BucketLocationConstraint::from(region))
                .build(),
        );
    }

    match request.send().await {
        Ok(_) => Ok(()),
        // A parallel replica may have created the same bucket between the check and
        // this call; that is the outcome we wanted, not a failure.
        Err(error) if already_owned(&error) => Ok(()),
        Err(error) => Err(BucketError(Box::new(error))),
    }
}

/// True when `CreateBucket` failed only because the caller already owns the bucket.
fn already_owned(error: &SdkError<CreateBucketError>) -> bool {
    error.as_service_error().is_some_and(|service| {
        service.is_bucket_already_owned_by_you() || service.is_bucket_already_exists()
    })
}

/// A bucket could not be confirmed or created.
#[derive(Debug)]
pub struct BucketError(Box<dyn Error + Send + Sync>);

impl std::fmt::Display for BucketError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("could not confirm the object-storage bucket")
    }
}

impl Error for BucketError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.0.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use aws_sdk_s3::{
        config::http::HttpResponse,
        error::{ErrorMetadata, SdkError},
        operation::{create_bucket::CreateBucketError, head_bucket::HeadBucketError},
        primitives::SdkBody,
        types::error::{BucketAlreadyExists, BucketAlreadyOwnedByYou, NotFound},
    };

    use super::{already_owned, missing};

    /// A raw response with `status` and no body, which is what a bare `HEAD` answer
    /// looks like before the SDK tries to parse it.
    fn response(status: u16) -> HttpResponse {
        HttpResponse::new(status.try_into().expect("valid status"), SdkBody::empty())
    }

    fn head_service_error(error: HeadBucketError) -> SdkError<HeadBucketError> {
        SdkError::service_error(error, response(404))
    }

    fn create_service_error(error: CreateBucketError) -> SdkError<CreateBucketError> {
        SdkError::service_error(error, response(409))
    }

    #[test]
    fn a_typed_not_found_means_the_bucket_is_missing() {
        assert!(missing(&head_service_error(HeadBucketError::NotFound(
            NotFound::builder().build()
        ))));
    }

    /// A server that answers `HEAD` with a bare 404 and no parseable body cannot be
    /// turned into a typed error, so the status code is the only signal.
    #[test]
    fn a_bare_404_is_read_as_a_missing_bucket() {
        let error: SdkError<HeadBucketError> =
            SdkError::response_error(std::io::Error::other("404 with no body"), response(404));

        assert!(missing(&error));
    }

    /// A wrong credential or a transient outage also fails `HeadBucket`, and must
    /// stop startup rather than being mistaken for an absent bucket.
    #[test]
    fn a_server_error_is_not_a_missing_bucket() {
        let error: SdkError<HeadBucketError> =
            SdkError::response_error(std::io::Error::other("upstream failed"), response(500));

        assert!(!missing(&error));
    }

    #[test]
    fn an_already_owned_bucket_is_success() {
        assert!(already_owned(&create_service_error(
            CreateBucketError::BucketAlreadyOwnedByYou(BucketAlreadyOwnedByYou::builder().build())
        )));
        assert!(already_owned(&create_service_error(
            CreateBucketError::BucketAlreadyExists(BucketAlreadyExists::builder().build())
        )));
    }

    #[test]
    fn a_denied_create_is_a_failure() {
        let denied =
            CreateBucketError::generic(ErrorMetadata::builder().code("AccessDenied").build());

        assert!(!already_owned(&create_service_error(denied)));
    }
}
