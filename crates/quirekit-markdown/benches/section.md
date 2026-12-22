## 性能与 *可读性* 的取舍

段落里有**粗体**、*斜体*、`行内代码`、[链接](https://example.com/a?b=c)与[引用][web]，也有 ==高亮== 和 $E = mc^2$。A second sentence talks about **incremental parsing**, escaped \* stars, and https://example.com/docs in plain text.

- 第一项，说明为什么这样做
  - 嵌套的一项，含 `code` 与 ~~删除~~
  - [x] 已完成的任务
- 第二项，后面接一段较长的说明文字，用来模拟真实回答里常见的篇幅。

1. First step with *emphasis*
2. Second step with a [link](https://example.com)

> 引用的内容可以有多行，
> 也可以包含 **样式**。

| 项目 | 耗时 | 说明 |
| :--- | ---: | :---: |
| 整篇 | 12 ms | `parse` |
| 追加 | 0.1 ms | *streaming* |

```rust
fn main() {
    println!("hello, {}", "world");
}
```

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$

最后一段带脚注[^1]，以及一个表情 😀。

[^1]: 脚注的内容。

[web]: https://example.com/web "标题"

