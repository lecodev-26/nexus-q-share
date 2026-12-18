<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
  type Mode = "encrypt" | "decrypt" | "integrity" | "send" | "receive";
  let mode: Mode = "encrypt";
  let source = "";
  let passphrase = "";
  let confirmPassphrase = "";
  let busy = false;
  let message = "Choose a file to begin. Your file stays on this device during local encryption and decryption.";
  let error = false;
  let hash = "";
  let address = "192.168.1.10:47821";
  let port = 47821;

  async function pickSource() {
    const selected = await openDialog({ multiple: false, directory: false, title: mode === "send" ? "Select an encrypted NEXUS-Q Share file" : "Select a file", filters: mode === "send" ? [{ name: "NEXUS-Q Share encrypted file", extensions: ["nqshare"] }] : undefined });
    if (typeof selected === "string") { source = selected; hash = ""; message = "File selected. Ready for the next operation."; error = false; }
  }
  async function runOperation() {
    if (mode !== "receive" && !source) { message = "Select a file first."; error = true; return; }
    if (["encrypt", "decrypt"].includes(mode) && new TextEncoder().encode(passphrase).length < 12) { message = "Use a passphrase of at least 12 bytes."; error = true; return; }
    if (["encrypt", "decrypt"].includes(mode) && new TextEncoder().encode(passphrase).length > 1024) { message = "Passphrase must not exceed 1,024 bytes."; error = true; return; }
    if (mode === "encrypt" && passphrase !== confirmPassphrase) { message = "The passphrases do not match."; error = true; return; }
    if (mode === "send" && !address.trim()) { message = "Enter the receiver address and port."; error = true; return; }
    if (mode === "receive" && (!Number.isInteger(port) || port < 1 || port > 65535)) { message = "Choose a port between 1 and 65535."; error = true; return; }
    busy = true; message = ""; error = false; hash = "";
    try {
      if (mode === "integrity") {
        hash = await invoke<string>("share_sha256", { source });
        message = "SHA-256 computed successfully.";
      } else if (mode === "send") {
        await invoke("share_send_lan", { source, address: address.trim() });
        message = "Encrypted file sent over your local network. Share the passphrase separately through a trusted channel.";
      } else if (mode === "receive") {
        const destination = await saveDialog({ title: "Save incoming encrypted file", defaultPath: "received.nqshare", filters: [{ name: "NEXUS-Q Share encrypted file", extensions: ["nqshare"] }] });
        if (!destination) { message = "Operation cancelled."; return; }
        message = "Waiting for one encrypted file from your local network (up to 120 seconds)…";
        await invoke("share_receive_lan", { port, destination });
        message = "Encrypted file received. Verify its SHA-256 if needed, then decrypt it with the sender's passphrase.";
      } else {
        const suggested = mode === "encrypt" ? `${source}.nqshare` : source.endsWith(".nqshare") ? source.slice(0, -8) : `${source}.restored`;
        const destination = await saveDialog({ title: mode === "encrypt" ? "Save encrypted file" : "Save decrypted file", defaultPath: suggested, filters: mode === "encrypt" ? [{ name: "NEXUS-Q Share encrypted file", extensions: ["nqshare"] }] : [] });
        if (!destination) { message = "Operation cancelled."; return; }
        await invoke(mode === "encrypt" ? "share_encrypt" : "share_decrypt", { source, destination, passphrase });
        message = mode === "encrypt" ? "File encrypted successfully. Share the encrypted file and communicate its passphrase through a separate trusted channel." : "File decrypted successfully. The original encrypted file was not modified.";
      }
    } catch (e) { message = String(e); error = true; }
    finally { passphrase = ""; confirmPassphrase = ""; busy = false; }
  }
</script>

