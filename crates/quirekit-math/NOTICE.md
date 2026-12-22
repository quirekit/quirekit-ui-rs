# 来源与许可

`src/layout` 移植自 [MathJax](https://github.com/mathjax/MathJax-src/tree/4.1.3)（npm 包 `@mathjax/src` 4.1.3）的 `core/MmlTree`、`output/common` 与 `output/svg`，按 Apache License 2.0 使用，许可文本见 `LICENSE-MATHJAX`。只移植了公式编辑器与 Word 公式用得到的部分，并由 QuireKit 用 Rust 重新组织：没有自动折行、语义标注、百分比宽度、编号行与 `menclose` 的箭头、圆圈。

`data/newcm.bin` 从 npm 包 `@mathjax/mathjax-newcm-font` 4.1.3（包元数据声明 Apache-2.0）的 SVG 字形表与 `@mathjax/src` 的运算符表转换而来，网页版用的是同一份字体。字形来自 [New Computer Modern](https://ctan.org/pkg/newcomputermodern)：

> (C) 2019-2021 Antonis Tsolomitis.
> This work is released under the GUST Font License -- see
> http://tug.org/fonts/licenses/GUST-FONT-LICENSE.txt for details.

> Copyright (c) 2024 MathJax, Inc. (www.mathjax.org)

GUST 字体许可及其引用的 LPPL 1.3c 见 `LICENSE-GUST-FONT`、`LICENSE-LPPL-1.3c`。

## 对字体数据的修改

- 只保留数学用到的字符区段，去掉音标、希伯来文、阿拉伯文、天城文、盲文等；这些字符由系统字体显示。
- 轮廓坐标取整到千分之一 em，改用紧凑的二进制格式。
- 三个科普特字母（U+2C80、U+2CB6、U+2CFE）的上游轮廓不完整，只保留能读出的部分，与浏览器的画法相同。

改动后的数据不是原字体，不应以 New Computer Modern 的名义单独发布。
