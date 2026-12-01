use std::sync::{Arc, LazyLock};
use std::time::Duration;

use reqwest::Method;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, ClientConfig, DigitallySignedStruct, SignatureScheme};
use rustls_platform_verifier::Verifier;
use x509_parser::certificate::X509Certificate;
use x509_parser::extensions::{GeneralName, ParsedExtension};
use x509_parser::oid_registry::OID_PKIX_ACCESS_DESCRIPTOR_CA_ISSUERS;
use x509_parser::prelude::FromDer;

use crate::cache::MemoryCache;
use crate::http::public_client::PublicHttpClient;

const MAX_FETCHES: usize = 3;
const MAX_CERTIFICATE_BYTES: usize = 64 * 1024;
const FETCH_TIMEOUT: Duration = Duration::from_secs(10);

static ISSUERS: LazyLock<MemoryCache<String, CertificateDer<'static>>> = LazyLock::new(|| {
    MemoryCache::builder("tls_aia_issuers")
        .configure(|cache| {
            cache
                .max_capacity(256)
                .time_to_live(Duration::from_secs(24 * 60 * 60))
        })
        .build()
});

#[derive(thiserror::Error, Debug)]
enum FetchError {
    #[error("{0}")]
    Url(String),
    #[error(transparent)]
    Client(#[from] crate::http::HttpCreationError),
    #[error(transparent)]
    Middleware(#[from] reqwest_middleware::Error),
    #[error(transparent)]
    Request(#[from] reqwest::Error),
    #[error("issuer certificate is {0} bytes, over the limit")]
    TooLarge(usize),
    #[error("issuer response is not a DER or PEM certificate")]
    NotACertificate,
}

pub fn client_config() -> Result<ClientConfig, rustls::Error> {
    let provider = CryptoProvider::get_default()
        .cloned()
        .unwrap_or_else(|| Arc::new(rustls::crypto::aws_lc_rs::default_provider()));

    let verifier = AiaVerifier {
        inner: Verifier::new(provider.clone())?,
    };

    let mut config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();

    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];

    Ok(config)
}

#[derive(Debug)]
struct AiaVerifier {
    inner: Verifier,
}

impl AiaVerifier {
    fn complete_chain(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Option<ServerCertVerified> {
        let mut chain: Vec<CertificateDer<'_>> = intermediates.to_vec();

        for _ in 0..MAX_FETCHES {
            let last = chain.last().unwrap_or(end_entity);
            let url = ca_issuers_url(last)?;
            let issuer = fetch_blocking(url)?;

            chain.push(issuer);

            match self
                .inner
                .verify_server_cert(end_entity, &chain, server_name, ocsp_response, now)
            {
                Ok(verified) => return Some(verified),
                Err(rustls::Error::InvalidCertificate(CertificateError::UnknownIssuer)) => {}
                Err(_) => return None,
            }
        }

        None
    }
}

impl ServerCertVerifier for AiaVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        match self.inner.verify_server_cert(
            end_entity,
            intermediates,
            server_name,
            ocsp_response,
            now,
        ) {
            Err(error @ rustls::Error::InvalidCertificate(CertificateError::UnknownIssuer)) => self
                .complete_chain(end_entity, intermediates, server_name, ocsp_response, now)
                .ok_or(error),
            other => other,
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }

    fn requires_raw_public_keys(&self) -> bool {
        self.inner.requires_raw_public_keys()
    }

    fn root_hint_subjects(&self) -> Option<&[rustls::DistinguishedName]> {
        self.inner.root_hint_subjects()
    }
}

fn ca_issuers_url(cert: &CertificateDer<'_>) -> Option<String> {
    let (_, cert) = X509Certificate::from_der(cert).ok()?;

    cert.iter_extensions()
        .filter_map(|extension| match extension.parsed_extension() {
            ParsedExtension::AuthorityInfoAccess(access) => Some(access),
            _ => None,
        })
        .flat_map(|access| access.iter())
        .filter(|description| description.access_method == OID_PKIX_ACCESS_DESCRIPTOR_CA_ISSUERS)
        .find_map(|description| match description.access_location {
            GeneralName::URI(uri) if uri.starts_with("http://") => Some(uri.to_owned()),
            _ => None,
        })
}

fn fetch_blocking(url: String) -> Option<CertificateDer<'static>> {
    let fetch = move || {
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .ok()?;

            runtime.block_on(cached_issuer(url))
        })
        .join()
        .ok()
        .flatten()
    };

    match tokio::runtime::Handle::try_current() {
        Ok(handle) if handle.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread => {
            tokio::task::block_in_place(fetch)
        }
        _ => fetch(),
    }
}

async fn cached_issuer(url: String) -> Option<CertificateDer<'static>> {
    match ISSUERS
        .or_try_insert_with(url.clone(), download(&url))
        .await
    {
        Ok(entry) => Some(entry.into_value()),
        Err(error) => {
            tracing::warn!("could not fetch the missing tls issuer from {url}: {error}");

            None
        }
    }
}

async fn download(url: &str) -> Result<CertificateDer<'static>, FetchError> {
    tracing::info!("fetching a missing tls issuer from {url}");

    let body = PublicHttpClient::new(FETCH_TIMEOUT)?
        .request(Method::GET, url)
        .map_err(FetchError::Url)?
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;

    if body.len() > MAX_CERTIFICATE_BYTES {
        return Err(FetchError::TooLarge(body.len()));
    }

    parse_certificate(&body)
}

fn parse_certificate(body: &[u8]) -> Result<CertificateDer<'static>, FetchError> {
    if X509Certificate::from_der(body).is_ok() {
        return Ok(CertificateDer::from(body.to_vec()));
    }

    let (_, pem) =
        x509_parser::pem::parse_x509_pem(body).map_err(|_| FetchError::NotACertificate)?;

    if pem.label != "CERTIFICATE" || X509Certificate::from_der(&pem.contents).is_err() {
        return Err(FetchError::NotACertificate);
    }

    Ok(CertificateDer::from(pem.contents))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEAF: &[u8] = include_bytes!("fixtures/uvdata.arpansa.gov.au.pem");

    fn leaf() -> CertificateDer<'static> {
        parse_certificate(LEAF).expect("expected the fixture to parse")
    }

    #[test]
    fn reads_the_ca_issuers_url() {
        assert_eq!(
            ca_issuers_url(&leaf()).as_deref(),
            Some("http://cacerts.digicert.com/GeoTrustG5TLSRSA4096SHA3842022CA1.crt")
        );
    }

    #[test]
    fn parses_der_and_pem() {
        let der = leaf();

        assert_eq!(parse_certificate(&der).expect("expected der to parse"), der);
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_certificate(b"<html>not found</html>").is_err());
    }
}
