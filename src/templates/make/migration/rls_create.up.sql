-- Migration: {{MIGRATION_NAME}}
-- Create {{TABLE_REF}}, fenced by row-level security on {{FENCE_COLUMN}} ({{FENCE_NAME}} fence)
--
-- The application connects as a role that is neither a superuser nor BYPASSRLS, and each
-- request's connection carries {{FENCE_VARIABLE}}. A connection that does not carry it sees no
-- row and can write none: the fence fails closed. Queries go through the scoped helpers of
-- `backbone_orm::org_scope`, which ride that connection.
--
-- An insert must write {{FENCE_COLUMN}} itself: the policy's WITH CHECK refuses a row that is
-- outside the fence. A service that stamps it from the request scope does that with a trigger
-- of its own.
--
-- After applying, run the role bootstrap script once more as the database owner, so the
-- application role is granted the new table.

CREATE TABLE IF NOT EXISTS {{TABLE_REF}} (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    {{FENCE_COLUMN}} UUID NOT NULL,
    name TEXT NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX IF NOT EXISTS idx_{{TABLE_NAME}}_{{FENCE_COLUMN}}
    ON {{TABLE_REF}} ({{FENCE_COLUMN}});

-- FORCE makes the owner obey the policy too: the fence has no quiet exception.
ALTER TABLE {{TABLE_REF}} ENABLE ROW LEVEL SECURITY;
ALTER TABLE {{TABLE_REF}} FORCE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS {{TABLE_NAME}}_{{FENCE_NAME}}_isolation ON {{TABLE_REF}};
CREATE POLICY {{TABLE_NAME}}_{{FENCE_NAME}}_isolation ON {{TABLE_REF}} FOR ALL
    USING ({{FENCE_EXPRESSION}})
    WITH CHECK ({{FENCE_EXPRESSION}});
