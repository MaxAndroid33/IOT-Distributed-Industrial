CREATE TABLE device_offline_grants (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    device_id UUID NOT NULL,
    grant_id UUID NOT NULL,
    issuer_key_id TEXT NOT NULL,
    subject_key TEXT NOT NULL,
    scope JSONB NOT NULL,
    issued_at TIMESTAMPTZ NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    signature_payload_digest TEXT NOT NULL,
    last_verified_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT device_offline_grants_identity_fk
        FOREIGN KEY (tenant_id, device_id)
        REFERENCES device_identity(tenant_id, device_id) ON DELETE RESTRICT,
    CONSTRAINT device_offline_grants_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT device_offline_grants_grant_id_unique UNIQUE (tenant_id, grant_id),
    CONSTRAINT device_offline_grants_tenant_device_grant_unique UNIQUE (tenant_id, device_id, grant_id),
    CONSTRAINT device_offline_grants_key_format
        CHECK (issuer_key_id <> '' AND issuer_key_id = BTRIM(issuer_key_id)),
    CONSTRAINT device_offline_grants_subject_format
        CHECK (subject_key <> '' AND subject_key = BTRIM(subject_key)),
    CONSTRAINT device_offline_grants_digest_format
        CHECK (signature_payload_digest <> ''),
    CONSTRAINT device_offline_grants_lifecycle
        CHECK (expires_at > issued_at),
    CONSTRAINT device_offline_grants_revocation_lifecycle
        CHECK (revoked_at IS NULL OR revoked_at >= issued_at)
);

CREATE INDEX device_offline_grants_active_idx
    ON device_offline_grants (tenant_id, device_id, expires_at)
    WHERE revoked_at IS NULL;

CREATE TABLE device_local_sessions (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    device_id UUID NOT NULL,
    grant_id UUID NOT NULL,
    subject_key TEXT NOT NULL,
    token_hash TEXT NOT NULL,
    resource_context JSONB NOT NULL DEFAULT '{}'::JSONB,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    last_seen_at TIMESTAMPTZ,
    CONSTRAINT device_local_sessions_grant_fk
        FOREIGN KEY (tenant_id, device_id, grant_id)
        REFERENCES device_offline_grants(tenant_id, device_id, grant_id) ON DELETE RESTRICT,
    CONSTRAINT device_local_sessions_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT device_local_sessions_token_hash_unique UNIQUE (tenant_id, token_hash),
    CONSTRAINT device_local_sessions_subject_format
        CHECK (subject_key <> '' AND subject_key = BTRIM(subject_key)),
    CONSTRAINT device_local_sessions_token_format
        CHECK (token_hash <> '' AND token_hash = BTRIM(token_hash)),
    CONSTRAINT device_local_sessions_lifecycle
        CHECK (expires_at > issued_at),
    CONSTRAINT device_local_sessions_revocation
        CHECK (revoked_at IS NULL OR revoked_at >= issued_at)
);

CREATE INDEX device_local_sessions_active_idx
    ON device_local_sessions (tenant_id, device_id, expires_at)
    WHERE revoked_at IS NULL;

ALTER TABLE device_commands
    ADD COLUMN issuer_user_id UUID,
    ADD COLUMN idempotency_key TEXT,
    ADD COLUMN correlation_id UUID,
    ADD COLUMN expires_at TIMESTAMPTZ,
    ADD CONSTRAINT device_commands_idempotency_format
        CHECK (idempotency_key IS NULL OR (idempotency_key <> '' AND idempotency_key = BTRIM(idempotency_key))),
    ADD CONSTRAINT device_commands_expiry
        CHECK (expires_at IS NULL OR expires_at >= created_at);

CREATE UNIQUE INDEX device_commands_idempotency_unique_idx
    ON device_commands (tenant_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;

ALTER TABLE device_commands
    ADD CONSTRAINT device_commands_tenant_device_id_unique
        UNIQUE (tenant_id, device_id, id);

CREATE TABLE device_command_results (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    device_id UUID NOT NULL,
    command_id UUID NOT NULL,
    result_status TEXT NOT NULL,
    correlation_id UUID,
    physical_feedback_at TIMESTAMPTZ,
    physical_feedback JSONB,
    mismatch_reason TEXT,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    outbox_event_id UUID,
    CONSTRAINT device_command_results_command_fk
        FOREIGN KEY (tenant_id, device_id, command_id)
        REFERENCES device_commands(tenant_id, device_id, id) ON DELETE RESTRICT,
    CONSTRAINT device_command_results_tenant_id_unique UNIQUE (tenant_id, id),
    CONSTRAINT device_command_results_command_unique UNIQUE (tenant_id, command_id),
    CONSTRAINT device_command_results_status
        CHECK (result_status IN ('succeeded', 'failed', 'cancelled', 'indeterminate')),
    CONSTRAINT device_command_results_success_feedback
        CHECK (result_status <> 'succeeded' OR physical_feedback_at IS NOT NULL),
    CONSTRAINT device_command_results_indeterminate
        CHECK (result_status <> 'indeterminate' OR mismatch_reason IS NOT NULL)
);

CREATE INDEX device_command_results_pending_outbox_idx
    ON device_command_results (tenant_id, recorded_at)
    WHERE outbox_event_id IS NULL;
