//! What a conversation consists of. The host owns it; nothing here knows how it is shown.
use gpui_kit::{AnyElement, App, SharedString, Window};
use quirekit_ui::{AttachmentItem, AttachmentsLayout, IconName, Tone, setters};
use std::rc::Rc;

/// Whose message it is, which decides its side and surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Author {
    /// At the trailing side, with text in a bubble.
    User,
    /// At the leading side, across the whole width.
    #[default]
    Assistant,
}

/// How far a message or a step has come.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Progress {
    /// Asked for, with nothing to show yet.
    Pending,
    /// On its way.
    Running,
    /// Needs the reader before it can go on.
    Waiting,
    #[default]
    Done,
    /// Ended early on request.
    Stopped,
    /// Ended without saying whether it worked.
    Unknown,
    /// Ended with an error for the reader.
    Failed(SharedString),
}

impl Progress {
    /// Whether more is expected without the reader doing anything.
    pub fn is_live(&self) -> bool {
        matches!(self, Self::Pending | Self::Running)
    }
}

/// One message. Its id must be unique in the conversation and never change.
#[derive(Clone)]
pub struct Message {
    pub id: SharedString,
    pub author: Author,
    pub parts: Vec<Part>,
    pub progress: Progress,
    /// Shown above the content when present.
    pub name: Option<SharedString>,
    /// A short word before the name, such as `AI`.
    pub mark: Option<SharedString>,
    /// A quiet note after the actions, such as the time.
    pub meta: Option<SharedString>,
    pub actions: Vec<Action>,
    /// Which version is shown, counted from zero, and how many there are.
    pub branch: Option<(usize, usize)>,
    /// Offers to copy the text parts.
    pub copy: bool,
}

impl Message {
    pub fn new(id: impl Into<SharedString>, author: Author) -> Self {
        Self {
            id: id.into(),
            author,
            parts: Vec::new(),
            progress: Progress::Done,
            name: None,
            mark: None,
            meta: None,
            actions: Vec::new(),
            branch: None,
            copy: true,
        }
    }

    /// Something the user said.
    pub fn user(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self::new(id, Author::User).part(Part::plain("text", text))
    }

    /// An answer. Add its parts with [`Self::part`].
    pub fn assistant(id: impl Into<SharedString>) -> Self {
        Self::new(id, Author::Assistant)
    }

    setters! {
        maybe name: SharedString;
        maybe mark: SharedString;
        maybe meta: SharedString;
        value progress: Progress;
        value actions: Vec<Action>;
        value copy: bool;
    }

    pub fn part(mut self, part: Part) -> Self {
        self.parts.push(part);
        self
    }

    pub fn branch(mut self, index: usize, count: usize) -> Self {
        self.branch = Some((index, count));
        self
    }

    /// Finds a part, also one inside a [`Process`] as `process/step`.
    pub fn part_mut(&mut self, path: &str) -> Option<&mut Part> {
        find(&mut self.parts, path)
    }

    /// The text parts as they are copied.
    pub fn text(&self) -> String {
        let texts = self.parts.iter().filter_map(|part| match &part.content {
            Content::Text(text) => Some(text.source.as_ref()),
            _ => None,
        });
        texts.collect::<Vec<_>>().join("\n\n")
    }
}

fn find<'a>(parts: &'a mut [Part], path: &str) -> Option<&'a mut Part> {
    if let Some(at) = parts.iter().position(|part| part.id.as_ref() == path) {
        return Some(&mut parts[at]);
    }
    parts.iter_mut().find_map(|part| match &mut part.content {
        Content::Process(process) => {
            let rest = path.strip_prefix(part.id.as_ref())?.strip_prefix('/')?;
            find(&mut process.steps, rest)
        }
        _ => None,
    })
}

/// A piece of a message. Its id must be unique among its neighbors and never change.
#[derive(Clone)]
pub struct Part {
    pub id: SharedString,
    pub content: Content,
}

