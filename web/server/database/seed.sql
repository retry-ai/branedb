-- BraneDB Tier Limits Seed Data
-- Edit these values to change tier limits

INSERT OR REPLACE INTO tier_limits (tier, max_documents, max_edges, features) VALUES
  ('free', 100, 500, '{"temporal": true, "semantic_search": true}'),
  ('pro', -1, -1, '{"temporal": true, "semantic_search": true}'),
  ('enterprise', -1, -1, '{"temporal": true, "semantic_search": true}');
