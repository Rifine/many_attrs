# many_attrs

Declare several items that share one set of outer attributes.

## Example

```rust,ignore
share_attrs! {
    #![derive(Debug, Clone)]
    struct Foo;
    struct Bar;
}
```