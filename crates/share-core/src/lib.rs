use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit},
};
use getrandom::fill;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};
use zeroize::Zeroizing;

mod transfer;

pub use transfer::{receive_encrypted_file, send_encrypted_file};

const MAGIC: &[u8; 8] = b"NQSHARE1";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const KEY_LEN: usize = 32;
const MAX_FILE_SIZE: u64 = 512 * 1024 * 1024;
const HEADER_LEN: usize = 8 + SALT_LEN + NONCE_LEN;

fn derive_key(password: &[u8], salt: &[u8]) -> Result<Zeroizing<[u8; KEY_LEN]>, String> {
    if !(12..=1024).contains(&password.len()) {
        return Err("Passphrase must contain 12–1024 bytes.".into());
    }
    let params = Params::new(64 * 1024, 3, 1, Some(KEY_LEN))
        .map_err(|_| "Invalid key derivation parameters.")?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; KEY_LEN]);
    argon
        .hash_password_into(password, salt, &mut *key)
        .map_err(|_| "Key derivation failed.")?;
    Ok(key)
}

pub fn encrypt_file(source: &Path, destination: &Path, passphrase: &[u8]) -> Result<(), String> {
    let metadata = fs::metadata(source).map_err(|_| "Could not inspect the selected file.")?;
    if !metadata.is_file() || metadata.len() > MAX_FILE_SIZE {
        return Err("Only regular files up to 512 MiB are supported in this MVP.".into());
    }
    if source == destination {
        return Err("Choose a different output path.".into());
    }
    let input = fs::File::open(source).map_err(|_| "Could not read the selected file.")?;
    let mut buffer = Zeroizing::new(Vec::new());
    buffer
        .try_reserve_exact(metadata.len() as usize)
        .map_err(|_| "Not enough memory to process this file safely.")?;
    input
        .take(MAX_FILE_SIZE + 1)
        .read_to_end(&mut buffer)
        .map_err(|_| "Could not read the selected file.")?;
    if buffer.len() as u64 > MAX_FILE_SIZE {
        return Err("Selected file exceeds the 512 MiB MVP limit.".into());
    }
    let plaintext = buffer;
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    fill(&mut salt).map_err(|_| "Secure random generation failed.")?;
    fill(&mut nonce).map_err(|_| "Secure random generation failed.")?;
    let key = derive_key(passphrase, &salt)?;
    let cipher =
        XChaCha20Poly1305::new_from_slice(&*key).map_err(|_| "Cipher initialization failed.")?;
    let encrypted = cipher
        .encrypt(XNonce::from_slice(&nonce), plaintext.as_slice())
        .map_err(|_| "Encryption failed.")?;
    let mut header = Vec::with_capacity(HEADER_LEN);
    header.extend_from_slice(MAGIC);
    header.extend_from_slice(&salt);
    header.extend_from_slice(&nonce);
    write_new_file_parts(destination, &header, &encrypted)
}

pub fn decrypt_file(source: &Path, destination: &Path, passphrase: &[u8]) -> Result<(), String> {
    if source == destination {
        return Err("Choose a different output path.".into());
    }
    let metadata = fs::metadata(source).map_err(|_| "Could not inspect the encrypted file.")?;
    if !metadata.is_file() || metadata.len() > MAX_FILE_SIZE + HEADER_LEN as u64 + 16 {
        return Err(
            "Encrypted file exceeds the 512 MiB MVP limit or is not a regular file.".into(),
        );
    }
    let input = fs::File::open(source).map_err(|_| "Could not read the encrypted file.")?;
    let mut data = Vec::with_capacity(metadata.len() as usize);
    input
        .take(MAX_FILE_SIZE + HEADER_LEN as u64 + 17)
        .read_to_end(&mut data)
        .map_err(|_| "Could not read the encrypted file.")?;
    if data.len() as u64 > MAX_FILE_SIZE + HEADER_LEN as u64 + 16 {
        return Err("Encrypted file exceeds the 512 MiB MVP limit.".into());
    }
    if data.len() < HEADER_LEN + 16 || &data[..8] != MAGIC {
        return Err("This is not a supported NEXUS-Q Share encrypted file.".into());
    }
    let salt = &data[8..8 + SALT_LEN];
    let nonce = &data[8 + SALT_LEN..HEADER_LEN];
    let key = derive_key(passphrase, salt)?;
    let cipher =
        XChaCha20Poly1305::new_from_slice(&*key).map_err(|_| "Cipher initialization failed.")?;
    let plaintext = Zeroizing::new(
        cipher
            .decrypt(XNonce::from_slice(nonce), &data[HEADER_LEN..])
            .map_err(|_| "Decryption failed: wrong passphrase or damaged file.")?,
    );
    write_new_file(destination, &plaintext)
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    write_new_file_parts(path, &[], bytes)
}

