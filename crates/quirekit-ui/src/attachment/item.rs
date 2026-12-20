//! A file as an attachment shows it, and what its name and size say.
use gpui_kit::{ImageSource, SharedString};

/// Where an attachment is on its way. The host moves it along.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentState {
    /// Here and usable.
    #[default]
    Ready,
    /// On its way; `progress` tells how far.
    Uploading,
    /// Not sent. It can be tried again.
    Failed,
    /// The file is gone or may not be read.
    Unavailable,
}

/// What someone can ask for. The host does it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentAction {
    /// Show the file.
    Open,
    /// Save the file.
    Download,
    /// Send it again.
    Retry,
    /// Take it away.
    Remove,
}

/// One attached file.
#[derive(Clone)]
pub struct AttachmentItem {
    /// Tells it from the others.
    pub id: SharedString,
    /// The file name, with its extension.
    pub name: SharedString,
    /// Size in bytes.
    pub size: Option<u64>,
    /// The picture itself, for a preview.
    pub picture: Option<ImageSource>,
    /// A smaller picture for the list.
    pub thumbnail: Option<ImageSource>,
    /// What the picture shows, for screen readers.
    pub alt: Option<SharedString>,
    /// Where it is on its way.
    pub state: AttachmentState,
    /// How much is sent, from 0 to 1.
    pub progress: Option<f32>,
    /// Shown in place of the size, such as why it failed.
    pub status: Option<SharedString>,
    /// What can be done with it.
    pub actions: Vec<AttachmentAction>,
}

impl AttachmentItem {
    /// A file that is ready, without a picture or actions.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            size: None,
            picture: None,
            thumbnail: None,
            alt: None,
            state: AttachmentState::default(),
            progress: None,
            status: None,
            actions: Vec::new(),
        }
    }

    setters! {
        /// Size in bytes.
        some size: u64;
        /// The picture itself, for a file that is one. Without a `thumbnail` a small copy
        /// is drawn.
        maybe picture: ImageSource;
        /// A small version of the picture.
        maybe thumbnail: ImageSource;
        /// What the picture shows. Its name is used otherwise.
        maybe alt: SharedString;
        /// Where it is on its way.
        value state: AttachmentState;
        /// How much is uploaded, from 0 to 1.
        some progress: f32;
        /// Say more than the state does, such as why it failed.
        maybe status: SharedString;
    }

    /// What can be asked for. Only those that make sense in the state show.
    pub fn actions(mut self, actions: impl IntoIterator<Item = AttachmentAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    pub(super) fn offered(&self) -> Vec<AttachmentAction> {
        let mut offered = Vec::new();
        for action in &self.actions {
            let fits = match action {
                AttachmentAction::Remove => true,
                AttachmentAction::Retry => matches!(
                    self.state,
                    AttachmentState::Failed | AttachmentState::Unavailable
                ),
                _ => self.state == AttachmentState::Ready,
            };
            if fits && !offered.contains(action) {
                offered.push(*action);
            }
        }
        offered
    }

    /// The picture to draw small, unless the file is gone.
    pub(super) fn shown(&self) -> Option<&ImageSource> {
        (self.state != AttachmentState::Unavailable)
            .then(|| self.thumbnail.as_ref().or(self.picture.as_ref()))
            .flatten()
    }

    pub(super) fn is_picture(&self) -> bool {
        self.picture.is_some() || self.thumbnail.is_some()
    }

    /// The kind and the size, such as `PDF · 1.2 MB`.
    pub(super) fn meta(&self) -> String {
        let kind = extension(&self.name).map(|at| self.name[at + 1..].to_uppercase());
        let size = self.size.map(readable);
        let parts = [kind, size].into_iter().flatten().collect::<Vec<_>>();
        parts.join(" · ")
    }
}

pub(crate) fn readable(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024. && unit + 1 < UNITS.len() {
        size /= 1024.;
        unit += 1;
    }
    let text = format!("{size:.1}");
    format!("{} {}", text.trim_end_matches(".0"), UNITS[unit])
}

/// Where the extension begins, at its dot.
fn extension(name: &str) -> Option<usize> {
    let at = name.rfind('.')?;
    let letters = &name[at + 1..];
    let fits = letters
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-');
    (fits && (1..=10).contains(&letters.len())).then_some(at)
}

const fn joins(c: char) -> bool {
    matches!(c, '_' | '.' | ' ' | '-')
}

/// Where a version such as `v2`, `第3版` or `(1)` begins at the end of `stem`.
fn revision(stem: &str) -> Option<usize> {
    let digits = |text: &str, most: usize| {
        (1..=most).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit())
    };
    for (open, close) in [('第', '版'), ('(', ')'), ('（', '）')] {
        if let Some(inner) = stem.strip_suffix(close)
            && let Some(at) = inner.rfind(open)
            && digits(&inner[at + open.len_utf8()..], 4)
        {
            return Some(at);
        }
    }
    let at = stem.rfind(['v', 'V'])?;
    let number = &stem[at + 1..];
    let fits = match number.split_once('.') {
        Some((whole, part)) => digits(whole, 4) && digits(part, 3),
        None => digits(number, 4),
    };
    let before = stem[..at].chars().next_back();
    fits.then(|| match before {
        Some(c) if joins(c) => at - 1,
        _ => at,
    })
}

/// A long name is cut before its last part, which tells versions apart.
pub(super) fn parts(name: &str) -> (&str, &str) {
    let stem = match extension(name) {
        Some(at) if at > 0 => &name[..at],
        _ => name,
    };
    let last = || {
        let at = stem.rfind(joins)?;
        let token = &stem[at + 1..];
        let short = (1..=6).contains(&token.chars().count());
        (short && token.chars().all(char::is_alphanumeric)).then_some(at)
    };
    let at = revision(stem).or_else(last).filter(|at| *at > 0);
    name.split_at(at.unwrap_or(stem.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_of_a_name_stays_whole() {
        assert_eq!(parts("季度研究报告.pdf"), ("季度研究报告", ".pdf"));
        assert_eq!(parts("报告-v2.1.pdf"), ("报告", "-v2.1.pdf"));
        assert_eq!(parts("报告第3版.docx"), ("报告", "第3版.docx"));
        assert_eq!(parts("报告(1).docx"), ("报告", "(1).docx"));
        assert_eq!(parts("photo_IMG042.heic"), ("photo", "_IMG042.heic"));
        assert_eq!(parts("没有扩展名"), ("没有扩展名", ""));
        assert_eq!(parts(".gitignore"), (".gitignore", ""));
    }

    #[test]
    fn the_kind_and_size_are_readable() {
        let meta = |name: &str, size| AttachmentItem::new("a", name.to_owned()).size(size).meta();
        assert_eq!(meta("a.pdf", 248_320), "PDF · 242.5 KB");
        assert_eq!(meta("a.zip", 7_340_032), "ZIP · 7 MB");
        assert_eq!(meta("a", 12), "12 B");
    }

    #[test]
    fn only_actions_that_fit_the_state_are_offered() {
        use AttachmentAction::{Download, Open, Remove, Retry};
        let item = AttachmentItem::new("a", "a.pdf").actions([Open, Retry, Remove, Download, Open]);
        assert_eq!(item.offered(), [Open, Remove, Download]);
        let failed = item.state(AttachmentState::Failed);
        assert_eq!(failed.offered(), [Retry, Remove]);
    }
}
