INSERT INTO central_tenants (id, stable_key, display_name)
VALUES ('11111111-1111-1111-1111-111111111111', 'tenant-test', 'Tenant Test');

INSERT INTO central_users (id, tenant_id, stable_key, display_name)
VALUES ('aaaaaaa1-aaaa-aaaa-aaaa-aaaaaaaaaaaa', '11111111-1111-1111-1111-111111111111', 'operator-test', 'Operator Test');

DO $$
BEGIN
    BEGIN
        INSERT INTO central_offline_grants (
            id, tenant_id, user_id, grant_id, issuer_key_id, subject_key,
            scope, issued_at, expires_at, signature_payload_digest
        ) VALUES (
            'bbbbbbb1-bbbb-bbbb-bbbb-bbbbbbbbbbbb',
            '11111111-1111-1111-1111-111111111111',
            'aaaaaaa1-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
            'ccccccc1-cccc-cccc-cccc-cccccccccccc',
            'key-2026-01', 'operator-test', '{"sites":["*"]}'::JSONB,
            '2026-11-27 00:10:00+00', '2026-11-27 00:09:00+00', 'test-digest'
        );
        RAISE EXCEPTION 'expired grant lifecycle constraint was not enforced';
    EXCEPTION
        WHEN check_violation THEN NULL;
    END;
END;
$$;

INSERT INTO central_sites (
    id, tenant_id, stable_key, display_name, registry_status, registry_version
) VALUES (
    '22222222-2222-2222-2222-222222222222',
    '11111111-1111-1111-1111-111111111111', 'site-a', 'Site A', 'active', 1
);

INSERT INTO central_edges (
    id, tenant_id, stable_key, display_name, registry_status, registry_version
) VALUES (
    '33333333-3333-3333-3333-333333333333',
    '11111111-1111-1111-1111-111111111111', 'edge-a', 'Edge A', 'active', 1
), (
    '44444444-4444-4444-4444-444444444444',
    '11111111-1111-1111-1111-111111111111', 'edge-b', 'Edge B', 'active', 1
);

INSERT INTO central_site_edge_registry (
    tenant_id, site_id, edge_id, membership_status, registry_version, source_event_id
) VALUES (
    '11111111-1111-1111-1111-111111111111',
    '22222222-2222-2222-2222-222222222222',
    '33333333-3333-3333-3333-333333333333', 'active', 1,
    '55555551-5555-5555-5555-555555555555'
);

INSERT INTO central_cross_edge_routes (
    id, tenant_id, source_edge_id, destination_edge_id, route_type, route_endpoint,
    route_status, route_priority, route_version, source_event_id
) VALUES (
    '66666661-6666-6666-6666-666666666666',
    '11111111-1111-1111-1111-111111111111',
    '33333333-3333-3333-3333-333333333333',
    '44444444-4444-4444-4444-444444444444',
    'nats.gateway', 'nats://edge-b:4222', 'healthy', 100, 1,
    '77777771-7777-7777-7777-777777777777'
);

DO $$
BEGIN
    BEGIN
        INSERT INTO central_cross_edge_routes (
            id, tenant_id, source_edge_id, destination_edge_id, route_type, route_endpoint,
            route_status, route_priority, route_version, source_event_id
        ) VALUES (
            '66666662-6666-6666-6666-666666666666',
            '11111111-1111-1111-1111-111111111111',
            '33333333-3333-3333-3333-333333333333',
            '44444444-4444-4444-4444-444444444444',
            'nats.gateway', 'nats://edge-b-alt:4222', 'configured', 100, 1,
            '77777772-7777-7777-7777-777777777777'
        );
        RAISE EXCEPTION 'duplicate Central cross-edge route was not enforced';
    EXCEPTION
        WHEN unique_violation THEN NULL;
    END;
END;
$$;
