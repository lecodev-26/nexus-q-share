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

#[tauri::command]
async fn share_send_lan(source: String, address: String) -> Result<(), String> {
    let source = PathBuf::from(source);
    tauri::async_runtime::spawn_blocking(move || {
        nexus_q_share_core::send_encrypted_file(&source, &address)
    })
    .await
    .map_err(|_| "LAN send worker failed.".to_string())?
}

#[tauri::command]
async fn share_receive_lan(port: u16, destination: String) -> Result<(), String> {
    if port == 0 {
        return Err("Choose a port between 1 and 65535.".into());
    }
    let destination = PathBuf::from(destination);
    let address = format!("0.0.0.0:{port}");
    tauri::async_runtime::spawn_blocking(move || {
        nexus_q_share_core::receive_encrypted_file(&address, &destination)
    })
    .await
    .map_err(|_| "LAN receive worker failed.".to_string())?
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            share_encrypt,
            share_decrypt,
            share_sha256,
            share_send_lan,
            share_receive_lan
        ])
        .run(tauri::generate_context!())
        .expect("error while running NEXUS-Q Share");
}
