-- Migration: {{MIGRATION_NAME}}
-- Fence {{TABLE_REF}} with row-level security on {{FENCE_COLUMN}} ({{FENCE_NAME}} fence)
--
-- The table must already have a UUID column {{FENCE_COLUMN}}, filled for every row: a row with
-- NULL there is visible to no one once the fence is on. This migration adds the index, turns
-- row-level security on and installs the policy; it does not add the column.
--
-- The application connects as a role that is neither a superuser nor BYPASSRLS, and each
-- request's connection carries {{FENCE_VARIABLE}}. A connection that does not carry it sees no
-- row and can write none: the fence fails closed.
--
-- After applying, run the role bootstrap script once more as the database owner.

CREATE INDEX IF NOT EXISTS idx_{{TABLE_NAME}}_{{FENCE_COLUMN}}
    ON {{TABLE_REF}} ({{FENCE_COLUMN}});

-- FORCE makes the owner obey the policy too: the fence has no quiet exception.
ALTER TABLE {{TABLE_REF}} ENABLE ROW LEVEL SECURITY;
ALTER TABLE {{TABLE_REF}} FORCE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS {{TABLE_NAME}}_{{FENCE_NAME}}_isolation ON {{TABLE_REF}};
CREATE POLICY {{TABLE_NAME}}_{{FENCE_NAME}}_isolation ON {{TABLE_REF}} FOR ALL
    USING ({{FENCE_EXPRESSION}})
    WITH CHECK ({{FENCE_EXPRESSION}});
