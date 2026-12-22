# QuireKit 修改说明

上游：parley 0.14.0（crates.io），许可 Apache-2.0 OR MIT，见同目录 LICENSE 文件。

修改：

- 每字间隙：`Layout::set_char_gaps` 设置每个字前面的附加宽度，以及该处是否为两端对齐的拉伸机会。断行测宽、两端对齐的机会计数、字形与光标位置三处一致取用；行首第一个字不取。用于中英文间距和中文字间两端对齐。
- 每字附加高度：`Layout::set_char_extents` 给每个字一对附加的上、下高度，排行时并入该字所在行的行框（与该字样式的基线偏移一起计算）。用于着重号撑高行高。
- 每字横向缩放：`Layout::set_char_scales` 给每个字一个横向比例，多出的宽度（比例减一乘以簇的前进宽度）作为该簇之后的间隙，断行测宽与字形、光标位置一致取用，行首字也算。用于 Word 的字符缩放。
- 不要支柱：`Layout::set_strut(false)` 让行高只由行里的文字决定，没有文字的行才用默认样式。Word 的行距规则如此，CSS 则每行都计入默认样式。
- 行网格：`Layout::set_line_grid` 让每行高度按网格取整或取倍数，实现在 `src/layout/line_grid.rs`。用于 Word 的文档行网格。
- 固定行高：`Layout::set_exact_line_height` 让每行恰好这么高。CSS 里一行混用几种字体时，各自的行框按基线对齐，合起来会高过设定值；Word 的固定值行距不会。
- 段尾样式：`Layout::set_end_strut` 让根样式的行框只计入最后一行，实现在 `src/layout/line_break.rs`。用于 Word 的段落标记。
- 不含行间隙的行高：`LineHeight::FaceRelative` 按字体的上伸加下伸取倍数，不取整。用于 Word 的东亚字体行高。
- 不取整的行高：`LineHeight::UnroundedMetricsRelative` 与 `MetricsRelative` 相同，但不取整到像素。用于 Word 的西文字体行高。
- 并排的行：调用方可以把几行放在同一高度的不同横向位置（文字绕排在对象两侧）。命中测试和光标找所在行时，同高的行按横坐标取最近的一行（`Layout::line_for_point`）。
- 首个可用字体的兜底：样式的字体族一个都没装时，行框改用 `sans-serif` 的字体度量，不再用按拉丁字体估出的上伸 0.8、下伸 0.2。浏览器此时也用默认字体。
