INSERT INTO edge_projected_tenants (id, stable_key, display_name)
VALUES ('11111111-1111-1111-1111-111111111111', 'tenant-test', 'Tenant Test');

INSERT INTO edge_identity (tenant_id, edge_id, stable_key, display_name)
VALUES ('11111111-1111-1111-1111-111111111111', '22222222-2222-2222-2222-222222222222', 'edge-test', 'Edge Test');

INSERT INTO edge_projected_sites (id, tenant_id, stable_key, display_name)
VALUES ('33333333-3333-3333-3333-333333333333', '11111111-1111-1111-1111-111111111111', 'site-test', 'Site Test');

INSERT INTO edge_projected_devices (id, tenant_id, site_id, owning_edge_id, stable_key, display_name)
VALUES ('44444444-4444-4444-4444-444444444444', '11111111-1111-1111-1111-111111111111', '33333333-3333-3333-3333-333333333333', '22222222-2222-2222-2222-222222222222', 'device-test', 'Device Test');

INSERT INTO edge_permission_projection_principals (tenant_id, user_id, stable_key)
VALUES ('11111111-1111-1111-1111-111111111111', 'aaaaaaa1-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'operator-test');

INSERT INTO edge_permission_projection_grants (
    id, tenant_id, user_id, permission_key, resource_type, resource_id,
    permission_version, source_event_id, granted_at, expires_at
) VALUES (
    'bbbbbbb1-bbbb-bbbb-bbbb-bbbbbbbbbbbb',
    '11111111-1111-1111-1111-111111111111',
    'aaaaaaa1-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'actuator.command', 'actuator',
    '44444444-4444-4444-4444-444444444444', 1,
    'ccccccc1-cccc-cccc-cccc-cccccccccccc', '2026-11-27 00:00:00+00', '2026-11-28 00:00:00+00'
);

DO $$
BEGIN
    BEGIN
        INSERT INTO edge_permission_projection_grants (
            id, tenant_id, user_id, permission_key, resource_type, resource_id,
            permission_version, source_event_id, granted_at
        ) VALUES (
            'bbbbbbb2-bbbb-bbbb-bbbb-bbbbbbbbbbbb',
            '11111111-1111-1111-1111-111111111111',
            'aaaaaaa1-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'actuator.command', 'actuator',
            '44444444-4444-4444-4444-444444444444', 2,
            'ccccccc2-cccc-cccc-cccc-cccccccccccc', '2026-11-27 00:01:00+00'
        );
        RAISE EXCEPTION 'duplicate active permission projection was not enforced';
    EXCEPTION
        WHEN unique_violation THEN NULL;
    END;
END;
$$;

INSERT INTO edge_command_projections (
    id, tenant_id, device_id, actuator_key, status, payload
) VALUES (
    'ddddddd1-dddd-dddd-dddd-dddddddddddd',
    '11111111-1111-1111-1111-111111111111',
    '44444444-4444-4444-4444-444444444444', 'valve-1', 'reserved', '{}'::JSONB
);

DO $$
BEGIN
    BEGIN
        INSERT INTO edge_command_projections (
            id, tenant_id, device_id, actuator_key, status, payload
        ) VALUES (
            'ddddddd2-dddd-dddd-dddd-dddddddddddd',
            '11111111-1111-1111-1111-111111111111',
            '44444444-4444-4444-4444-444444444444', 'valve-1', 'executing', '{}'::JSONB
        );
        RAISE EXCEPTION 'duplicate active edge command was not enforced';
    EXCEPTION
        WHEN unique_violation THEN NULL;
    END;
END;
$$;
