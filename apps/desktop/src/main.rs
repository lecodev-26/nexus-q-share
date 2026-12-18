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

#[cfg(target_os = "linux")]
fn configure_webkit_fontconfig() {
    use std::{collections::HashSet, fs, process::Command};

    // Respect an explicit user Fontconfig override.
    if std::env::var_os("FONTCONFIG_FILE").is_some() {
        return;
    }

    // WebKitGTK may fail to render on hosts with exceptionally large font
    // catalogues. Keep this workaround isolated to this app and leave normal
    // systems unchanged.
    let Ok(output) = Command::new("fc-list").arg(":").arg("family").output() else {
        return;
    };
    if !output.status.success() {
        return;
    }
    let families: HashSet<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    if families.len() <= 500 {
        return;
    }

    let dejavu = std::path::Path::new("/usr/share/fonts/truetype/dejavu");
    if !dejavu.is_dir() {
        eprintln!(
            "NEXUS-Q Share: large Fontconfig catalogue detected, but DejaVu fonts are unavailable; leaving system Fontconfig unchanged."
        );
        return;
    }
    let cache_root = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")));
    let Some(cache_root) = cache_root else {
        return;
    };
    let cache_dir = cache_root.join("nexus-q-share").join("fontconfig");
    if fs::create_dir_all(&cache_dir).is_err() {
        return;
    }
    let config_path = cache_dir.join("fontconfig.conf");
    let xml_escape = |value: &str| {
        value
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let config = format!(
        "<?xml version=\"1.0\"?>\n<!DOCTYPE fontconfig SYSTEM \"urn:fontconfig:fonts.dtd\">\n<fontconfig>\n  <dir>{}</dir>\n  <cachedir>{}</cachedir>\n  <include ignore_missing=\"yes\">/etc/fonts/conf.d</include>\n  <config><rescan><int>0</int></rescan></config>\n</fontconfig>\n",
        xml_escape(&dejavu.to_string_lossy()),
        xml_escape(&cache_dir.to_string_lossy())
    );
    if fs::write(&config_path, config).is_err() {
        return;
    }
    // Called at the start of main, before Tauri/WebKitGTK or threads initialize.
    unsafe {
        std::env::set_var("FONTCONFIG_FILE", &config_path);
    }
    eprintln!(
        "NEXUS-Q Share: limited WebKit Fontconfig catalogue from {} to DejaVu families for this session.",
        families.len()
    );
}

fn main() {
    #[cfg(target_os = "linux")]
    configure_webkit_fontconfig();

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
