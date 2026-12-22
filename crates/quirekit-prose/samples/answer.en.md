Yes. **Measure the slow part first**, then decide what to change. There are usually three steps:

1. Record the time of every stage with `criterion`
2. Find the *one or two* that take the most
3. Measure again on the **same computer** after the change

> [!TIP]
> Figures of a debug build mean nothing. Use `--release`.

### Example

This function divides the text into blocks and handles only those that changed:

```rust
/// Returns the blocks that need a new layout.
fn changed(old: &[Block], new: &[Block]) -> Vec<usize> {
    new.iter()
        .enumerate()
        .filter(|(index, block)| old.get(*index) != Some(block))
        .map(|(index, _)| index)
        .collect()
}
```

| Approach | Each update | Good for |
| --- | ---: | --- |
| Lay out everything | $O(n)$ | Short texts |
| Only blocks that changed | $O(k)$ | Long answers |

When $k$ characters arrive at a time, the total goes from quadratic to linear:

$$
\sum_{i=1}^{n/k} k = n
$$

There is more in the [GPUI documentation](https://www.gpui.rs).