/// Draws content of the host's own.
pub type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

#[derive(Clone)]
pub enum Content {
    Text(Text),
    Reasoning(Reasoning),
    Tool(Tool),
    Process(Process),
    Notice(Notice),
    Attachments(AttachmentsLayout, Vec<AttachmentItem>),
    Sources(Vec<Source>),
    Confirmation(Confirmation),
    Question(Question),
    Custom(Draw),
}

impl Part {
    pub fn new(id: impl Into<SharedString>, content: impl Into<Content>) -> Self {
        Self {
            id: id.into(),
            content: content.into(),
        }
    }

    /// Text shown as it is.
    pub fn plain(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self::new(id, Text::plain(text))
    }

    /// Formatted text.
    pub fn markdown(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self::new(id, Text::markdown(text))
    }

    /// Anything the other kinds do not cover.
    pub fn custom(
        id: impl Into<SharedString>,
        draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self::new(id, Content::Custom(Rc::new(draw)))
    }

    /// Adds to the text of a text or reasoning part. Others ignore it.
    pub fn append(&mut self, chunk: &str) {
        let source = match &mut self.content {
            Content::Text(text) => &mut text.source,
            Content::Reasoning(reasoning) => &mut reasoning.text,
            _ => return,
        };
        *source = format!("{source}{chunk}").into();
    }

    /// Whether it is one row of a process rather than content to read.
    pub(super) fn is_step(&self) -> bool {
        matches!(
            self.content,
            Content::Reasoning(_) | Content::Tool(_) | Content::Process(_)
        )
    }
}

macro_rules! contents {
    ($($kind:ident),*) => {
        $(impl From<$kind> for Content {
            fn from(content: $kind) -> Self {
                Self::$kind(content)
            }
        })*
    };
}
contents!(
    Text,
    Reasoning,
    Tool,
    Process,
    Notice,
    Confirmation,
    Question
);

impl From<Vec<AttachmentItem>> for Content {
    fn from(items: Vec<AttachmentItem>) -> Self {
        Self::Attachments(AttachmentsLayout::default(), items)
    }
}

impl From<Vec<Source>> for Content {
    fn from(sources: Vec<Source>) -> Self {
        Self::Sources(sources)
    }
}

#[derive(Clone, Default)]
pub struct Text {
    pub source: SharedString,
    pub markdown: bool,
    /// More is expected, so unfinished syntax at the end is held back.
    pub arriving: bool,
}

impl Text {
    pub fn plain(source: impl Into<SharedString>) -> Self {
        Self {
            source: source.into(),
            ..Self::default()
        }
    }

    pub fn markdown(source: impl Into<SharedString>) -> Self {
        Self {
            source: source.into(),
            markdown: true,
            arriving: false,
        }
    }

    setters! {
        value arriving: bool;
    }
}

/// What the assistant thought on the way to the answer.
#[derive(Clone, Default)]
pub struct Reasoning {
    pub text: SharedString,
    pub progress: Progress,
    pub title: Option<SharedString>,
    /// Such as how long it took.
    pub meta: Option<SharedString>,
}

impl Reasoning {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    setters! {
        value progress: Progress;
        maybe title: SharedString;
        maybe meta: SharedString;
    }
}

/// One use of a tool.
#[derive(Clone, Default)]
pub struct Tool {
    pub title: SharedString,
    pub progress: Progress,
    pub icon: Option<IconName>,
    /// The gist in a few words, beside the title.
    pub preview: Option<SharedString>,
    pub meta: Option<SharedString>,
    /// What it was given and what it returned, each with the language to color it in.
    pub input: Option<Code>,
    pub output: Option<Code>,
    /// Says that `output` is only a part. It is then not offered for copying.
    pub cut: Option<SharedString>,
    pub actions: Vec<Action>,
    pub open: bool,
}

