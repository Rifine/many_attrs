Lets multiple items share a common set of attributes.

The caller writes the shared attributes at the top using **inner
attribute** syntax `#![...]`, while each item keeps its own **outer
attributes** `#[...]`. During expansion the shared attributes are
prepended to every item's own attributes.

# Example

```rust,ignore
share_attrs! {
    #![derive(Debug, Clone)]
    #[must_use]
    enum Bar {
        This,
        That(Foo),
    }
    struct Foo;
}
```
expands to:
```rust,ignore
#[derive(Debug, Clone)]
#[must_use]
enum Bar {
    This,
    That(Foo),
}
#[derive(Debug, Clone)]
struct Foo;
```

