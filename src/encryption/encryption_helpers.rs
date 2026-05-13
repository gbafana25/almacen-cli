use aes_gcm::{
    Aes256Gcm, Key, Nonce, aead::{Aead, AeadCore, KeyInit, OsRng} // Or `Aes128Gcm`
};
use argon2::{
    password_hash::{
        PasswordHasher, SaltString
    },
    Argon2
};
use rand::prelude::*;

pub fn generate_secret_key() -> Vec<u8> {
    let mut rng: StdRng = rand::make_rng();
    let mut data = vec![0u8; 32];
    rng.fill_bytes(&mut data);
    data
}

pub fn generate_account_key() -> Vec<u8> {
    let mut rng: StdRng = rand::make_rng();
    let mut data = vec![0u8; 32];
    rng.fill_bytes(&mut data);
    data
}

pub fn derive_kek(password: &str, mut secret_key: Vec<u8>, salt: Vec<u8>) -> anyhow::Result<String> {
    let argon2 = Argon2::default();
    let mut combined_secret = password.as_bytes().to_vec();
    combined_secret.append(&mut secret_key);
    let salt_string = SaltString::encode_b64(&salt).unwrap();
    let hash = argon2.hash_password(&combined_secret, &salt_string).unwrap().to_string();
    Ok(hash)
}

pub fn aes_encrypt(key: Vec<u8>, plaintext: Vec<u8>) -> anyhow::Result<Vec<u8>, aes_gcm::Error> {
    let key = Key::<Aes256Gcm>::from_slice(&key);
    let cipher = Aes256Gcm::new(&key);
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let text = cipher.encrypt(&nonce, plaintext.as_ref());

    match text {
        Ok(t) => Ok(t),
        Err(e) => Err(e),
    }
}

pub fn aes_decrypt(key: Vec<u8>, nonce: Vec<u8>, ciphertext: Vec<u8>) -> anyhow::Result<String, aes_gcm::Error> {
    let key = Key::<Aes256Gcm>::from_slice(&key);
    let cipher = Aes256Gcm::new(&key);
    let nonceval = Nonce::from_slice(&nonce);
    let text = cipher.decrypt(&nonceval, ciphertext.as_ref());

    match text {
        Ok(t) => Ok(String::from_utf8(t).unwrap()),
        Err(e) => Err(e),
    }
}