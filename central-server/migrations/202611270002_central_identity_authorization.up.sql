CREATE TABLE central_users (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    account_status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    disabled_at TIMESTAMPTZ,
    CONSTRAINT central_users_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES central_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT central_users_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT central_users_tenant_key_unique UNIQUE (tenant_id, stable_key),
    CONSTRAINT central_users_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key)),
    CONSTRAINT central_users_status
        CHECK (account_status IN ('active', 'disabled', 'locked'))
);

CREATE INDEX central_users_status_idx
    ON central_users (tenant_id, account_status, updated_at);

CREATE TABLE central_roles (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT central_roles_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES central_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT central_roles_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT central_roles_tenant_key_unique UNIQUE (tenant_id, stable_key),
    CONSTRAINT central_roles_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key))
);

CREATE TABLE central_permissions (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    stable_key TEXT NOT NULL,
    description TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT central_permissions_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES central_tenants(id) ON DELETE RESTRICT,
    CONSTRAINT central_permissions_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT central_permissions_tenant_key_unique UNIQUE (tenant_id, stable_key),
    CONSTRAINT central_permissions_key_format
        CHECK (stable_key <> '' AND stable_key = BTRIM(stable_key))
);

CREATE TABLE central_role_permissions (
    tenant_id UUID NOT NULL,
    role_id UUID NOT NULL,
    permission_id UUID NOT NULL,
    granted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at TIMESTAMPTZ,
    CONSTRAINT central_role_permissions_role_fk
        FOREIGN KEY (tenant_id, role_id)
        REFERENCES central_roles(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_role_permissions_permission_fk
        FOREIGN KEY (tenant_id, permission_id)
        REFERENCES central_permissions(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_role_permissions_pk
        PRIMARY KEY (tenant_id, role_id, permission_id)
);

CREATE INDEX central_role_permissions_active_idx
    ON central_role_permissions (tenant_id, role_id)
    WHERE revoked_at IS NULL;

CREATE TABLE central_user_roles (
    tenant_id UUID NOT NULL,
    user_id UUID NOT NULL,
    role_id UUID NOT NULL,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at TIMESTAMPTZ,
    CONSTRAINT central_user_roles_user_fk
        FOREIGN KEY (tenant_id, user_id)
        REFERENCES central_users(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_user_roles_role_fk
        FOREIGN KEY (tenant_id, role_id)
        REFERENCES central_roles(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_user_roles_pk
        PRIMARY KEY (tenant_id, user_id, role_id)
);

CREATE INDEX central_user_roles_active_idx
    ON central_user_roles (tenant_id, user_id)
    WHERE revoked_at IS NULL;

CREATE TABLE central_sessions (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    user_id UUID NOT NULL,
    token_hash TEXT NOT NULL,
    resource_context JSONB NOT NULL DEFAULT '{}'::JSONB,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    last_seen_at TIMESTAMPTZ,
    CONSTRAINT central_sessions_user_tenant_fk
        FOREIGN KEY (tenant_id, user_id)
        REFERENCES central_users(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_sessions_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT central_sessions_token_hash_unique UNIQUE (tenant_id, token_hash),
    CONSTRAINT central_sessions_token_hash_format
        CHECK (token_hash <> '' AND token_hash = BTRIM(token_hash)),
    CONSTRAINT central_sessions_lifecycle
        CHECK (expires_at > issued_at),
    CONSTRAINT central_sessions_revocation_lifecycle
        CHECK (revoked_at IS NULL OR revoked_at >= issued_at)
);

CREATE INDEX central_sessions_active_idx
    ON central_sessions (tenant_id, user_id, expires_at)
    WHERE revoked_at IS NULL;

CREATE TABLE central_offline_grants (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    user_id UUID NOT NULL,
    grant_id UUID NOT NULL,
    issuer_key_id TEXT NOT NULL,
    subject_key TEXT NOT NULL,
    scope JSONB NOT NULL,
    issued_at TIMESTAMPTZ NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    signature_payload_digest TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT central_offline_grants_user_tenant_fk
        FOREIGN KEY (tenant_id, user_id)
        REFERENCES central_users(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT central_offline_grants_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT central_offline_grants_grant_id_unique UNIQUE (tenant_id, grant_id),
    CONSTRAINT central_offline_grants_key_format
        CHECK (issuer_key_id <> '' AND issuer_key_id = BTRIM(issuer_key_id)),
    CONSTRAINT central_offline_grants_subject_format
        CHECK (subject_key <> '' AND subject_key = BTRIM(subject_key)),
    CONSTRAINT central_offline_grants_digest_format
        CHECK (signature_payload_digest <> ''),
    CONSTRAINT central_offline_grants_lifecycle
        CHECK (expires_at > issued_at),
    CONSTRAINT central_offline_grants_revocation_lifecycle
        CHECK (revoked_at IS NULL OR revoked_at >= issued_at)
);

CREATE INDEX central_offline_grants_active_idx
    ON central_offline_grants (tenant_id, user_id, expires_at)
    WHERE revoked_at IS NULL;
