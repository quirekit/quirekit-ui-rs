//! 一个公式的编辑会话：草稿、选区、撤销历史和提示，对应 `packages/math` 的 `authoring` 与 `editor`。

use std::rc::Rc;

use crate::{
    js::is_space,
    latex::{
        model::{Diagnostic, Document, Sequence, SourceRange},
        parse_math_latex,
    },
    templates::{Template, template},
    visual::{self, Direction, Edit, Selection, child_span, slots},
};

/// 最多保留的历史步数，含当前这一步。
const HISTORY: usize = 100;

#[derive(Debug, Clone)]
struct Entry {
    draft: String,
    /// 草稿的语法树；草稿不合法时是上一次合法的。
    document: Rc<Document>,
    selection: Selection,
    diagnostic: Option<Diagnostic>,
}

impl Entry {
    /// 打开公式时的状态，光标在末尾。
    fn opened(latex: &str) -> Self {
        let (document, diagnostic) = match parse_math_latex(latex) {
            Ok(document) => (document, None),
            Err(diagnostic) => (empty(), Some(diagnostic)),
        };
        Self {
            draft: latex.into(),
            selection: Selection::at("root", document.root.children.len()),
            document: Rc::new(document),
            diagnostic,
        }
    }
}

fn empty() -> Document {
    Document {
        grammar: "quirekit-latex-v1",
        latex: String::new(),
        root: Sequence {
            children: Vec::new(),
            source: SourceRange { start: 0, end: 0 },
            boundary: None,
        },
    }
}

/// 需要告诉作者的情况。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feedback {
    /// 刚才的输入没有被接受。
    UnsupportedInput,
    /// 文档里的公式含有不支持的写法。
    UnsupportedHost,
    /// 文档没有接受这次修改。
    HostRejected,
}

/// 键入的字符怎样处理了。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typed {
    /// 已经写进草稿，或因不支持而给出提示。
    Done,
    /// `\`：应当打开命令搜索。
    Commands,
}

#[derive(Debug, Clone)]
pub struct MathEditor {
    /// 文档里的源码。
    host: String,
    history: Vec<Entry>,
    position: usize,
    feedback: Option<Feedback>,
}

impl MathEditor {
    pub fn new(latex: &str) -> Self {
        let entry = Entry::opened(latex);
        Self {
            host: latex.into(),
            feedback: entry.diagnostic.as_ref().map(|_| Feedback::UnsupportedHost),
            history: vec![entry],
            position: 0,
        }
    }

    fn entry(&self) -> &Entry {
        &self.history[self.position]
    }

    /// 草稿的源码，可能不合法。
    pub fn draft(&self) -> &str {
        &self.entry().draft
    }

    /// 图形所依据的语法树，总是合法的。
    pub fn document(&self) -> &Rc<Document> {
        &self.entry().document
    }

    pub fn selection(&self) -> &Selection {
        &self.entry().selection
    }

    /// 草稿不合法的原因。
    pub fn diagnostic(&self) -> Option<&Diagnostic> {
        self.entry().diagnostic.as_ref()
    }

    pub fn feedback(&self) -> Option<Feedback> {
        self.feedback
    }

    pub fn is_dirty(&self) -> bool {
        self.draft() != self.host
    }

    pub fn can_undo(&self) -> bool {
        self.position > 0
    }

    pub fn can_redo(&self) -> bool {
        self.position + 1 < self.history.len()
    }

    /// 能否在图形上编辑。
    pub fn can_edit(&self) -> bool {
        self.diagnostic().is_none()
    }

    /// 换掉整段源码，不合法也保留。
    pub fn set_latex(&mut self, latex: &str) {
        self.update(latex, None);
        self.feedback = None;
    }

