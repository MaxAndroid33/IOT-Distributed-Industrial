DROP TABLE IF EXISTS device_command_results;
DROP INDEX IF EXISTS device_commands_idempotency_unique_idx;
ALTER TABLE device_commands
    DROP CONSTRAINT IF EXISTS device_commands_tenant_device_id_unique,
    DROP CONSTRAINT IF EXISTS device_commands_expiry,
    DROP CONSTRAINT IF EXISTS device_commands_idempotency_format,
    DROP COLUMN IF EXISTS expires_at,
    DROP COLUMN IF EXISTS correlation_id,
    DROP COLUMN IF EXISTS idempotency_key,
    DROP COLUMN IF EXISTS issuer_user_id;
DROP TABLE IF EXISTS device_local_sessions;
DROP TABLE IF EXISTS device_offline_grants;
