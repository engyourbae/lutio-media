use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use lutio_core::{LutioError, LutioResult};
use sha2::{Digest, Sha256};

/// Computes the RFC 7636 S256 PKCE code challenge from a verifier (WASM-safe pure Rust).
pub fn compute_s256_challenge(verifier: &str) -> LutioResult<String> {
    let len = verifier.len();
    if !(43..=128).contains(&len) {
        return Err(LutioError::InvalidInput(
            "PKCE verifier length must be between 43 and 128 bytes".to_string(),
        ));
    }
    let valid_chars = verifier
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~'));
    if !valid_chars {
        return Err(LutioError::InvalidInput(
            "PKCE verifier contains disallowed characters".to_string(),
        ));
    }
    let digest = Sha256::digest(verifier.as_bytes());
    Ok(URL_SAFE_NO_PAD.encode(digest))
}

#[cfg(feature = "native-crypto")]
pub mod native {
    use super::compute_s256_challenge;
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
    use lutio_core::LutioResult;
    use rand::RngCore;
    use zeroize::ZeroizeOnDrop;

    #[derive(Debug, ZeroizeOnDrop)]
    pub struct PkcePair {
        pub verifier: String,
        #[zeroize(skip)]
        pub challenge: String,
        #[zeroize(skip)]
        pub method: &'static str,
    }

    pub fn generate_pkce_pair() -> LutioResult<PkcePair> {
        let mut entropy = [0u8; 48];
        rand::rngs::OsRng.fill_bytes(&mut entropy);
        let verifier = URL_SAFE_NO_PAD.encode(entropy);
        let challenge = compute_s256_challenge(&verifier)?;
        Ok(PkcePair {
            verifier,
            challenge,
            method: "S256",
        })
    }

    pub fn generate_oauth_state() -> String {
        let mut entropy = [0u8; 24];
        rand::rngs::OsRng.fill_bytes(&mut entropy);
        URL_SAFE_NO_PAD.encode(entropy)
    }

    /// Constant-time comparison to guard OAuth callbacks against CSRF state tampering.
    pub fn verify_oauth_state(expected: &str, received: &str) -> bool {
        let a = expected.as_bytes();
        let b = received.as_bytes();
        if a.is_empty() || a.len() != b.len() {
            return false;
        }
        let mut diff: u8 = 0;
        for (x, y) in a.iter().zip(b.iter()) {
            diff |= x ^ y;
        }
        diff == 0
    }
}
