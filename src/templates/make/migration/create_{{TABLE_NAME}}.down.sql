-- Rollback: {{MIGRATION_NAME}}
-- Drop {{TABLE_NAME}} table

DROP INDEX IF EXISTS idx_{{TABLE_NAME}}_live_created_at;
DROP TABLE IF EXISTS {{TABLE_NAME}};
