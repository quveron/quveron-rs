//! Keys and `qvo` addresses. Must match the Python reference (SPEC.md section 4).

use bech32::{Bech32m, Hrp};
use bip39::Mnemonic;
use fips204::ml_dsa_65;
use fips204::traits::{KeyGen, SerDes};
use sha3::{Digest, Sha3_256};

const VERSION: u8 = 1; // ML-DSA-65

/// Public key bytes derived from a recovery phrase and optional passphrase.
pub fn public_key_from_phrase(phrase: &str, passphrase: &str) -> Result<[u8; 1952], String> {
    let mnemonic = Mnemonic::parse(phrase).map_err(|e| e.to_string())?;
    if mnemonic.word_count() != 24 {
        return Err("the recovery phrase must have 24 words".into());
    }
    let seed = mnemonic.to_seed(passphrase);
    let mut hasher = Sha3_256::new();
    hasher.update(b"quveron-mldsa65-v1");
    hasher.update(seed);
    let xi: [u8; 32] = hasher.finalize().into();
    let (public_key, _secret_key) = ml_dsa_65::KG::keygen_from_seed(&xi);
    Ok(public_key.into_bytes())
}

pub fn address_from_public_key(public_key: &[u8]) -> String {
    let mut payload = vec![VERSION];
    payload.extend_from_slice(&Sha3_256::digest(public_key));
    let hrp = Hrp::parse("qvo").expect("valid prefix");
    bech32::encode::<Bech32m>(hrp, &payload).expect("short payload")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_python_reference() {
        // Public test phrase. Never use it for a real wallet.
        let phrase = format!("{}art", "abandon ".repeat(23));
        let key = public_key_from_phrase(&phrase, "").unwrap();
        assert_eq!(
            address_from_public_key(&key),
            "qvo1q94w4a5565aemhgk74ze20w0d3ypfy50gr5glheg7rk6d9qzn6mlcavy268"
        );
    }

    #[test]
    fn rejects_bad_phrase() {
        assert!(public_key_from_phrase("abandon abandon", "").is_err());
    }
}