<svelte:head><title>NEXUS-Q Share</title><meta name="description" content="Encrypt, decrypt, verify and send protected files over a trusted local network with NEXUS-Q Share." /></svelte:head>
<div class="layout">
  <aside class="sidebar">
    <div class="brand"><img class="brand-logo" src="/branding/logo.png" alt="NEXUS-Q Share logo" /><div><b>NEXUS-Q</b><small>SHARE</small></div></div>
    <div class="nav-label">WORKSPACE</div>
    <button class:active={mode === "encrypt"} class="nav" aria-current={mode === "encrypt" ? "page" : undefined} onclick={() => { mode = "encrypt"; message = "Encrypt a file locally before sharing it."; error = false; }}><span>◈</span> Encrypt files</button>
    <button class:active={mode === "decrypt"} class="nav" aria-current={mode === "decrypt" ? "page" : undefined} onclick={() => { mode = "decrypt"; message = "Decrypt a NEXUS-Q Share file using its passphrase."; error = false; }}><span>◇</span> Decrypt files</button>
    <button class:active={mode === "integrity"} class="nav" aria-current={mode === "integrity" ? "page" : undefined} onclick={() => { mode = "integrity"; message = "Calculate a SHA-256 digest to check file integrity."; error = false; }}><span>⌗</span> Integrity check</button>
    <button class:active={mode === "send"} class="nav" aria-current={mode === "send" ? "page" : undefined} onclick={() => { mode = "send"; message = "Send an already-encrypted file to another device on your trusted LAN."; error = false; }}><span>↗</span> Send over LAN</button>
    <button class:active={mode === "receive"} class="nav" aria-current={mode === "receive" ? "page" : undefined} onclick={() => { mode = "receive"; message = "Choose a save path, then wait for one encrypted file from a trusted device."; error = false; }}><span>↙</span> Receive over LAN</button>
    <div class="sidebar-bottom"><div class="privacy"><span class="dot"></span><div><b>Local-first protection</b><small>No account or cloud required</small></div></div><div class="version">NEXUS-Q SHARE · 0.1.0 MVP</div></div>
  </aside>
  <main>
    <header><div><p class="eyebrow">PRIVATE FILE WORKSPACE</p><h1>{mode === "encrypt" ? "Encrypt before you share." : mode === "decrypt" ? "Decrypt with confidence." : mode === "integrity" ? "Verify file integrity." : mode === "send" ? "Send encrypted files locally." : "Receive encrypted files locally."}</h1></div><div class="status" aria-label={mode === "send" || mode === "receive" ? "LAN transfer mode" : "Local operations mode"}><span class="dot" aria-hidden="true"></span> {mode === "send" || mode === "receive" ? "LAN TRANSFER" : "LOCAL OPERATIONS"}</div></header>
    <p class="lead">{mode === "send" || mode === "receive" ? "Transfer an already-encrypted NEXUS-Q Share file directly between devices on a trusted local network. The passphrase never travels with the file." : "Protect sensitive files with strong authenticated encryption, or verify a file's SHA-256 fingerprint. Processing happens on your device."}</p>
    <section class="card">
      <div class="card-head"><div><p class="eyebrow">{mode === "encrypt" ? "ENCRYPTION" : mode === "decrypt" ? "DECRYPTION" : mode === "integrity" ? "CHECKSUM" : "LAN TRANSFER"}</p><h2>{mode === "encrypt" ? "Create a protected file" : mode === "decrypt" ? "Restore a protected file" : mode === "integrity" ? "Generate a file fingerprint" : mode === "send" ? "Send an encrypted file" : "Receive an encrypted file"}</h2></div><div class="icon" aria-hidden="true">{mode === "encrypt" || mode === "send" ? "↗" : mode === "decrypt" || mode === "receive" ? "↙" : "#"}</div></div>
      <div class="field-label">{mode === "receive" ? "SAVE INCOMING ENCRYPTED FILE" : mode === "send" ? "ENCRYPTED FILE TO SEND" : mode === "encrypt" ? "FILE TO ENCRYPT" : mode === "decrypt" ? "FILE TO DECRYPT" : "FILE TO CHECK"}</div>
      {#if mode !== "receive"}<div class="file-picker"><div class="file-icon" aria-hidden="true">▤</div><div class="file-info"><b>{source ? source.split(/[\\/]/).pop() : "No file selected"}</b><small>{source ? "Selected locally · ready to process" : "Select a local file from your device"}</small></div><button class="outline" onclick={pickSource}>Browse files</button></div>{:else}<div class="file-picker"><div class="file-icon" aria-hidden="true">↙</div><div class="file-info"><b>Incoming .nqshare file</b><small>Choose the destination; the app waits for one LAN connection.</small></div></div>{/if}
      {#if mode === "send"}<label for="address">RECEIVER ADDRESS & PORT</label><input id="address" bind:value={address} autocomplete="off" placeholder="192.168.1.20:47821" /><p class="field-note">Use the receiving device private LAN IP and port. Both devices must be on a trusted network.</p>{/if}
      {#if mode === "receive"}<label for="port">RECEIVE PORT</label><input id="port" type="number" min="1" max="65535" bind:value={port} /><p class="field-note">Opens a listener on all network interfaces for one incoming file. Only receive on a network you trust.</p>{/if}
      {#if ["encrypt", "decrypt"].includes(mode)}<label for="passphrase">PASSPHRASE</label><input id="passphrase" type="password" bind:value={passphrase} autocomplete="new-password" placeholder="At least 12 characters" /><p class="field-note">Use a strong, unique passphrase. NEXUS-Q Share cannot recover a lost passphrase.</p>{#if mode === "encrypt"}<label for="confirm-passphrase">CONFIRM PASSPHRASE</label><input id="confirm-passphrase" type="password" bind:value={confirmPassphrase} autocomplete="new-password" placeholder="Enter the passphrase again" />{/if}{/if}
      <button class="primary" disabled={busy || (mode !== "receive" && !source)} onclick={runOperation}>{busy ? "Working…" : mode === "encrypt" ? "Encrypt file securely" : mode === "decrypt" ? "Decrypt file" : mode === "integrity" ? "Calculate SHA-256" : mode === "send" ? "Send encrypted file" : "Receive encrypted file"}<span>→</span></button>
      {#if hash}<div class="hash"><div class="field-label">SHA-256</div><code>{hash}</code><button class="outline" aria-label="Copy SHA-256 checksum to clipboard" onclick={() => navigator.clipboard.writeText(hash)}>Copy hash</button></div>{/if}
      {#if message}<div class:failure={error} class="feedback" role={error ? "alert" : "status"} aria-live="polite"><span aria-hidden="true">{error ? "!" : "✓"}</span><p>{message}</p></div>{/if}
    </section>
    <section class="below"><div class="mini-card"><span class="mini-icon">▣</span><div><b>Encrypted locally</b><p>Files are encrypted on your computer before you send or upload them elsewhere.</p></div></div><div class="mini-card"><span class="mini-icon">⌗</span><div><b>Authenticated & verifiable</b><p>XChaCha20-Poly1305 protects file contents; SHA-256 is available for integrity comparison.</p></div></div></section>
    <section class="notice"><b>LAN transfer preview — use trusted networks only.</b><p>LAN transfer sends only the already-encrypted .nqshare container; it never sends the passphrase or plaintext. The receiver accepts one file per session, times out after 120 seconds while waiting, and rejects invalid envelopes or output overwrites. Do not expose the receiving port to the public internet. Cloud links, relays, internet P2P, transfer expiry, sender authentication and signed installers are not included yet.</p></section>
    <footer><span>NEXUS-Q Share</span><span>Secure. Encrypted. Private.</span></footer>
  </main>
</div>