/// Source text and its language, such as `json`.
#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub language: SharedString,
    pub text: SharedString,
}

impl Code {
    pub fn new(language: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            language: language.into(),
            text: text.into(),
        }
    }
}

impl Tool {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    setters! {
        value progress: Progress;
        some icon: IconName;
        maybe preview: SharedString;
        maybe meta: SharedString;
        some input: Code;
        some output: Code;
        maybe cut: SharedString;
        value actions: Vec<Action>;
        /// Show the details until the reader decides otherwise.
        value open: bool;
    }
}

/// Several steps under one line that sums them up.
#[derive(Clone, Default)]
pub struct Process {
    pub title: SharedString,
    pub progress: Progress,
    pub icon: Option<IconName>,
    pub preview: Option<SharedString>,
    /// Such as `3 / 5`.
    pub meta: Option<SharedString>,
    pub steps: Vec<Part>,
    pub open: bool,
}

impl Process {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    setters! {
        value progress: Progress;
        some icon: IconName;
        maybe preview: SharedString;
        maybe meta: SharedString;
        value steps: Vec<Part>;
        /// Show the steps until the reader decides otherwise.
        value open: bool;
    }
}

/// Something to know that is not part of the answer, such as why it was cut short.
#[derive(Clone)]
pub struct Notice {
    pub title: SharedString,
    pub text: Option<SharedString>,
    pub tone: Tone,
}

impl Notice {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            text: None,
            tone: Tone::Neutral,
        }
    }

    setters! {
        maybe text: SharedString;
        value tone: Tone;
    }
}

/// Something to do with a message or a step.
#[derive(Clone)]
pub struct Action {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<IconName>,
    pub when: When,
    /// Offered under "more" rather than as a button.
    pub minor: bool,
    /// On or off, for a rating.
    pub pressed: Option<bool>,
    pub disabled: bool,
    pub danger: bool,
}

/// When an action can be used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum When {
    /// Once the message is finished.
    #[default]
    Settled,
    /// While it is arriving.
    Live,
    Always,
}

impl Action {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            when: When::Settled,
            minor: false,
            pressed: None,
            disabled: false,
            danger: false,
        }
    }

    setters! {
        some icon: IconName;
        value when: When;
        flag minor;
        some pressed: bool;
        value disabled: bool;
        flag danger;
    }

    pub(super) fn offered(&self, live: bool) -> bool {
        match self.when {
            When::Always => true,
            When::Live => live,
            When::Settled => !live,
        }
    }
}

/// Where a statement came from.
#[derive(Clone)]
pub struct Source {
    pub id: SharedString,
    pub title: SharedString,
    /// Such as the site or the file.
    pub origin: Option<SharedString>,
    pub note: Option<SharedString>,
    pub disabled: bool,
}

impl Source {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            origin: None,
            note: None,
            disabled: false,
        }
    }

    setters! {
        maybe origin: SharedString;
        maybe note: SharedString;
        value disabled: bool;
    }
}

/// Where a request to the reader stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Request {
    #[default]
    Open,
    /// The decision is on its way.
    Sending,
    Allowed,
    Denied,
    Expired,
    /// The decision did not arrive. It can be made again.
    Failed(SharedString),
}

/// Something that happens only if the reader allows it.
#[derive(Clone)]
pub struct Confirmation {
    pub title: SharedString,
    pub text: Option<SharedString>,
    pub request: Request,
    /// For a document or a plan to read through first, with the decision below it.
    pub review: bool,
    pub allow: SharedString,
    pub deny: SharedString,
    /// What the decision is about, between the text and the buttons.
    pub evidence: Option<Draw>,
}

