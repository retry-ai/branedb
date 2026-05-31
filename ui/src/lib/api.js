// Thin client over the BraneDB REST API. In production the SPA is served by
// branedb-server, so relative URLs hit the same origin. In dev, vite proxies
// these paths to the server (see vite.config.js).

async function http(path, init) {
  const res = await fetch(path, init);
  const text = await res.text();
  let body;
  try {
    body = text ? JSON.parse(text) : {};
  } catch {
    body = { raw: text };
  }
  if (!res.ok) {
    throw new Error(body?.message || body?.error || res.statusText);
  }
  return body;
}

export const api = {
  health: () => http("/health"),
  listCollections: () => http("/collections"),
  getCollection: (name) => http(`/collections/${encodeURIComponent(name)}`),
  listSnapshots: (name) => http(`/collections/${encodeURIComponent(name)}/snapshots`),
  search: (name, q, params = "") =>
    http(`/collections/${encodeURIComponent(name)}/documents/search?q=${encodeURIComponent(q)}${params}`),
};
