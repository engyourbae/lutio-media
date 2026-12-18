#![cfg(feature = "native-crypto")]

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use lutio_core::{LutioError, LutioResult};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::RwLock;
use zeroize::Zeroizing;

/// Versioned AES-256-GCM envelope for encrypting OAuth tokens at rest (never raw plaintext).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedTokenEnvelope {
    pub version: u8,
    pub nonce_b64: String,
    pub ciphertext_b64: String,
}

/// Abstract secret storage boundary; desktop builds can wrap OS keyring / DPAPI behind this trait.
pub trait SecretVault: Send + Sync {
    fn store_secret(&self, key: &str, value: &str) -> LutioResult<()>;
    fn get_secret(&self, key: &str) -> LutioResult<Option<Zeroizing<String>>>;
    fn delete_secret(&self, key: &str) -> LutioResult<()>;
    fn has_secret(&self, key: &str) -> bool;
}

/// In-memory vault backed by AES-256-GCM encryption with a zeroized 256-bit key.
#[derive(Debug)]
pub struct AesGcmVault {
    key: Zeroizing<[u8; 32]>,
    entries: RwLock<HashMap<String, EncryptedTokenEnvelope>>,
}

impl AesGcmVault {
    pub fn with_random_key() -> Self {
        let mut key = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut key);
        Self {
            key: Zeroizing::new(key),
            entries: RwLock::new(HashMap::new()),
        }
    }

    pub fn from_passphrase_and_salt(passphrase: &str, salt: &[u8]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(salt);
        hasher.update(b":lutio-vault-v1:");
        hasher.update(passphrase.as_bytes());
        let digest = hasher.finalize();
        let mut key = [0u8; 32];
        key.copy_from_slice(&digest);
        Self {
            key: Zeroizing::new(key),
            entries: RwLock::new(HashMap::new()),
        }
    }

    pub fn encrypt(&self, plaintext: &str) -> LutioResult<EncryptedTokenEnvelope> {
        let cipher = Aes256Gcm::new_from_slice(self.key.as_ref())
            .map_err(|e| LutioError::Security(format!("Cipher init failed: {e}")))?;
        let mut nonce_bytes = [0u8; 12];
        rand::rngs::OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher
            .encrypt(nonce, plaintext.as_bytes())
            .map_err(|e| LutioError::Security(format!("Encryption failed: {e}")))?;

        Ok(EncryptedTokenEnvelope {
            version: 1,
            nonce_b64: STANDARD.encode(nonce_bytes),
            ciphertext_b64: STANDARD.encode(ciphertext),
        })
    }

    pub fn decrypt(&self, envelope: &EncryptedTokenEnvelope) -> LutioResult<Zeroizing<String>> {
        if envelope.version != 1 {
            return Err(LutioError::Security(format!(
                "Unsupported token envelope version: {}",
                envelope.version
            )));
        }
        let nonce_bytes = STANDARD
            .decode(&envelope.nonce_b64)
            .map_err(|e| LutioError::Security(format!("Invalid nonce encoding: {e}")))?;
        if nonce_bytes.len() != 12 {
            return Err(LutioError::Security("Invalid nonce length".to_string()));
        }
        let ciphertext = STANDARD
            .decode(&envelope.ciphertext_b64)
            .map_err(|e| LutioError::Security(format!("Invalid ciphertext encoding: {e}")))?;

        let cipher = Aes256Gcm::new_from_slice(self.key.as_ref())
            .map_err(|e| LutioError::Security(format!("Cipher init failed: {e}")))?;
        let plaintext = cipher
            .decrypt(Nonce::from_slice(&nonce_bytes), ciphertext.as_ref())
            .map_err(|_| {
                LutioError::Security(
                    "Token decryption failed (invalid key or tampered data)".to_string(),
                )
            })?;
        let text = String::from_utf8(plaintext)
            .map_err(|e| LutioError::Security(format!("Invalid UTF-8 plaintext: {e}")))?;
        Ok(Zeroizing::new(text))
    }
}

impl SecretVault for AesGcmVault {
    fn store_secret(&self, key: &str, value: &str) -> LutioResult<()> {
        if key.trim().is_empty() {
            return Err(LutioError::InvalidInput(
                "Secret key cannot be empty".to_string(),
            ));
        }
        let encrypted = self.encrypt(value)?;
        let mut guard = self
            .entries
            .write()
            .map_err(|_| LutioError::Security("Vault lock poisoned".to_string()))?;
        guard.insert(key.to_string(), encrypted);
        Ok(())
    }

    fn get_secret(&self, key: &str) -> LutioResult<Option<Zeroizing<String>>> {
        let guard = self
            .entries
            .read()
            .map_err(|_| LutioError::Security("Vault lock poisoned".to_string()))?;
        match guard.get(key) {
            Some(envelope) => self.decrypt(envelope).map(Some),
            None => Ok(None),
        }
    }

    fn delete_secret(&self, key: &str) -> LutioResult<()> {
        let mut guard = self
            .entries
            .write()
            .map_err(|_| LutioError::Security("Vault lock poisoned".to_string()))?;
        guard.remove(key);
        Ok(())
    }

    fn has_secret(&self, key: &str) -> bool {
        self.entries
            .read()
            .map(|guard| guard.contains_key(key))
            .unwrap_or(false)
    }
}
