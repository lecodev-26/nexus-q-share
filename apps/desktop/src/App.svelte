<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
  type Mode = "encrypt" | "decrypt" | "integrity";
  let mode: Mode = "encrypt";
  let source = "";
  let passphrase = "";
  let confirmPassphrase = "";
  let busy = false;
  let message = "Choose a file to begin. Your file stays on this device during local encryption and decryption.";
  let error = false;
  let hash = "";

  async function pickSource() {
    const selected = await openDialog({ multiple: false, directory: false, title: "Select a file" });
    if (typeof selected === "string") { source = selected; hash = ""; message = "File selected. Ready for the next operation."; error = false; }
  }
  async function runOperation() {
    if (!source) { message = "Select a file first."; error = true; return; }
    if (mode !== "integrity" && passphrase.length < 12) { message = "Use a passphrase of at least 12 characters."; error = true; return; }
    if (mode === "encrypt" && passphrase !== confirmPassphrase) { message = "The passphrases do not match."; error = true; return; }
    busy = true; message = ""; error = false; hash = "";
    try {
      if (mode === "integrity") { hash = await invoke<string>("share_sha256", { source }); message = "SHA-256 computed successfully."; }
      else {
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

<svelte:head><title>NEXUS-Q Share</title><meta name="description" content="Private file encryption and integrity tools from NEXUS-Q." /></svelte:head>
<div class="layout">
  <aside class="sidebar">
    <div class="brand"><img class="brand-logo" src="/branding/logo.png" alt="NEXUS-Q Share logo" /><div><b>NEXUS-Q</b><small>SHARE</small></div></div>
    <div class="nav-label">WORKSPACE</div>
    <button class:active={mode === "encrypt"} class="nav" onclick={() => { mode = "encrypt"; message = "Encrypt a file locally before sharing it."; error = false; }}><span>◈</span> Encrypt files</button>
    <button class:active={mode === "decrypt"} class="nav" onclick={() => { mode = "decrypt"; message = "Decrypt a NEXUS-Q Share file using its passphrase."; error = false; }}><span>◇</span> Decrypt files</button>
    <button class:active={mode === "integrity"} class="nav" onclick={() => { mode = "integrity"; message = "Calculate a SHA-256 digest to check file integrity."; error = false; }}><span>⌗</span> Integrity check</button>
    <div class="sidebar-bottom"><div class="privacy"><span class="dot"></span><div><b>Local-first protection</b><small>No account or cloud required</small></div></div><div class="version">NEXUS-Q SHARE · 0.1.0 MVP</div></div>
  </aside>
  <main>
    <header><div><p class="eyebrow">PRIVATE FILE WORKSPACE</p><h1>{mode === "encrypt" ? "Encrypt before you share." : mode === "decrypt" ? "Decrypt with confidence." : "Verify file integrity."}</h1></div><div class="status"><span class="dot"></span> LOCAL OPERATIONS</div></header>
    <p class="lead">Protect sensitive files with strong authenticated encryption, or verify a file's SHA-256 fingerprint. Processing happens on your device.</p>
    <section class="card">
      <div class="card-head"><div><p class="eyebrow">{mode === "encrypt" ? "ENCRYPTION" : mode === "decrypt" ? "DECRYPTION" : "CHECKSUM"}</p><h2>{mode === "encrypt" ? "Create a protected file" : mode === "decrypt" ? "Restore a protected file" : "Generate a file fingerprint"}</h2></div><div class="icon">{mode === "encrypt" ? "↗" : mode === "decrypt" ? "↙" : "#"}</div></div>
      <div class="field-label">FILE TO {mode === "encrypt" ? "ENCRYPT" : mode === "decrypt" ? "DECRYPT" : "CHECK"}</div>
      <div class="file-picker"><div class="file-icon">▤</div><div class="file-info"><b>{source ? source.split(/[\\/]/).pop() : "No file selected"}</b><small>{source || "Select a local file from your device"}</small></div><button class="outline" onclick={pickSource}>Browse files</button></div>
      {#if mode !== "integrity"}<label for="passphrase">PASSPHRASE</label><input id="passphrase" type="password" bind:value={passphrase} autocomplete="new-password" placeholder="At least 12 characters" /><p class="field-note">Use a strong, unique passphrase. NEXUS-Q Share cannot recover a lost passphrase.</p>{#if mode === "encrypt"}<label for="confirm-passphrase">CONFIRM PASSPHRASE</label><input id="confirm-passphrase" type="password" bind:value={confirmPassphrase} autocomplete="new-password" placeholder="Enter the passphrase again" />{/if}{/if}
      <button class="primary" disabled={busy || !source} onclick={runOperation}>{busy ? "Working…" : mode === "encrypt" ? "Encrypt file securely" : mode === "decrypt" ? "Decrypt file" : "Calculate SHA-256"}<span>→</span></button>
      {#if hash}<div class="hash"><div class="field-label">SHA-256</div><code>{hash}</code><button class="outline" onclick={() => navigator.clipboard.writeText(hash)}>Copy hash</button></div>{/if}
      {#if message}<div class:failure={error} class="feedback"><span>{error ? "!" : "✓"}</span><p>{message}</p></div>{/if}
    </section>
    <section class="below"><div class="mini-card"><span class="mini-icon">▣</span><div><b>Encrypted locally</b><p>Files are encrypted on your computer before you send or upload them elsewhere.</p></div></div><div class="mini-card"><span class="mini-icon">⌗</span><div><b>Authenticated & verifiable</b><p>XChaCha20-Poly1305 protects file contents; SHA-256 is available for integrity comparison.</p></div></div></section>
    <section class="notice"><b>Early MVP — network sharing is not enabled yet.</b><p>This build provides local encryption, decryption and checksum tools. It does not create transfer links, relay files, or establish peer-to-peer sessions. For sharing, send the encrypted output through a channel you trust and deliver the passphrase separately.</p></section>
    <footer><span>NEXUS-Q Share</span><span>Secure. Encrypted. Private.</span></footer>
  </main>
</div>
