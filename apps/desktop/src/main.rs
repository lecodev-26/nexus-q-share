#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use zeroize::Zeroizing;

#[tauri::command]
fn share_encrypt(source: String, destination: String, passphrase: String) -> Result<(), String> {
    let passphrase = Zeroizing::new(passphrase);
    nexus_q_share_core::encrypt_file(
        &PathBuf::from(source),
        &PathBuf::from(destination),
        passphrase.as_bytes(),
    )
}

#[tauri::command]
fn share_decrypt(source: String, destination: String, passphrase: String) -> Result<(), String> {
    let passphrase = Zeroizing::new(passphrase);
    nexus_q_share_core::decrypt_file(
        &PathBuf::from(source),
        &PathBuf::from(destination),
        passphrase.as_bytes(),
    )
}

#[tauri::command]
fn share_sha256(source: String) -> Result<String, String> {
    nexus_q_share_core::sha256_file(&PathBuf::from(source))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            share_encrypt,
            share_decrypt,
            share_sha256
        ])
        .run(tauri::generate_context!())
        .expect("error while running NEXUS-Q Share");
}
