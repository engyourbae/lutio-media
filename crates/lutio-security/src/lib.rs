pub mod csp;
pub mod pkce;
pub mod sanitize;
pub mod url_policy;
#[cfg(feature = "native-crypto")]
pub mod vault;

pub use csp::{desktop_csp, web_csp};
pub use pkce::compute_s256_challenge;
#[cfg(feature = "native-crypto")]
pub use pkce::native::{generate_oauth_state, generate_pkce_pair, verify_oauth_state, PkcePair};
pub use sanitize::{redact_secret, sanitize_search_query, validate_collection_name};
pub use url_policy::{
    parse_provider_url, validate_external_url, validate_provider_url, validate_thumbnail_url,
    ResolvedProviderUrl,
};
#[cfg(feature = "native-crypto")]
pub use vault::{AesGcmVault, EncryptedTokenEnvelope, SecretVault};

#[cfg(test)]
mod tests {
    use super::*;
    use lutio_core::{ContentType, ProviderId};

    #[test]
    fn rejects_dangerous_and_local_urls() {
        assert!(validate_external_url("http://www.youtube.com/watch?v=abc").is_err());
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("file:///etc/passwd").is_err());
        assert!(validate_external_url("data:text/html,<script>alert(1)</script>").is_err());
        assert!(validate_external_url("https://user:pass@youtube.com/watch?v=1").is_err());
        assert!(validate_external_url("https://127.0.0.1/secret").is_err());
        assert!(validate_external_url("https://localhost:3000").is_err());
        assert!(validate_external_url("https://192.168.1.10/admin").is_err());
        assert!(validate_provider_url("https://youtube.com.evil.example/watch?v=abc").is_err());
    }

    #[test]
    fn parses_official_provider_urls() {
        let yt = parse_provider_url("https://youtu.be/dQw4w9WgXcQ", true);
        assert!(yt.is_ok());
        if let Ok(resolved) = yt {
            assert_eq!(resolved.provider, ProviderId::YouTube);
            assert_eq!(resolved.content_type, ContentType::Video);
            assert!(resolved
                .embed_url
                .as_deref()
                .unwrap_or("")
                .starts_with("https://www.youtube-nocookie.com/embed/"));
        }

        let sp = parse_provider_url(
            "https://open.spotify.com/intl-id/track/4uLU6hMCjMI75M1A2tKUQC",
            true,
        );
        assert!(sp.is_ok());
        if let Ok(resolved) = sp {
            assert_eq!(resolved.provider, ProviderId::Spotify);
            assert_eq!(resolved.content_type, ContentType::Track);
            assert_eq!(
                resolved.embed_url.as_deref(),
                Some("https://open.spotify.com/embed/track/4uLU6hMCjMI75M1A2tKUQC")
            );
        }

        let sc = parse_provider_url("https://soundcloud.com/forss/flickermood", true);
        assert!(sc.is_ok());
        if let Ok(resolved) = sc {
            assert_eq!(resolved.provider, ProviderId::SoundCloud);
            assert_eq!(resolved.content_type, ContentType::Track);
            assert!(resolved
                .embed_url
                .as_deref()
                .unwrap_or("")
                .starts_with("https://w.soundcloud.com/player/?url="));
        }
    }

    #[test]
    fn sanitize_and_redact_helpers() {
        assert_eq!(sanitize_search_query("  lo-fi\t\n beats  "), "lo-fi beats");
        assert_eq!(redact_secret(""), "<unset>");
        assert_eq!(redact_secret("abc"), "<redacted>");
        assert_eq!(redact_secret("AIzaSyDUMMY1234"), "***1234");
        assert!(validate_collection_name("   ").is_err());
    }

    #[cfg(feature = "native-crypto")]
    #[test]
    fn pkce_and_aes_vault_roundtrip_and_tamper_detection() {
        let pair = generate_pkce_pair();
        assert!(pair.is_ok());
        if let Ok(p) = pair {
            assert_eq!(p.method, "S256");
            assert_eq!(
                compute_s256_challenge(&p.verifier).ok().as_deref(),
                Some(p.challenge.as_str())
            );
        }

        let state = generate_oauth_state();
        assert!(verify_oauth_state(&state, &state));
        assert!(!verify_oauth_state(&state, "wrong-state"));

        let vault = AesGcmVault::with_random_key();
        let stored = vault.store_secret("spotify_token", "demo-access-token");
        assert!(stored.is_ok());
        let fetched = vault.get_secret("spotify_token");
        assert_eq!(
            fetched.ok().flatten().map(|z| z.to_string()).as_deref(),
            Some("demo-access-token")
        );

        let mut env = vault
            .encrypt("secret-value")
            .unwrap_or(EncryptedTokenEnvelope {
                version: 1,
                nonce_b64: String::new(),
                ciphertext_b64: String::new(),
            });
        env.ciphertext_b64 = "AAAA".to_string();
        assert!(vault.decrypt(&env).is_err());
    }
}
