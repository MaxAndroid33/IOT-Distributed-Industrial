DROP INDEX IF EXISTS edge_command_idempotency_unique_idx;
ALTER TABLE edge_command_projections
    DROP CONSTRAINT IF EXISTS edge_command_expiry,
    DROP CONSTRAINT IF EXISTS edge_command_idempotency_format,
    DROP COLUMN IF EXISTS expires_at,
    DROP COLUMN IF EXISTS correlation_id,
    DROP COLUMN IF EXISTS idempotency_key,
    DROP COLUMN IF EXISTS issuer_user_id;
DROP TABLE IF EXISTS edge_permission_projection_grants;
DROP TABLE IF EXISTS edge_permission_projection_principals;
