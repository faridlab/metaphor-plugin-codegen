# Handler: the wire, guarded and fail closed

## Use it when

A route maps HTTP onto an application port. It parses the body once, answers one error shape with stable codes, and is closed until its permission is granted.

## Not when

The route holds a business rule or SQL (put that in a service), or it is open on purpose: that is a deliberate hand act, `// unguarded: <why>`.

## The rules it embodies

- [ADR-0033: Permissions declared in the schema, grants held as data](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0033-hybrid-rbac-permissions-declared-in-the-schema-grants-held-as-data.md): every route is wrapped in `guarded(route, "<entity>:<action>")`, so it answers 401 with no session and 403 without the permission.
- [NS03: Errors are typed, never swallowed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): bad input is a 400, a refusing state a 409, outside the scope a 404, an outage a 503; the detail of a bug is logged, never shown.
- One error envelope: by default the handler defines a private `error_body`. A service that keeps one shared error helper (a module with `error_response(status, code, message)` and `error_response_with(status, code, message, details)`) names it with `--error-helper <module path>`, or once for the crate with `error_helper: <module path>` in `metaphor.codegen.yaml`; the handler then imports it and writes no error body of its own, so it adds nothing to a ratchet that counts private error functions and hand-built error bodies.
- [NS02: Never panic on input](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns02-never-panic-on-input): the body is parsed with a typed error, never unwrapped.
- [NS08: Comments and naming](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns08-comments-and-naming): every public item is documented and the tests prove the status codes.

## The wrong version

```rust
Router::new().route("/things/:id", get(read))   // anyone can call it

async fn read(Path(id): Path<String>) -> Json<Thing> {
    let thing = load(&id).await.unwrap_or_default();   // a failure answers 200 with an empty thing
    Json(thing)
}
```

- ✕ Breaks [ADR-0033](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0033-hybrid-rbac-permissions-declared-in-the-schema-grants-held-as-data.md): an unguarded route is reachable by everyone.
- ✕ Breaks [NS03](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): `unwrap_or_default` hides the failure and answers success.
