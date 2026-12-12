# Hook rule: a write-path rule in the behaviour ledger

## Use it when

Hand-written code enforces a rule on a write path. Declare it in `schema/hooks`, with a stable id, the error code a client sees, and a pointer to the code that enforces it.

## Not when

The rule is a column constraint (declare it on the model), or it is not enforced anywhere yet (do not claim it).

## The rules it embodies

- [ADR-0015: Constraint enforcement is declared](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0015-constraint-enforcement-declaration-and-hard-lint.md): a rule is declared with the code that enforces it, so the ledger stays auditable.
- [ADR-0002: Schema YAML is the single source of truth](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0002-schema-yaml-single-source-of-truth.md): the YAML is the source of truth that humans and agents read first.
- [NS08: Comments and naming](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns08-comments-and-naming): the name is a snake_case sentence, so the ledger reads as prose.

## The wrong version

```text
# in a code comment only:
// a cart line needs a price   (no id, no error code, no pointer, no test)
```

- ✕ Breaks [ADR-0015](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0015-constraint-enforcement-declaration-and-hard-lint.md): a rule nobody can find, count or prove.
- ✕ Breaks [NS08](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns08-comments-and-naming): prose that drifts from the code it describes.
