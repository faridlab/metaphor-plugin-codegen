-- Migration: {{MIGRATION_NAME}}
-- Create {{TABLE_NAME}} table
--
-- A table that holds one tenant's rows also needs its owner column and a row-level-security
-- policy before it holds real data; add them here, not in a later migration.

CREATE TABLE IF NOT EXISTS {{TABLE_NAME}} (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMP WITH TIME ZONE
);

-- Listings read the live rows oldest first.
CREATE INDEX IF NOT EXISTS idx_{{TABLE_NAME}}_live_created_at
    ON {{TABLE_NAME}} (created_at, id)
    WHERE deleted_at IS NULL;