fn write_new_file_parts(path: &Path, header: &[u8], payload: &[u8]) -> Result<(), String> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|_| "Could not create the output file; existing files are never overwritten.")?;
    let result = file
        .write_all(header)
        .and_then(|_| file.write_all(payload))
        .and_then(|_| file.sync_all());
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(path);
        return Err(
            "Could not safely write the output file; incomplete output was removed where possible."
                .into(),
        );
    }
    Ok(())
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let metadata = fs::metadata(path).map_err(|_| "Could not inspect the selected file.")?;
    if !metadata.is_file() || metadata.len() > MAX_FILE_SIZE {
        return Err("Only regular files up to 512 MiB are supported in this MVP.".into());
    }
    let mut file = fs::File::open(path).map_err(|_| "Could not read the selected file.")?;
    let mut digest = Sha256::new();
    let mut chunk = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let count = file
            .read(&mut chunk)
            .map_err(|_| "Could not read the selected file.")?;
        if count == 0 {
            break;
        }
        total += count as u64;
        if total > MAX_FILE_SIZE {
            return Err("Selected file exceeds the 512 MiB MVP limit.".into());
        }
        digest.update(&chunk[..count]);
    }
    Ok(format!("{:x}", digest.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    #[test]
    fn encrypt_decrypt_roundtrip_and_wrong_password_rejected() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("plain.txt");
        let encrypted = dir.path().join("secret.nqshare");
        let output = dir.path().join("restored.txt");
        fs::write(&input, b"NEXUS-Q Share test data").unwrap();
        encrypt_file(&input, &encrypted, b"a strong test passphrase").unwrap();
        assert!(decrypt_file(&encrypted, &output, b"incorrect passphrase").is_err());
        decrypt_file(&encrypted, &output, b"a strong test passphrase").unwrap();
        assert_eq!(fs::read(output).unwrap(), b"NEXUS-Q Share test data");
    }
    #[test]
    fn empty_file_encrypts_and_decrypts() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("empty.txt");
        let encrypted = dir.path().join("empty.nqshare");
        let output = dir.path().join("restored.txt");
        fs::write(&input, b"").unwrap();
        encrypt_file(&input, &encrypted, b"strong test passphrase").unwrap();
        decrypt_file(&encrypted, &output, b"strong test passphrase").unwrap();
        assert_eq!(fs::read(output).unwrap(), b"");
    }

    #[test]
    fn modified_ciphertext_fails_authentication_without_plaintext_output() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("plain.txt");
        let encrypted = dir.path().join("secret.nqshare");
        let output = dir.path().join("restored.txt");
        fs::write(&input, b"authenticated payload").unwrap();
        encrypt_file(&input, &encrypted, b"a strong test passphrase").unwrap();
        let mut bytes = fs::read(&encrypted).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 0x40;
        fs::write(&encrypted, bytes).unwrap();
        assert!(decrypt_file(&encrypted, &output, b"a strong test passphrase").is_err());
        assert!(!output.exists());
    }

    #[test]
    fn sha256_matches_known_vector() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("known.txt");
        fs::write(&input, b"abc").unwrap();
        assert_eq!(
            sha256_file(&input).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn rejects_truncated_or_unknown_envelope_without_output() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("broken.nqshare");
        let output = dir.path().join("restored");
        fs::write(&input, b"NQSHARE1short").unwrap();
        assert!(decrypt_file(&input, &output, b"a strong test passphrase").is_err());
        assert!(!output.exists());
        fs::write(&input, b"not an NQSHARE file").unwrap();
        assert!(decrypt_file(&input, &output, b"a strong test passphrase").is_err());
        assert!(!output.exists());
    }

    #[test]
    fn rejects_short_passphrase_without_creating_output() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("in");
        let output = dir.path().join("out");
        fs::write(&input, b"small").unwrap();
        assert!(encrypt_file(&input, &output, b"short").is_err());
        assert!(!output.exists());
    }

    #[test]
    fn refuses_overwrite() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("in");
        let output = dir.path().join("out");
        fs::write(&input, b"x").unwrap();
        fs::write(&output, b"existing").unwrap();
        assert!(encrypt_file(&input, &output, b"a strong test passphrase").is_err());
    }
}
