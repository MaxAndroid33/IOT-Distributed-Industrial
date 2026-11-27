ALTER TABLE central_sites
    ADD COLUMN registry_status TEXT NOT NULL DEFAULT 'active',
    ADD COLUMN registry_version BIGINT NOT NULL DEFAULT 1,
    ADD COLUMN source_event_id UUID,
    ADD COLUMN retired_at TIMESTAMPTZ,
    ADD CONSTRAINT central_sites_registry_status
        CHECK (registry_status IN ('active', 'maintenance', 'disabled', 'retired')),
    ADD CONSTRAINT central_sites_registry_version
        CHECK (registry_version >= 1),
    ADD CONSTRAINT central_sites_registry_lifecycle
        CHECK (retired_at IS NULL OR registry_status = 'retired'),
    ADD CONSTRAINT central_sites_source_event_unique UNIQUE (tenant_id, source_event_id);

ALTER TABLE central_edges
    ADD COLUMN registry_status TEXT NOT NULL DEFAULT 'active',
    ADD COLUMN registry_version BIGINT NOT NULL DEFAULT 1,
    ADD COLUMN source_event_id UUID,
    ADD COLUMN endpoint_metadata JSONB NOT NULL DEFAULT '{}'::JSONB,
    ADD COLUMN last_seen_at TIMESTAMPTZ,
    ADD COLUMN offline_at TIMESTAMPTZ,
    ADD CONSTRAINT central_edges_registry_status
        CHECK (registry_status IN ('active', 'maintenance', 'disabled', 'offline', 'retired')),
    ADD CONSTRAINT central_edges_registry_version
        CHECK (registry_version >= 1),
    ADD CONSTRAINT central_edges_source_event_unique UNIQUE (tenant_id, source_event_id),
    ADD CONSTRAINT central_edges_offline_lifecycle
        CHECK (offline_at IS NULL OR registry_status IN ('offline', 'disabled', 'retired'));

CREATE TABLE central_site_edge_registry (
    tenant_id UUID NOT NULL,
    site_id UUID NOT NULL,
    edge_id UUID NOT NULL,
    membership_status TEXT NOT NULL DEFAULT 'active',
    registry_version BIGINT NOT NULL DEFAULT 1,
    source_event_id UUID NOT NULL,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    removed_at TIMESTAMPTZ,
    conflict_state TEXT NOT NULL DEFAULT 'none',
    conflict_reason TEXT,
    CONSTRAINT central_site_edge_registry_site_fk
        FOREIGN KEY (tenant_id, site_id) REFERENCES central_sites(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_site_edge_registry_edge_fk
        FOREIGN KEY (tenant_id, edge_id) REFERENCES central_edges(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_site_edge_registry_pk PRIMARY KEY (tenant_id, site_id, edge_id),
    CONSTRAINT central_site_edge_registry_event_unique UNIQUE (tenant_id, source_event_id),
    CONSTRAINT central_site_edge_registry_status
        CHECK (membership_status IN ('active', 'suspended', 'removed')),
    CONSTRAINT central_site_edge_registry_version CHECK (registry_version >= 1),
    CONSTRAINT central_site_edge_registry_lifecycle
        CHECK (removed_at IS NULL OR membership_status = 'removed'),
    CONSTRAINT central_site_edge_registry_conflict
        CHECK (conflict_state IN ('none', 'detected', 'resolved', 'discarded'))
);

CREATE INDEX central_site_edge_registry_active_idx
    ON central_site_edge_registry (tenant_id, edge_id)
    WHERE membership_status = 'active';

CREATE TABLE central_cross_edge_routes (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    source_edge_id UUID NOT NULL,
    destination_edge_id UUID NOT NULL,
    route_type TEXT NOT NULL,
    route_endpoint TEXT NOT NULL,
    route_metadata JSONB NOT NULL DEFAULT '{}'::JSONB,
    route_status TEXT NOT NULL DEFAULT 'configured',
    route_priority INTEGER NOT NULL DEFAULT 100,
    route_version BIGINT NOT NULL DEFAULT 1,
    source_event_id UUID NOT NULL,
    configured_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_attempt_at TIMESTAMPTZ,
    last_success_at TIMESTAMPTZ,
    last_error TEXT,
    retired_at TIMESTAMPTZ,
    conflict_state TEXT NOT NULL DEFAULT 'none',
    conflict_reason TEXT,
    CONSTRAINT central_cross_edge_routes_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT central_cross_edge_routes_source_fk
        FOREIGN KEY (tenant_id, source_edge_id) REFERENCES central_edges(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_cross_edge_routes_destination_fk
        FOREIGN KEY (tenant_id, destination_edge_id) REFERENCES central_edges(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_cross_edge_routes_event_unique UNIQUE (tenant_id, source_event_id),
    CONSTRAINT central_cross_edge_routes_source_destination_unique
        UNIQUE (tenant_id, source_edge_id, destination_edge_id, route_type),
    CONSTRAINT central_cross_edge_routes_distinct_edges
        CHECK (source_edge_id <> destination_edge_id),
    CONSTRAINT central_cross_edge_routes_endpoint_format
        CHECK (route_endpoint <> '' AND route_endpoint = BTRIM(route_endpoint)),
    CONSTRAINT central_cross_edge_routes_status
        CHECK (route_status IN ('configured', 'healthy', 'degraded', 'unreachable', 'retired')),
    CONSTRAINT central_cross_edge_routes_priority CHECK (route_priority >= 0),
    CONSTRAINT central_cross_edge_routes_version CHECK (route_version >= 1),
    CONSTRAINT central_cross_edge_routes_lifecycle
        CHECK (retired_at IS NULL OR route_status = 'retired'),
    CONSTRAINT central_cross_edge_routes_conflict
        CHECK (conflict_state IN ('none', 'detected', 'resolved', 'discarded'))
);

CREATE INDEX central_cross_edge_routes_active_idx
    ON central_cross_edge_routes (tenant_id, source_edge_id, route_priority)
    WHERE route_status IN ('configured', 'healthy', 'degraded');
