可以。**先把慢的部分量出来**，再决定改哪里，常见做法有三步：

1. 用 `criterion` 记录每个阶段的耗时
2. 找出占比最大的*一两处*
3. 改完后在**同一台机器**上复测

> [!TIP]
> 调试构建的数字没有参考价值，请用 `--release`。

### 示例

下面的函数把文字分段，只处理改动过的段落：

```rust
/// 返回需要重新排版的段落。
fn changed(old: &[Block], new: &[Block]) -> Vec<usize> {
    new.iter()
        .enumerate()
        .filter(|(index, block)| old.get(*index) != Some(block))
        .map(|(index, _)| index)
        .collect()
}
```

| 方案 | 每次更新 | 适合 |
| --- | ---: | --- |
| 全部重排 | $O(n)$ | 短文字 |
| 只排变化的块 | $O(k)$ | 长回答 |

若每次到达 $k$ 个字，总耗时由平方级降到线性：

$$
\sum_{i=1}^{n/k} k = n
$$

更多做法见 [GPUI 的说明](https://www.gpui.rs)。
