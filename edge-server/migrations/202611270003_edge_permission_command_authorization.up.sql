CREATE TABLE edge_permission_projection_principals (
    tenant_id UUID NOT NULL,
    user_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    account_status TEXT NOT NULL DEFAULT 'active',
    projected_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT edge_permission_principals_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES edge_projected_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT edge_permission_principals_pk PRIMARY KEY (tenant_id, user_id),
    CONSTRAINT edge_permission_principals_tenant_key_unique UNIQUE (tenant_id, stable_key),
    CONSTRAINT edge_permission_principals_status
        CHECK (account_status IN ('active', 'disabled', 'locked')),
    CONSTRAINT edge_permission_principals_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key))
);

CREATE TABLE edge_permission_projection_grants (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    user_id UUID NOT NULL,
    permission_key TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    resource_id UUID,
    permission_version BIGINT NOT NULL,
    source_event_id UUID NOT NULL,
    granted_at TIMESTAMPTZ NOT NULL,
    expires_at TIMESTAMPTZ,
    revoked_at TIMESTAMPTZ,
    projected_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT edge_permission_grants_principal_fk
        FOREIGN KEY (tenant_id, user_id)
        REFERENCES edge_permission_projection_principals(tenant_id, user_id) ON DELETE RESTRICT,
    CONSTRAINT edge_permission_grants_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT edge_permission_grants_event_version_unique
        UNIQUE (tenant_id, source_event_id, permission_version),
    CONSTRAINT edge_permission_grants_permission_format
        CHECK (permission_key <> '' AND permission_key = BTRIM(permission_key)),
    CONSTRAINT edge_permission_grants_resource_format
        CHECK (resource_type <> '' AND resource_type = BTRIM(resource_type)),
    CONSTRAINT edge_permission_grants_version
        CHECK (permission_version >= 1),
    CONSTRAINT edge_permission_grants_expiry
        CHECK (expires_at IS NULL OR expires_at > granted_at),
    CONSTRAINT edge_permission_grants_revocation
        CHECK (revoked_at IS NULL OR revoked_at >= granted_at)
);

CREATE UNIQUE INDEX edge_permission_grants_current_key_idx
    ON edge_permission_projection_grants
        (tenant_id, user_id, permission_key, resource_type, resource_id)
    WHERE revoked_at IS NULL;

CREATE INDEX edge_permission_grants_pending_revoke_idx
    ON edge_permission_projection_grants (tenant_id, user_id, expires_at)
    WHERE revoked_at IS NULL AND expires_at IS NOT NULL;

ALTER TABLE edge_command_projections
    ADD COLUMN issuer_user_id UUID,
    ADD COLUMN idempotency_key TEXT,
    ADD COLUMN correlation_id UUID,
    ADD COLUMN expires_at TIMESTAMPTZ,
    ADD CONSTRAINT edge_command_idempotency_format
        CHECK (idempotency_key IS NULL OR (idempotency_key <> '' AND idempotency_key = BTRIM(idempotency_key))),
    ADD CONSTRAINT edge_command_expiry
        CHECK (expires_at IS NULL OR expires_at >= issued_at);

CREATE UNIQUE INDEX edge_command_idempotency_unique_idx
    ON edge_command_projections (tenant_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;
