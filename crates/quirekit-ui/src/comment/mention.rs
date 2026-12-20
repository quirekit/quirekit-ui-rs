//! People named in a comment after an @.
use gpui_kit::{
    App, SharedString, Task,
    component::input::{InlineToken, InputContent},
};
use std::{ops::Range, rc::Rc};

/// The most people offered at once.
pub(super) const OFFERED: usize = 6;

/// Someone who can be named. They are written as the link `[@name](<url>)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommentMention {
    pub(super) name: SharedString,
    pub(super) url: SharedString,
    pub(super) description: Option<SharedString>,
}

impl CommentMention {
    /// A person with the address that identifies them.
    pub fn new(name: impl Into<SharedString>, url: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            url: url.into(),
            description: None,
        }
    }

    setters! {
        /// What tells people of the same name apart.
        maybe description: SharedString;
    }

    /// The name that is shown.
    pub fn name(&self) -> &SharedString {
        &self.name
    }

    /// The address that identifies them.
    pub fn url(&self) -> &SharedString {
        &self.url
    }

    /// How the person is written in the text of a comment.
    pub fn link(&self) -> String {
        let name = self.name.strip_prefix('@').unwrap_or(&self.name);
        let (name, url) = (escape(name, "[]*_`<>"), escape(&self.url, "<>"));
        format!("[@{name}](<{url}>)")
    }

    /// Everyone `text` names, in order, for telling them.
    pub fn all_in(text: &str) -> Vec<Self> {
        let people = written(text).into_iter();
        people
            .map(|one| Self::new(one.label[1..].to_owned(), one.url))
            .collect()
    }

    /// Whether `text` names the person, for telling them.
    pub fn is_in(&self, text: &str) -> bool {
        text.contains(&self.link())
    }
}

type Find = Rc<dyn Fn(&str, &mut App) -> Task<Option<Vec<CommentMention>>>>;

/// Where the people offered after an @ come from.
#[derive(Clone)]
pub struct CommentPeople(pub(super) People);

#[derive(Clone)]
pub(super) enum People {
    Known(Rc<[CommentMention]>),
    Found(Find),
}

impl CommentPeople {
    /// Ask for the people who match what follows the @. `None` says that they
    /// could not be looked up. A search that a newer one replaces is dropped.
    pub fn find(
        find: impl Fn(&str, &mut App) -> Task<Option<Vec<CommentMention>>> + 'static,
    ) -> Self {
        Self(People::Found(Rc::new(find)))
    }

    pub(super) fn none() -> Self {
        Self(People::Known(Rc::new([])))
    }

    pub(super) fn is_empty(&self) -> bool {
        matches!(&self.0, People::Known(people) if people.is_empty())
    }
}

impl<T: Into<Rc<[CommentMention]>>> From<T> for CommentPeople {
    fn from(people: T) -> Self {
        Self(People::Known(people.into()))
    }
}

/// A person written as a link in the text of a comment.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Written {
    pub range: Range<usize>,
    /// The name with its @.
    pub label: String,
    pub url: String,
}

impl Written {
    /// Whether the link may be followed: a path, a page or an address to write to.
    pub(crate) fn is_safe(&self) -> bool {
        let blank = |c: char| c <= ' ' || c == '\u{7f}';
        if self.url.is_empty() || self.url.contains(blank) {
            return false;
        }
        let before = self.url.split(['/', '?', '#']).next().unwrap_or_default();
        before.split_once(':').is_none_or(|(scheme, _)| {
            ["http", "https", "mailto"]
                .iter()
                .any(|one| scheme.eq_ignore_ascii_case(one))
        })
    }
}

/// Every link in `text` whose label starts with an @.
pub(super) fn written(text: &str) -> Vec<Written> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("[@").map(|at| at + from) {
        from = at + 2;
        let before = &text[..at];
        let escapes = before.len() - before.trim_end_matches('\\').len();
        if escapes % 2 == 1 || before.ends_with('!') {
            continue;
        }
        if let Some(one) = link_at(text, at) {
            from = one.range.end;
            found.push(one);
        }
    }
    found
}

fn link_at(text: &str, at: usize) -> Option<Written> {
    let name = at + 1;
    let close = until(text, name, ']')?;
    let label = unescape(&text[name..close]);
    let rest = text[close + 1..].strip_prefix('(')?;
    let open = close + 2;
    let (url, end) = if rest.starts_with('<') {
        let end = until(text, open + 1, '>')?;
        text[end + 1..].starts_with(')').then_some(())?;
        (&text[open + 1..end], end + 2)
    } else {
        let end = until(text, open, ')')?;
        let url = &text[open..end];
        let plain = !url.contains(|c: char| c.is_whitespace() || "(<".contains(c));
        plain.then_some((url, end + 1))?
    };
    let named = label.chars().count() > 1 && !label.contains(char::is_control);
    named.then(|| Written {
        range: at..end,
        label,
        url: unescape(url),
    })
}

/// Where `close` first stands from `from` on, on the same line and not escaped.
fn until(text: &str, from: usize, close: char) -> Option<usize> {
    let mut escaped = false;
    for (at, c) in text[from..].char_indices() {
        match c {
            '\n' => return None,
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            c if c == close => return Some(from + at),
            '[' | '<' => return None,
            _ => {}
        }
    }
    None
}