impl Confirmation {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            text: None,
            request: Request::Open,
            review: false,
            allow: "允许".into(),
            deny: "拒绝".into(),
            evidence: None,
        }
    }

    /// Asks to approve a document or a plan.
    pub fn review(title: impl Into<SharedString>) -> Self {
        Self {
            review: true,
            allow: "批准".into(),
            ..Self::new(title)
        }
    }

    setters! {
        maybe text: SharedString;
        value request: Request;
    }

    /// Name the two buttons after what they do.
    pub fn labels(mut self, allow: impl Into<SharedString>, deny: impl Into<SharedString>) -> Self {
        (self.allow, self.deny) = (allow.into(), deny.into());
        self
    }

    pub fn evidence(
        mut self,
        draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.evidence = Some(Rc::new(draw));
        self
    }
}

/// Where a question stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Asking {
    #[default]
    Open,
    Sending,
    Answered(Vec<Answer>),
    Expired,
    /// The answers did not arrive. What was entered is kept.
    Failed(SharedString),
}

/// One or more things the assistant needs to know.
#[derive(Clone)]
pub struct Question {
    pub title: Option<SharedString>,
    pub note: Option<SharedString>,
    pub fields: Vec<Ask>,
    pub asking: Asking,
    /// Only a button that asks the host to show the questions elsewhere, and later the answers.
    pub brief: bool,
}

impl Question {
    pub fn new(fields: Vec<Ask>) -> Self {
        Self {
            title: None,
            note: None,
            fields,
            asking: Asking::Open,
            brief: false,
        }
    }

    setters! {
        maybe title: SharedString;
        maybe note: SharedString;
        value asking: Asking;
        flag brief;
    }
}

/// One question.
#[derive(Clone)]
pub struct Ask {
    pub id: SharedString,
    pub label: SharedString,
    pub note: Option<SharedString>,
    pub kind: AskKind,
    pub options: Vec<AskOption>,
    /// The label of a choice for an answer in the reader's own words.
    pub custom: Option<SharedString>,
    pub optional: bool,
    pub placeholder: SharedString,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskKind {
    One,
    Many,
    Text,
}

#[derive(Clone)]
pub struct AskOption {
    pub value: SharedString,
    pub label: SharedString,
    pub note: Option<SharedString>,
}

impl AskOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            note: None,
        }
    }

    setters! {
        maybe note: SharedString;
    }
}

impl Ask {
    fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, kind: AskKind) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            note: None,
            kind,
            options: Vec::new(),
            custom: None,
            optional: false,
            placeholder: "输入你的回答…".into(),
        }
    }

    pub fn one(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        options: Vec<AskOption>,
    ) -> Self {
        Self {
            options,
            ..Self::new(id, label, AskKind::One)
        }
    }

    pub fn many(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        options: Vec<AskOption>,
    ) -> Self {
        Self {
            options,
            ..Self::new(id, label, AskKind::Many)
        }
    }

    pub fn text(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label, AskKind::Text)
    }

    setters! {
        maybe note: SharedString;
        maybe custom: SharedString;
        flag optional;
    }

    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
}

/// The answer to one [`Ask`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    pub ask: SharedString,
    /// The values of the options chosen.
    pub chosen: Vec<SharedString>,
    /// What was typed, without space around it.
    pub text: Option<SharedString>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_found_by_their_path() {
        let steps = vec![Part::new("read", Tool::new("读取文件"))];
        let process = Part::new("work", Process::new("过程").steps(steps));
        let mut message = Message::assistant("a")
            .part(process)
            .part(Part::markdown("text", "你"));
        message.part_mut("text").unwrap().append("好");
        assert_eq!(message.text(), "你好");
        assert!(message.part_mut("work/read").is_some());
        assert!(message.part_mut("read").is_none());
        assert!(message.part_mut("work/none").is_none());
    }

    #[test]
    fn actions_follow_the_state() {
        let action = |when| Action::new("a", "a").when(when);
        assert!(action(When::Settled).offered(false) && !action(When::Settled).offered(true));
        assert!(action(When::Live).offered(true) && !action(When::Live).offered(false));
        assert!(action(When::Always).offered(true) && action(When::Always).offered(false));
    }
}
