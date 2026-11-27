CREATE TABLE edge_telemetry_samples (
    tenant_id UUID NOT NULL,
    edge_id UUID NOT NULL,
    device_id UUID NOT NULL,
    sensor_id UUID NOT NULL,
    event_id UUID NOT NULL,
    sequence BIGINT NOT NULL,
    sampled_at TIMESTAMPTZ NOT NULL,
    ingested_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    value DOUBLE PRECISION NOT NULL,
    unit TEXT NOT NULL,
    quality TEXT NOT NULL,
    schema_version INTEGER NOT NULL,
    CONSTRAINT edge_telemetry_samples_edge_fk
        FOREIGN KEY (tenant_id, edge_id)
        REFERENCES edge_identity(tenant_id, edge_id) ON DELETE RESTRICT,
    CONSTRAINT edge_telemetry_samples_device_fk
        FOREIGN KEY (tenant_id, device_id)
        REFERENCES edge_projected_devices(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT edge_telemetry_samples_event_unique
        UNIQUE (tenant_id, event_id),
    CONSTRAINT edge_telemetry_samples_device_sensor_sequence_unique
        UNIQUE (tenant_id, device_id, sensor_id, sequence),
    CONSTRAINT edge_telemetry_samples_sequence
        CHECK (sequence >= 0),
    CONSTRAINT edge_telemetry_samples_schema_version
        CHECK (schema_version >= 1),
    CONSTRAINT edge_telemetry_samples_unit_format
        CHECK (unit <> '' AND unit = BTRIM(unit)),
    CONSTRAINT edge_telemetry_samples_quality_format
        CHECK (quality <> '' AND quality = BTRIM(quality))
);

CREATE INDEX edge_telemetry_samples_range_idx
    ON edge_telemetry_samples (
        tenant_id,
        edge_id,
        device_id,
        sensor_id,
        sampled_at DESC,
        sequence DESC
    );

CREATE TABLE edge_latest_sensor_state (
    tenant_id UUID NOT NULL,
    edge_id UUID NOT NULL,
    device_id UUID NOT NULL,
    sensor_id UUID NOT NULL,
    event_id UUID NOT NULL,
    sequence BIGINT NOT NULL,
    sampled_at TIMESTAMPTZ NOT NULL,
    ingested_at TIMESTAMPTZ NOT NULL,
    value DOUBLE PRECISION NOT NULL,
    unit TEXT NOT NULL,
    quality TEXT NOT NULL,
    schema_version INTEGER NOT NULL,
    CONSTRAINT edge_latest_sensor_state_pk
        PRIMARY KEY (tenant_id, edge_id, device_id, sensor_id),
    CONSTRAINT edge_latest_sensor_state_edge_fk
        FOREIGN KEY (tenant_id, edge_id)
        REFERENCES edge_identity(tenant_id, edge_id) ON DELETE RESTRICT,
    CONSTRAINT edge_latest_sensor_state_device_fk
        FOREIGN KEY (tenant_id, device_id)
        REFERENCES edge_projected_devices(tenant_id, id) ON DELETE RESTRICT,
    CONSTRAINT edge_latest_sensor_state_sequence
        CHECK (sequence >= 0),
    CONSTRAINT edge_latest_sensor_state_schema_version
        CHECK (schema_version >= 1),
    CONSTRAINT edge_latest_sensor_state_unit_format
        CHECK (unit <> '' AND unit = BTRIM(unit)),
    CONSTRAINT edge_latest_sensor_state_quality_format
        CHECK (quality <> '' AND quality = BTRIM(quality))
);

CREATE INDEX edge_latest_sensor_state_device_sensor_idx
    ON edge_latest_sensor_state (tenant_id, device_id, sensor_id);
