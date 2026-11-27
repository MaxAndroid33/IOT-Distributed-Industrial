DROP TABLE IF EXISTS central_cross_edge_routes;
DROP TABLE IF EXISTS central_site_edge_registry;

ALTER TABLE central_edges
    DROP CONSTRAINT IF EXISTS central_edges_offline_lifecycle,
    DROP CONSTRAINT IF EXISTS central_edges_source_event_unique,
    DROP CONSTRAINT IF EXISTS central_edges_registry_version,
    DROP CONSTRAINT IF EXISTS central_edges_registry_status,
    DROP COLUMN IF EXISTS offline_at,
    DROP COLUMN IF EXISTS last_seen_at,
    DROP COLUMN IF EXISTS endpoint_metadata,
    DROP COLUMN IF EXISTS source_event_id,
    DROP COLUMN IF EXISTS registry_version,
    DROP COLUMN IF EXISTS registry_status;

ALTER TABLE central_sites
    DROP CONSTRAINT IF EXISTS central_sites_source_event_unique,
    DROP CONSTRAINT IF EXISTS central_sites_registry_lifecycle,
    DROP CONSTRAINT IF EXISTS central_sites_registry_version,
    DROP CONSTRAINT IF EXISTS central_sites_registry_status,
    DROP COLUMN IF EXISTS retired_at,
    DROP COLUMN IF EXISTS source_event_id,
    DROP COLUMN IF EXISTS registry_version,
    DROP COLUMN IF EXISTS registry_status;
