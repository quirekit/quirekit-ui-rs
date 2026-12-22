# 来源与许可

本库由 QuireKit 用 Rust 重新组织，按 MIT 许可使用下列项目的算法与规则，许可文本见 `LICENSE-LEZER`：

- [@lezer/markdown](https://github.com/lezer-parser/markdown) 1.7.2，以及网页版在它基础上维护的 `packages/lezer-markdown`：块与行内语法、GFM 表格与任务列表、上下标、自动链接，以及语法树分块复用的做法。
- [@lezer/common](https://github.com/lezer-parser/common) 1.5.3：语法树的相对位置存储、兄弟节点分组与 `TreeFragment`。

> Copyright (C) 2018, 2020 by Marijn Haverbeke and others

其余扩展语法（公式、脚注、容器、定义列表、元数据、插入、高亮）与链接引用的解析移植自 QuireKit 网页版的 `packages/msfe/markdown-extras` 与 `packages/msfe/core`。

`src/reading/entities.txt` 从 [character-entities](https://github.com/wooorm/character-entities)（MIT，Copyright (c) Titus Wormer）生成，内容是 HTML 标准的命名字符表。

`src/punctuation.rs` 从 Node.js 的 Unicode 数据生成。`tests/data/baseline.json.deflate` 里的样例来自上述项目的测试（其中的 CommonMark 样例出自 [CommonMark 规范](https://spec.commonmark.org/)，CC-BY-SA 4.0）与 QuireKit 自己的文档，只用于测试。
