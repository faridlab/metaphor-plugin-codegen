# Migration: an up and a down, and a fence for tenant data

## Use it when

The database schema changes. Write an up and a down file together; for a table that holds one tenant's rows, add the fence in the same migration.

## Not when

The change is generated from the schema (use `migration generate`), or it is data repair that belongs in a one-off script.

## The rules it embodies

- [ADR-0008: The read fence is Postgres row-level security](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0008-company-read-fence-via-rls.md): a fenced table has `ENABLE` and `FORCE ROW LEVEL SECURITY` and a policy, so the owner obeys the fence too.
- [ADR-0028: One org-tree scoping key](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0028-one-org-tree-scoping-key.md): the policy reads the request's scope with `current_setting(..., true)`, so a connection without it sees nothing.
- [ADR-0005: Tenant isolation boundary](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0005-tenant-isolation-boundary.md): `WITH CHECK` stops a write from putting a row outside the fence.
- [NS11: Proof, tests, speed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns11-proof-tests-speed): the down file drops what the up file made, and both are tested.

## The wrong version

```sql
CREATE TABLE things (id UUID PRIMARY KEY, org_unit_id UUID NOT NULL, name TEXT);
-- the tenant column exists, and nothing uses it
CREATE POLICY things_all ON things USING (true);
```

- ✕ Breaks [ADR-0008](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0008-company-read-fence-via-rls.md): no `ENABLE` or `FORCE`: the policy guards nothing.
- ✕ Breaks [ADR-0005](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0005-tenant-isolation-boundary.md): `USING (true)` and no `WITH CHECK`: every tenant reads and writes every row.