    fn update(&mut self, latex: &str, selection: Option<Selection>) {
        if latex == self.draft() {
            if let Some(selection) = selection {
                self.select(selection);
            }
            return;
        }
        let current = self.entry();
        let (document, diagnostic) = match parse_math_latex(latex) {
            Ok(document) => (Rc::new(document), None),
            Err(diagnostic) => (current.document.clone(), Some(diagnostic)),
        };
        let selection = selection.as_ref().unwrap_or(&current.selection);
        let entry = Entry {
            draft: latex.into(),
            selection: visual::restore(&slots(&document), selection),
            document,
            diagnostic,
        };
        self.history.truncate(self.position + 1);
        self.history.push(entry);
        if self.history.len() > HISTORY {
            self.history.remove(0);
        }
        self.position = self.history.len() - 1;
    }

    /// 移动光标或改变选区；指向不存在的位置时不变。
    pub fn select(&mut self, selection: Selection) -> bool {
        let valid = self.can_edit() && visual::is_valid(&slots(self.document()), &selection);
        if valid {
            self.history[self.position].selection = selection;
        }
        valid
    }

    pub fn select_all(&mut self) {
        let count = self.document().root.children.len();
        self.select(Selection::span("root", 0, count));
    }

    pub fn move_to(&mut self, direction: Direction, extend: bool) {
        let document = self.document().clone();
        let moved = visual::move_selection(&slots(&document), self.selection(), direction, extend);
        self.select(moved);
    }

    fn apply(&mut self, edit: Option<Edit>) -> bool {
        let accepted = edit.is_some();
        match edit {
            Some(Edit { latex, selection }) => {
                self.update(&latex, Some(selection));
                self.feedback = None;
            }
            None => self.feedback = Some(Feedback::UnsupportedInput),
        }
        accepted
    }

    /// 插入粘贴或输入法提交的文字。
    pub fn insert_text(&mut self, text: &str) -> bool {
        self.can_edit()
            && !text.is_empty()
            && self.apply(visual::insert_text(self.document(), self.selection(), text))
    }

    /// 插入键入的字符；`^` 与 `_` 加上下标，`\` 打开命令搜索。
    pub fn type_text(&mut self, text: &str) -> Typed {
        let script = match text {
            "\\" if self.can_edit() => return Typed::Commands,
            "^" => template("superscript"),
            "_" => template("subscript"),
            _ => None,
        };
        match script {
            Some(script) => self.insert_template(script),
            None => self.insert_text(text),
        };
        Typed::Done
    }

    pub fn insert_template(&mut self, template: &Template) -> bool {
        self.can_edit()
            && self.apply(visual::insert_template(
                self.document(),
                self.selection(),
                template,
            ))
    }

    /// 执行 [`Command`](crate::commands::Command) 的 `value`。
    pub fn choose(&mut self, value: &str) -> bool {
        match value.strip_prefix("symbol:") {
            Some(symbol) => self.insert_text(symbol),
            None => template(value).is_some_and(|template| self.insert_template(template)),
        }
    }

    pub fn delete(&mut self, forward: bool) {
        if !self.can_edit() {
            return;
        }
        let edit = visual::delete(self.document(), self.selection(), forward);
        if edit.is_some() {
            self.apply(edit);
        }
    }

    /// 选中内容的源码，可以原样粘贴回来。
    pub fn selected_latex(&self) -> Option<String> {
        let selection = self.selection();
        let (low, high) = selection.bounds();
        if !self.can_edit() || low == high {
            return None;
        }
        let document = self.document();
        let slots = slots(document);
        let slot = slots.iter().find(|slot| slot.id == selection.focus.slot)?;
        let source: Vec<u16> = document.latex.encode_utf16().collect();
        let (from, _) = child_span(&slot.children[low], &source);
        let (_, to) = child_span(&slot.children[high - 1], &source);
        let latex = String::from_utf16_lossy(&source[from..to]);
        Some(latex.trim_matches(is_space).to_owned())
    }

    pub fn undo(&mut self) {
        self.position = self.position.saturating_sub(1);
        self.feedback = None;
    }

    pub fn redo(&mut self) {
        self.position = (self.position + 1).min(self.history.len() - 1);
        self.feedback = None;
    }

    /// 文档没有接受草稿；草稿保留。
    pub fn reject(&mut self) {
        self.feedback = Some(Feedback::HostRejected);
    }
}
