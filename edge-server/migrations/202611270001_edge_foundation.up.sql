CREATE TABLE edge_identity (
    tenant_id UUID NOT NULL,
    edge_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    public_key_fingerprint TEXT,
    activated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT edge_identity_pk PRIMARY KEY (tenant_id, edge_id),
    CONSTRAINT edge_identity_tenant_key_unique UNIQUE (tenant_id, stable_key),
    CONSTRAINT edge_identity_stable_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key))
);

CREATE TABLE edge_projected_tenants (
    id UUID PRIMARY KEY,
    stable_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    projected_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT edge_projected_tenants_key_unique UNIQUE (stable_key),
    CONSTRAINT edge_projected_tenants_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key))
);

CREATE TABLE edge_projected_sites (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    projected_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT edge_projected_sites_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES edge_projected_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT edge_projected_sites_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT edge_projected_sites_tenant_key_unique UNIQUE (tenant_id, stable_key),
    CONSTRAINT edge_projected_sites_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key))
);

CREATE TABLE edge_projected_devices (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    site_id UUID NOT NULL,
    owning_edge_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    physical_state_version BIGINT NOT NULL DEFAULT 0,
    projected_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at TIMESTAMPTZ,
    CONSTRAINT edge_projected_devices_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES edge_projected_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT edge_projected_devices_site_tenant_fk
        FOREIGN KEY (tenant_id, site_id) REFERENCES edge_projected_sites(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT edge_projected_devices_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT edge_projected_devices_tenant_key_unique UNIQUE (tenant_id, stable_key),
    CONSTRAINT edge_projected_devices_active_owner
        CHECK (owning_edge_id <> '00000000-0000-0000-0000-000000000000'),
    CONSTRAINT edge_projected_devices_state_version
        CHECK (physical_state_version >= 0),
    CONSTRAINT edge_projected_devices_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key))
);

CREATE INDEX edge_projected_devices_owner_idx
    ON edge_projected_devices (tenant_id, owning_edge_id)
    WHERE revoked_at IS NULL;

CREATE TABLE edge_command_projections (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    device_id UUID NOT NULL,
    actuator_key TEXT NOT NULL,
    status TEXT NOT NULL,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    reconciled_at TIMESTAMPTZ,
    physical_feedback_at TIMESTAMPTZ,
    payload JSONB NOT NULL,
    CONSTRAINT edge_command_device_tenant_fk
        FOREIGN KEY (tenant_id, device_id)
        REFERENCES edge_projected_devices(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT edge_command_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT edge_command_status
        CHECK (status IN ('reserved', 'executing', 'succeeded', 'failed', 'cancelled', 'indeterminate')),
    CONSTRAINT edge_command_success_feedback
        CHECK (status <> 'succeeded' OR physical_feedback_at IS NOT NULL),
    CONSTRAINT edge_command_actuator_format
        CHECK (actuator_key <> '' AND actuator_key = BTRIM(actuator_key))
);

CREATE UNIQUE INDEX edge_command_one_active_per_actuator_idx
    ON edge_command_projections (tenant_id, device_id, actuator_key)
    WHERE status IN ('reserved', 'executing');

CREATE TABLE edge_outbox (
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
    CONSTRAINT edge_outbox_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES edge_projected_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT edge_outbox_tenant_dedup_unique UNIQUE (tenant_id, dedup_key),
    CONSTRAINT edge_outbox_attempt_count CHECK (attempt_count >= 0),
    CONSTRAINT edge_outbox_event_fields
        CHECK (event_type <> '' AND aggregate_type <> '')
);

CREATE INDEX edge_outbox_pending_idx
    ON edge_outbox (tenant_id, created_at)
    WHERE published_at IS NULL;

CREATE TABLE edge_inbox (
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
    CONSTRAINT edge_inbox_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES edge_projected_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT edge_inbox_tenant_event_unique UNIQUE (tenant_id, event_id),
    CONSTRAINT edge_inbox_source_fields
        CHECK (source_role IN ('central', 'device') AND source_id <> '')
);

CREATE INDEX edge_inbox_pending_idx
    ON edge_inbox (tenant_id, received_at)
    WHERE processed_at IS NULL;
