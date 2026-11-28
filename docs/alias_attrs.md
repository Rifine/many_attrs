# Visibility

Each alias accepts an optional visibility:

```rust,ignore
alias_attrs! {
    // Textual scope: visible from the definition point onward, inside the
    // same module tree. Define at the crate root to make it crate-wide.
    #[derive(Debug)]
    common;

    // Exported: emitted with `#[macro_export]`, placed at the crate root
    // and visible to downstream crates.
    #[derive(Serialize, Deserialize)]
    pub serde_attrs;
}
```

## What each visibility means

| Written | Emitted | Effect |
|---------|---------|--------|
| *(none)* | `macro_rules! name` | Textual scope |
| `pub` | `#[macro_export] macro_rules! name` | Exported to crate root, downstream-visible |
| `pub(crate)` / `pub(super)` / `pub(in path)` | `macro_rules! name` | **Falls back to textual scope** |

## Why limited vis falls back to textual scope

`macro_rules!` has no syntax for restricted visibility — `#[macro_export]` is all-or-nothing. There is no stable way to express `pub(crate)` on a declarative macro, so restricted visibilities are treated as "not exported". The macro still works within the module tree from its definition point onward.

If you need a restricted alias visible across the crate, **define it at the crate root** — textual scope from the crate root reaches every module in the same crate.