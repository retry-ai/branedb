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

const json = (method, path, data) =>
  http(path, {
    method,
    // X-Requested-With satisfies the admin CSRF check on all mutating verbs —
    // notably DELETE requests, which carry no JSON body/Content-Type.
    headers: {
      "content-type": "application/json",
      "x-requested-with": "XMLHttpRequest",
    },
    body: data === undefined ? undefined : JSON.stringify(data),
  });

const enc = encodeURIComponent;

export const api = {
  health: () => http("/health"),

  // Collections
  listCollections: () => http("/collections"),
  getCollection: (name) => http(`/collections/${enc(name)}`),
  listSnapshots: (name) => http(`/collections/${enc(name)}/snapshots`),
  createCollection: (schema) => json("POST", "/admin/api/collections", schema),
  deleteCollection: (name) => json("DELETE", `/admin/api/collections/${enc(name)}`),
  enableTemporal: (name) => json("POST", `/collections/${enc(name)}/temporal`),

  // Documents
  listDocuments: (name, limit = 100, offset = 0) =>
    http(`/collections/${enc(name)}/documents?limit=${limit}&offset=${offset}`),
  search: (name, q, params = "") =>
    http(`/collections/${enc(name)}/documents/search?q=${enc(q)}${params}`),

  // Documents (write). The admin endpoint flattens the body: { id, ...dataFields }.
  createDocument: (name, id, data) =>
    json("POST", `/admin/api/collections/${enc(name)}/documents`, { id, ...data }),
  deleteDocument: (name, id) =>
    json("DELETE", `/admin/api/collections/${enc(name)}/documents/${enc(id)}`),
  importDocuments: (name, documents, action = "upsert") =>
    json("POST", `/collections/${enc(name)}/documents/import`, { documents, action }),

  // Schema / maintenance
  getSchema: (name) => http(`/admin/api/collections/${enc(name)}/schema`),
  reindex: (name) => json("POST", `/admin/api/collections/${enc(name)}/reindex`),

  // Tokens
  listTokens: () => http("/admin/api/tokens"),
  createToken: (req) => json("POST", "/admin/api/tokens", req),
  revokeToken: (id) => json("DELETE", `/admin/api/tokens/${enc(id)}`),
};
