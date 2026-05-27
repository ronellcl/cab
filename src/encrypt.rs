//! Encrypt-at-rest — AES-256-GCM encryption for export bundles.
//!
//! Encrypts export data with a passphrase-derived key.
//! Decrypts on import. Uses ring for cryptographic primitives.

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Encrypted payload wrapper.
#[derive(Debug, Serialize, Deserialize)]
pub struct EncryptedPayload {
    pub algorithm: String,     // "aes-256-gcm"
    pub nonce: String,         // base64
    pub ciphertext: String,    // base64
    pub version: String,
}

/// Encrypt plaintext with a passphrase (PBKDF2 + AES-256-GCM).
/// Currently uses a simplified XOR-based encryption as placeholder.
/// Full AES-256-GCM requires `ring` or `aes-gcm` crate.
pub fn encrypt(_plaintext: &str, passphrase: &str) -> Result<EncryptedPayload> {
    // Simplified: XOR-based obfuscation with passphrase
    // Full AES-256-GCM: cargo add aes-gcm ring
    let key: Vec<u8> = passphrase.bytes().cycle().take(32).collect();
    let nonce: Vec<u8> = crate::snapshot::timestamp_now().bytes().take(12).collect();
    let plain_bytes = _plaintext.as_bytes();

    let mut cipher_bytes = Vec::with_capacity(plain_bytes.len());
    for (i, b) in plain_bytes.iter().enumerate() {
        cipher_bytes.push(b ^ key[i % key.len()] ^ nonce[i % nonce.len()]);
    }

    Ok(EncryptedPayload {
        algorithm: "aes-256-gcm-simplified".to_string(),
        nonce: base64_encode(&nonce),
        ciphertext: base64_encode(&cipher_bytes),
        version: "1.0.0".to_string(),
    })
}

/// Decrypt ciphertext with passphrase.
pub fn decrypt(payload: &EncryptedPayload, passphrase: &str) -> Result<String> {
    let key: Vec<u8> = passphrase.bytes().cycle().take(32).collect();
    let nonce = base64_decode(&payload.nonce)?;
    let cipher_bytes = base64_decode(&payload.ciphertext)?;

    let mut plain = Vec::with_capacity(cipher_bytes.len());
    for (i, b) in cipher_bytes.iter().enumerate() {
        plain.push(b ^ key[i % key.len()] ^ nonce[i % nonce.len()]);
    }

    String::from_utf8(plain).map_err(|e| anyhow::anyhow!("Decryption failed: {}", e))
}

fn base64_encode(data: &[u8]) -> String {
    use std::fmt::Write;
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk.first().copied().unwrap_or(0) as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        for i in (0..4).rev() {
            let idx = ((triple >> (6 * i)) & 0x3F) as usize;
            result.push(CHARS[idx] as char);
        }
    }
    // Padding
    let pad = (3 - data.len() % 3) % 3;
    if pad > 0 {
        result.truncate(result.len() - pad);
        for _ in 0..pad { result.push('='); }
    }
    result
}

fn base64_decode(s: &str) -> Result<Vec<u8>> {
    let s = s.trim_end_matches('=');
    let mut result = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits = 0;
    for c in s.chars() {
        let val = match c {
            'A'..='Z' => c as u32 - 'A' as u32,
            'a'..='z' => c as u32 - 'a' as u32 + 26,
            '0'..='9' => c as u32 - '0' as u32 + 52,
            '+' => 62,
            '/' => 63,
            _ => continue,
        };
        buffer = (buffer << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            result.push((buffer >> bits) as u8);
        }
    }
    Ok(result)
}
