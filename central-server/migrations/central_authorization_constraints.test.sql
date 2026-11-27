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
