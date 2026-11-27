INSERT INTO device_identity (
    tenant_id, edge_id, device_id, stable_key
) VALUES (
    '11111111-1111-1111-1111-111111111111',
    '22222222-2222-2222-2222-222222222222',
    '44444444-4444-4444-4444-444444444444', 'device-test'
);

INSERT INTO device_actuators (
    tenant_id, device_id, actuator_key, display_name
) VALUES (
    '11111111-1111-1111-1111-111111111111',
    '44444444-4444-4444-4444-444444444444', 'valve-1', 'Valve 1'
);

INSERT INTO device_offline_grants (
    id, tenant_id, device_id, grant_id, issuer_key_id, subject_key,
    scope, issued_at, expires_at, signature_payload_digest
) VALUES (
    'bbbbbbb1-bbbb-bbbb-bbbb-bbbbbbbbbbbb',
    '11111111-1111-1111-1111-111111111111',
    '44444444-4444-4444-4444-444444444444',
    'ccccccc1-cccc-cccc-cccc-cccccccccccc', 'key-2026-01', 'operator-test',
    '{"actuators":["valve-1"]}'::JSONB,
    '2026-11-27 00:00:00+00', '2026-11-28 00:00:00+00', 'test-digest'
);

INSERT INTO device_local_sessions (
    id, tenant_id, device_id, grant_id, subject_key, token_hash,
    issued_at, expires_at
) VALUES (
    'ddddddd1-dddd-dddd-dddd-dddddddddddd',
    '11111111-1111-1111-1111-111111111111',
    '44444444-4444-4444-4444-444444444444',
    'ccccccc1-cccc-cccc-cccc-cccccccccccc', 'operator-test', 'session-digest',
    '2026-11-27 00:00:00+00', '2026-11-27 01:00:00+00'
);

DO $$
BEGIN
    BEGIN
        INSERT INTO device_offline_grants (
            id, tenant_id, device_id, grant_id, issuer_key_id, subject_key,
            scope, issued_at, expires_at, signature_payload_digest
        ) VALUES (
            'bbbbbbb2-bbbb-bbbb-bbbb-bbbbbbbbbbbb',
            '11111111-1111-1111-1111-111111111111',
            '44444444-4444-4444-4444-444444444444',
            'ccccccc2-cccc-cccc-cccc-cccccccccccc', 'key-2026-01', 'operator-test',
            '{}'::JSONB, '2026-11-27 00:10:00+00', '2026-11-27 00:09:00+00', 'test-digest'
        );
        RAISE EXCEPTION 'expired device grant lifecycle constraint was not enforced';
    EXCEPTION
        WHEN check_violation THEN NULL;
    END;
END;
$$;

INSERT INTO device_commands (
    id, tenant_id, device_id, actuator_key, status, payload
) VALUES (
    'eeeeeee1-eeee-eeee-eeee-eeeeeeeeeeee',
    '11111111-1111-1111-1111-111111111111',
    '44444444-4444-4444-4444-444444444444', 'valve-1', 'reserved', '{}'::JSONB
);

DO $$
BEGIN
    BEGIN
        INSERT INTO device_commands (
            id, tenant_id, device_id, actuator_key, status, payload
        ) VALUES (
            'eeeeeee2-eeee-eeee-eeee-eeeeeeeeeeee',
            '11111111-1111-1111-1111-111111111111',
            '44444444-4444-4444-4444-444444444444', 'valve-1', 'executing', '{}'::JSONB
        );
        RAISE EXCEPTION 'duplicate active device command was not enforced';
    EXCEPTION
        WHEN unique_violation THEN NULL;
    END;
END;
$$;

INSERT INTO device_outbox (
    id, tenant_id, event_id, dedup_key, event_type, aggregate_type, aggregate_id,
    payload, attempt_count, ack_state, aggregate_version, source_version
) VALUES (
    'fffffff1-ffff-ffff-ffff-ffffffffffff',
    '11111111-1111-1111-1111-111111111111',
    '99999991-9999-9999-9999-999999999999', 'physical-state-1',
    'device.state.updated', 'device', '44444444-4444-4444-4444-444444444444',
    '{}'::JSONB, 1, 'delivered', 1, 1
);

DO $$
BEGIN
    BEGIN
        INSERT INTO device_outbox (
            id, tenant_id, event_id, dedup_key, event_type, aggregate_type, aggregate_id, payload
        ) VALUES (
            'fffffff2-ffff-ffff-ffff-ffffffffffff',
            '11111111-1111-1111-1111-111111111111',
            '99999991-9999-9999-9999-999999999999', 'physical-state-duplicate',
            'device.state.updated', 'device', '44444444-4444-4444-4444-444444444444', '{}'::JSONB
        );
        RAISE EXCEPTION 'duplicate Device event_id was not enforced';
    EXCEPTION
        WHEN unique_violation THEN NULL;
    END;
END;
$$;

INSERT INTO device_inbox (
    id, tenant_id, event_id, source_role, source_id, event_type, payload,
    delivery_attempt_count, ack_state, poison_state, poison_at,
    aggregate_version, source_version
) VALUES (
    '88888881-8888-8888-8888-888888888888',
    '11111111-1111-1111-1111-111111111111',
    '77777771-7777-7777-7777-777777777777', 'edge', 'edge-test',
    'command.issued', '{}'::JSONB, 8, 'poison', TRUE,
    '2026-11-27 00:05:00+00', 1, 1
);
