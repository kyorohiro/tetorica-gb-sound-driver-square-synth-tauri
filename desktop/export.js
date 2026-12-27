(() => {
  'use strict';
  const local = (location.protocol === 'tauri:' && location.hostname === 'localhost') ||
    (['http:', 'https:'].includes(location.protocol) && location.hostname === 'tauri.localhost');
  if (window.top !== window || !local || typeof window.__TAURI_INTERNALS__?.invoke !== 'function') return;
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const status = text => {const element = document.getElementById('projectNotice'); if (element) element.textContent = text;};
  const MAX_EXPORT_BYTES = 128 * 1024 * 1024, MAX_EXPORT_HEADER_BYTES = 4 * 1024;
  async function saveExport(blob, filename) {
    if (blob.size > MAX_EXPORT_BYTES) throw new Error('Export exceeds 128 MiB');
    const header = new TextEncoder().encode(JSON.stringify({filename}));
    if (!header.byteLength || header.byteLength > MAX_EXPORT_HEADER_BYTES) throw new Error('Export header exceeds 4096 bytes');
    const bytes = await blob.arrayBuffer();
    if (bytes.byteLength > MAX_EXPORT_BYTES) throw new Error('Export exceeds 128 MiB');
    const packet = new Uint8Array(4 + header.byteLength + bytes.byteLength);
    new DataView(packet.buffer).setUint32(0, header.byteLength, true);
    packet.set(header, 4);
    packet.set(new Uint8Array(bytes), 4 + header.byteLength);
    return invoke('save_export_binary', packet.buffer);
  }
  window.squareSaveExport = saveExport;
  document.addEventListener('click', async event => {
    const link = event.target.closest?.('a[download]');
    if (!link || new URL(link.href).pathname.split('/').pop() !== 'project-driver.d.ts') return;
    event.preventDefault();
    try {
      const result = await fetch(link.href);
      if (!result.ok) throw Error('API reference unavailable');
      await saveExport(await result.blob(), 'project-driver.d.ts');
    } catch (error) { status(String(error)); }
  });
  const blobs = new Map();
  const create = URL.createObjectURL.bind(URL), revoke = URL.revokeObjectURL.bind(URL);
  URL.createObjectURL = blob => {const url = create(blob); blobs.set(url, blob); return url;};
  URL.revokeObjectURL = url => {blobs.delete(url); return revoke(url);};
  const click = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () {
    const blob = blobs.get(this.href);
    if (!this.download || !blob) return click.call(this);
    // Hold the Blob before the Synth immediately revokes its temporary URL.
    const filename = this.download;
    void saveExport(blob, filename)
      .then(path => status(path ? `Saved ${path}` : 'Save cancelled.'))
      .catch(error => status(`Could not save: ${String(error)}`));
  };
})();
