-- Rollback: {{MIGRATION_NAME}}
-- Remove the fence from {{TABLE_REF}}
--
-- This turns row-level security off for the table, which is right only when the table had none
-- before the migration. The {{FENCE_COLUMN}} column stays: this migration did not add it.

DROP POLICY IF EXISTS {{TABLE_NAME}}_{{FENCE_NAME}}_isolation ON {{TABLE_REF}};
ALTER TABLE {{TABLE_REF}} NO FORCE ROW LEVEL SECURITY;
ALTER TABLE {{TABLE_REF}} DISABLE ROW LEVEL SECURITY;
DROP INDEX IF EXISTS {{SCHEMA_DOT}}idx_{{TABLE_NAME}}_{{FENCE_COLUMN}};
