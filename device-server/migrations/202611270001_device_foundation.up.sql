CREATE TABLE device_identity (
    tenant_id UUID NOT NULL,
    edge_id UUID NOT NULL,
    device_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    public_key_fingerprint TEXT,
    activated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at TIMESTAMPTZ,
    CONSTRAINT device_identity_pk PRIMARY KEY (tenant_id, edge_id, device_id),
    CONSTRAINT device_identity_tenant_key_unique UNIQUE (tenant_id, stable_key),
    CONSTRAINT device_identity_tenant_device_unique UNIQUE (tenant_id, device_id),
    CONSTRAINT device_identity_stable_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key)),
    CONSTRAINT device_identity_lifecycle
        CHECK (revoked_at IS NULL OR revoked_at >= activated_at)
);

CREATE TABLE device_actuators (
    tenant_id UUID NOT NULL,
    device_id UUID NOT NULL,
    actuator_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    retired_at TIMESTAMPTZ,
    CONSTRAINT device_actuators_identity_fk
        FOREIGN KEY (tenant_id, device_id)
        REFERENCES device_identity(tenant_id, device_id) ON DELETE RESTRICT,
    CONSTRAINT device_actuators_tenant_key_pk
        PRIMARY KEY (tenant_id, device_id, actuator_key),
    CONSTRAINT device_actuators_key_format
        CHECK (actuator_key <> '' AND actuator_key = BTRIM(actuator_key)),
    CONSTRAINT device_actuators_lifecycle
        CHECK (retired_at IS NULL OR retired_at >= created_at)
);

CREATE TABLE device_local_state (
    tenant_id UUID NOT NULL,
    device_id UUID NOT NULL,
    state_key TEXT NOT NULL,
    state_value JSONB NOT NULL,
    state_version BIGINT NOT NULL,
    observed_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT device_local_state_identity_fk
        FOREIGN KEY (tenant_id, device_id)
        REFERENCES device_identity(tenant_id, device_id) ON DELETE RESTRICT,
    CONSTRAINT device_local_state_pk
        PRIMARY KEY (tenant_id, device_id, state_key),
    CONSTRAINT device_local_state_key_format
        CHECK (state_key <> '' AND state_key = BTRIM(state_key)),
    CONSTRAINT device_local_state_version
        CHECK (state_version >= 0)
);

CREATE TABLE device_actuator_state (
    tenant_id UUID NOT NULL,
    device_id UUID NOT NULL,
    actuator_key TEXT NOT NULL,
    position_or_output JSONB NOT NULL,
    state_version BIGINT NOT NULL,
    physical_feedback_at TIMESTAMPTZ,
    observed_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT device_actuator_state_actuator_fk
        FOREIGN KEY (tenant_id, device_id, actuator_key)
        REFERENCES device_actuators(tenant_id, device_id, actuator_key) ON DELETE RESTRICT,
    CONSTRAINT device_actuator_state_pk
        PRIMARY KEY (tenant_id, device_id, actuator_key),
    CONSTRAINT device_actuator_state_version
        CHECK (state_version >= 0)
);

CREATE TABLE device_commands (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    device_id UUID NOT NULL,
    actuator_key TEXT NOT NULL,
    status TEXT NOT NULL,
    payload JSONB NOT NULL,
    reserved_at TIMESTAMPTZ,
    execution_started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    physical_feedback_at TIMESTAMPTZ,
    reconciliation_required BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT device_commands_actuator_tenant_fk
        FOREIGN KEY (tenant_id, device_id, actuator_key)
        REFERENCES device_actuators(tenant_id, device_id, actuator_key) ON DELETE RESTRICT,
    CONSTRAINT device_commands_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT device_commands_status
        CHECK (status IN ('reserved', 'executing', 'succeeded', 'failed', 'cancelled', 'indeterminate')),
    CONSTRAINT device_commands_success_feedback
        CHECK (status <> 'succeeded' OR physical_feedback_at IS NOT NULL),
    CONSTRAINT device_commands_indeterminate_reconciliation
        CHECK (status <> 'indeterminate' OR reconciliation_required = TRUE),
    CONSTRAINT device_commands_lifecycle
        CHECK (
            reserved_at IS NULL OR
            execution_started_at IS NULL OR
            execution_started_at >= reserved_at
        )
);

CREATE UNIQUE INDEX device_commands_one_active_per_actuator_idx
    ON device_commands (tenant_id, device_id, actuator_key)
    WHERE status IN ('reserved', 'executing');

CREATE TABLE device_outbox (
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
    CONSTRAINT device_outbox_tenant_dedup_unique UNIQUE (tenant_id, dedup_key),
    CONSTRAINT device_outbox_attempt_count CHECK (attempt_count >= 0),
    CONSTRAINT device_outbox_event_fields
        CHECK (event_type <> '' AND aggregate_type <> '')
);

CREATE INDEX device_outbox_pending_idx
    ON device_outbox (tenant_id, created_at)
    WHERE published_at IS NULL;

CREATE TABLE device_inbox (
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
    CONSTRAINT device_inbox_tenant_event_unique UNIQUE (tenant_id, event_id),
    CONSTRAINT device_inbox_source_fields
        CHECK (source_role IN ('central', 'edge') AND source_id <> '')
);

CREATE INDEX device_inbox_pending_idx
    ON device_inbox (tenant_id, received_at)
    WHERE processed_at IS NULL;
