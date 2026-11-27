CREATE TABLE central_tenants (
    id UUID PRIMARY KEY,
    stable_key TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT central_tenants_stable_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key))
);

CREATE TABLE central_sites (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT central_sites_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES central_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT central_sites_tenant_id_unique
        UNIQUE (tenant_id, id),
    CONSTRAINT central_sites_tenant_key_unique
        UNIQUE (tenant_id, stable_key),
    CONSTRAINT central_sites_stable_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key))
);

CREATE TABLE central_edges (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT central_edges_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES central_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT central_edges_tenant_id_unique
        UNIQUE (tenant_id, id),
    CONSTRAINT central_edges_tenant_key_unique
        UNIQUE (tenant_id, stable_key),
    CONSTRAINT central_edges_stable_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key))
);

CREATE TABLE central_devices (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    site_id UUID NOT NULL,
    edge_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    ownership_started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ownership_ended_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT central_devices_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES central_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT central_devices_site_tenant_fk
        FOREIGN KEY (tenant_id, site_id) REFERENCES central_sites(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_devices_edge_tenant_fk
        FOREIGN KEY (tenant_id, edge_id) REFERENCES central_edges(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_devices_tenant_id_unique
        UNIQUE (tenant_id, id),
    CONSTRAINT central_devices_tenant_key_unique
        UNIQUE (tenant_id, stable_key),
    CONSTRAINT central_devices_stable_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key)),
    CONSTRAINT central_devices_ownership_lifecycle
        CHECK (ownership_ended_at IS NULL OR ownership_ended_at >= ownership_started_at)
);

CREATE INDEX central_devices_active_ownership_idx
    ON central_devices (tenant_id, edge_id)
    WHERE ownership_ended_at IS NULL;

CREATE TABLE central_outbox (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    dedup_key TEXT NOT NULL,
    event_type TEXT NOT NULL,
    aggregate_type TEXT NOT NULL,
    aggregate_id UUID NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    published_at TIMESTAMPTZ,
    attempt_count INTEGER NOT NULL DEFAULT 0,
    last_error TEXT,
    CONSTRAINT central_outbox_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES central_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT central_outbox_tenant_dedup_unique
        UNIQUE (tenant_id, dedup_key),
    CONSTRAINT central_outbox_attempt_count
        CHECK (attempt_count >= 0),
    CONSTRAINT central_outbox_event_fields
        CHECK (event_type <> '' AND aggregate_type <> '')
);

CREATE INDEX central_outbox_pending_idx
    ON central_outbox (tenant_id, created_at)
    WHERE published_at IS NULL;

CREATE TABLE central_inbox (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    event_id UUID NOT NULL,
    source_role TEXT NOT NULL,
    source_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    received_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    processed_at TIMESTAMPTZ,
    processing_error TEXT,
    CONSTRAINT central_inbox_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES central_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT central_inbox_tenant_event_unique
        UNIQUE (tenant_id, event_id),
    CONSTRAINT central_inbox_source_fields
        CHECK (source_role IN ('edge', 'device') AND source_id <> '')
);

CREATE INDEX central_inbox_pending_idx
    ON central_inbox (tenant_id, received_at)
    WHERE processed_at IS NULL;
