ALTER TABLE device_outbox
    ADD COLUMN event_id UUID NOT NULL DEFAULT gen_random_uuid(),
    ADD COLUMN ack_state TEXT NOT NULL DEFAULT 'pending',
    ADD COLUMN first_attempt_at TIMESTAMPTZ,
    ADD COLUMN last_attempt_at TIMESTAMPTZ,
    ADD COLUMN next_retry_at TIMESTAMPTZ,
    ADD COLUMN max_delivery_attempts INTEGER NOT NULL DEFAULT 8,
    ADD COLUMN poison_state BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN poison_at TIMESTAMPTZ,
    ADD COLUMN aggregate_version BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN source_version BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN conflict_state TEXT NOT NULL DEFAULT 'none',
    ADD COLUMN conflict_reason TEXT,
    ADD CONSTRAINT device_outbox_tenant_event_unique UNIQUE (tenant_id, event_id),
    ADD CONSTRAINT device_outbox_ack_state
        CHECK (ack_state IN ('pending', 'delivered', 'acked', 'retry_wait', 'failed', 'poison')),
    ADD CONSTRAINT device_outbox_delivery_attempts CHECK (attempt_count >= 0 AND max_delivery_attempts >= 1),
    ADD CONSTRAINT device_outbox_poison_lifecycle
        CHECK ((poison_state = FALSE AND poison_at IS NULL)
            OR (poison_state = TRUE AND poison_at IS NOT NULL)),
    ADD CONSTRAINT device_outbox_retry_lifecycle
        CHECK (poison_state = FALSE OR next_retry_at IS NULL),
    ADD CONSTRAINT device_outbox_versions
        CHECK (aggregate_version >= 0 AND source_version >= 0),
    ADD CONSTRAINT device_outbox_conflict_state
        CHECK (conflict_state IN ('none', 'detected', 'resolved', 'discarded'));

CREATE INDEX device_outbox_retry_idx
    ON device_outbox (tenant_id, next_retry_at)
    WHERE published_at IS NULL AND poison_state = FALSE;

CREATE INDEX device_outbox_poison_idx
    ON device_outbox (tenant_id, poison_at)
    WHERE poison_state = TRUE;

ALTER TABLE device_inbox
    ADD COLUMN delivery_attempt_count INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN ack_state TEXT NOT NULL DEFAULT 'pending',
    ADD COLUMN first_attempt_at TIMESTAMPTZ,
    ADD COLUMN last_attempt_at TIMESTAMPTZ,
    ADD COLUMN next_retry_at TIMESTAMPTZ,
    ADD COLUMN max_delivery_attempts INTEGER NOT NULL DEFAULT 8,
    ADD COLUMN poison_state BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN poison_at TIMESTAMPTZ,
    ADD COLUMN aggregate_version BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN source_version BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN conflict_state TEXT NOT NULL DEFAULT 'none',
    ADD COLUMN conflict_reason TEXT,
    ADD CONSTRAINT device_inbox_delivery_attempts
        CHECK (delivery_attempt_count >= 0 AND max_delivery_attempts >= 1),
    ADD CONSTRAINT device_inbox_ack_state
        CHECK (ack_state IN ('pending', 'processing', 'processed', 'retry_wait', 'failed', 'poison')),
    ADD CONSTRAINT device_inbox_poison_lifecycle
        CHECK ((poison_state = FALSE AND poison_at IS NULL)
            OR (poison_state = TRUE AND poison_at IS NOT NULL)),
    ADD CONSTRAINT device_inbox_retry_lifecycle
        CHECK (poison_state = FALSE OR next_retry_at IS NULL),
    ADD CONSTRAINT device_inbox_versions
        CHECK (aggregate_version >= 0 AND source_version >= 0),
    ADD CONSTRAINT device_inbox_conflict_state
        CHECK (conflict_state IN ('none', 'detected', 'resolved', 'discarded'));

CREATE INDEX device_inbox_retry_idx
    ON device_inbox (tenant_id, next_retry_at)
    WHERE processed_at IS NULL AND poison_state = FALSE;

CREATE INDEX device_inbox_poison_idx
    ON device_inbox (tenant_id, poison_at)
    WHERE poison_state = TRUE;