fn unescape(text: &str) -> String {
    const NAMED: [(&str, char); 5] = [
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&quot;", '"'),
        ("&#39;", '\''),
    ];
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let next = rest[c.len_utf8()..].chars().next();
        if let Some(next) = next.filter(|next| c == '\\' && next.is_ascii_punctuation()) {
            plain.push(next);
            rest = &rest[2..];
        } else if let Some((name, c)) = NAMED.iter().find(|(name, _)| rest.starts_with(name)) {
            plain.push(*c);
            rest = &rest[name.len()..];
        } else {
            plain.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    plain
}

/// `text` with everyone it names as one piece that shows only the name.
pub(super) fn marked(text: SharedString) -> InputContent {
    let people = written(&text);
    people
        .into_iter()
        .fold(InputContent::new(text), |content, one| {
            let token = one.token(&content.text()[one.range.clone()]);
            let marked = content.clone().with_token(one.range.clone(), token);
            marked.unwrap_or(content)
        })
}

impl Written {
    fn token(&self, text: &str) -> InlineToken {
        InlineToken::new(self.url.clone(), text.to_owned()).with_label(self.label.clone())
    }
}

fn escape(text: &str, special: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        if c == '&' {
            escaped.push_str("&amp;");
            continue;
        }
        if c == '\\' || special.contains(c) {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

/// The name being typed before `caret`: where its @ is, and what follows.
/// The @ starts the text or follows a blank.
pub(super) fn typed(text: &str, caret: usize) -> Option<(usize, &str)> {
    let before = text.get(..caret)?;
    let at = before.rfind('@')?;
    let name = &before[at + 1..];
    let starts = before[..at]
        .chars()
        .next_back()
        .is_none_or(char::is_whitespace);
    let fits = name.chars().count() <= 32
        && !name.contains(|c: char| c.is_whitespace() || "[]()".contains(c));
    (starts && fits).then_some((at, name))
}

pub(super) fn matching(people: &[CommentMention], name: &str) -> Vec<CommentMention> {
    let name = name.to_lowercase();
    let has = |text: &SharedString| text.to_lowercase().contains(&name);
    people
        .iter()
        .filter(|one| has(&one.name) || one.description.as_ref().is_some_and(has))
        .take(OFFERED)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_looked_up_after_an_at_sign() {
        assert_eq!(typed("请 @林", "请 @林".len()), Some((4, "林")));
        assert_eq!(typed("@", 1), Some((0, "")));
        assert_eq!(typed("a@b", 3), None, "an address");
        assert_eq!(typed("@林舟 好", "@林舟 好".len()), None);
        assert_eq!(typed("@林", 2), None, "inside a character");
    }

    #[test]
    fn a_person_is_written_as_a_link() {
        let one = CommentMention::new("林[舟]", "https://example.com/a?b&c");
        let link = r"[@林\[舟\]](<https://example.com/a?b&amp;c>)";
        assert_eq!(one.link(), link);
        assert!(one.is_in(&format!("请 {link} 确认")));
    }

    #[test]
    fn links_to_people_are_found_in_the_text() {
        let one = CommentMention::new(r"林[舟] & a\b", "https://example.com/a?b&c=<1>");
        let text = format!("请 {} 确认，见 [文档](https://example.com)", one.link());
        let found = written(&text);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].label, r"@林[舟] & a\b");
        assert_eq!(found[0].url, "https://example.com/a?b&c=<1>");
        assert_eq!(&text[found[0].range.clone()], one.link());
        assert_eq!(CommentMention::all_in(&text), [one]);

        let plain = written("[@小林](#member-lin)、[@陈](<b>)");
        assert_eq!(plain.len(), 2);
        assert_eq!(plain[0].url, "#member-lin");
        for other in [
            r"\[@林](<a>)",
            "![@林](<a>)",
            "[@](<a>)",
            "[@林]",
            "[@林](<a>",
            "[@林](a b)",
            "[@林\n](<a>)",
        ] {
            assert_eq!(written(other), [], "{other}");
        }
    }

    #[test]
    fn only_pages_and_mail_can_be_opened() {
        let safe = |url: &str| written(&format!("[@a](<{url}>)"))[0].is_safe();
        for url in ["#lin", "/team/lin", "https://a.b/c:d", "MAILTO:a@b.c"] {
            assert!(safe(url), "{url}");
        }
        for url in ["javascript:alert(1)", "pptx-author:a", "a b"] {
            assert!(!safe(url), "{url}");
        }
    }

    #[test]
    fn marking_people_keeps_the_text() {
        let text = format!("{}，好", CommentMention::new("林舟", "/lin").link());
        let content = marked(text.clone().into());
        assert_eq!(content.text().as_ref(), text);
        assert_eq!(content.tokens().len(), 1);
        assert_eq!(content.tokens()[0].token().label().as_ref(), "@林舟");
    }

    #[test]
    fn people_match_by_name_or_description() {
        let people = [
            CommentMention::new("陈思", "a").description("设计"),
            CommentMention::new("林舟", "b").description("运营"),
        ];
        let names = |text| {
            let found = matching(&people, text);
            found.iter().map(|one| one.name.clone()).collect::<Vec<_>>()
        };
        assert_eq!(names("运"), ["林舟"]);
        assert_eq!(names("").len(), 2);
        assert!(names("王").is_empty());
    }
}
