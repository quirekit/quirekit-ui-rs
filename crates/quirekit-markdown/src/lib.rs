//! Markdown 解析器，移植自网页版的 `packages/lezer-markdown`、扩展语法
//! （`packages/msfe/markdown-extras`）与链接引用的解析（`packages/msfe/core`）。
//!
//! 语法树不可变、可共享：文字改动或追加后只重新解析受影响的块，其余的块沿用
//! 原来的内存。所有位置以 UTF-16 码元计，与网页版一致。本库不依赖界面。

mod block;
mod element;
mod inline;
mod kind;
mod parser;
mod punctuation;
pub mod reading;
mod reference;
mod stream;
mod syntax;
mod text;
mod tree;

pub use kind::NodeKind;
pub use parser::{Parse, Parser, Source};
pub use reference::normalize_label;
pub use stream::MarkdownStream;
pub use syntax::Syntax;
pub use tree::{BlockId, Change, Children, Node, Tree, TreeFragment};
