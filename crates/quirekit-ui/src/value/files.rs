//! Which files a control takes, and the system window that picks them.
use crate::{Toast, attachment::item::readable};
use gpui_kit::{App, PathPromptOptions, SharedString, Window};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Files that can be used, and why the others cannot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileChoice {
    /// The files that can be used.
    pub files: Vec<PathBuf>,
    /// The name of each refused file and the reason.
    pub refused: Vec<(SharedString, SharedString)>,
}

/// The same checks for files that were picked, dropped or pasted.
#[derive(Clone, Debug, Default)]
pub struct FileRule {
    types: Vec<SharedString>,
    max_size: Option<u64>,
    max_files: Option<usize>,
    multiple: bool,
}

impl FileRule {
    /// One file of any type and size.
    pub fn new() -> Self {
        Self::default()
    }

    /// Extensions without the dot, in any case.
    pub fn types<T: Into<SharedString>>(mut self, types: impl IntoIterator<Item = T>) -> Self {
        self.types = types.into_iter().map(Into::into).collect();
        self
    }

    /// The most bytes of a single file.
    pub fn max_size(mut self, bytes: u64) -> Self {
        self.max_size = Some(bytes);
        self
    }

    /// Take several files.
    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// Several files, up to this many together with those chosen before.
    pub fn max_files(mut self, files: usize) -> Self {
        self.max_files = Some(files);
        self.multiple()
    }

    /// How many more files fit beside the `taken` ones. A single file replaces
    /// the one before.
    pub fn room(&self, taken: usize) -> usize {
        match self.multiple {
            true => self
                .max_files
                .map_or(usize::MAX, |most| most.saturating_sub(taken)),
            false => 1,
        }
    }

    /// What the rule asks for, in words. Empty when it takes everything.
    pub fn describe(&self) -> String {
        let words = crate::locale().files;
        let mut parts = Vec::new();
        if !self.types.is_empty() {
            parts.push((words.types)(&self.names()));
        }
        if let Some(most) = self.max_size {
            parts.push((words.size)(&readable(most)));
        }
        if let Some(most) = self.max_files {
            parts.push((words.count)(most));
        }
        capital(&parts.join(crate::locale().comma))
    }

    fn names(&self) -> String {
        let names: Vec<_> = self.types.iter().map(|name| name.to_uppercase()).collect();
        names.join(crate::locale().separator)
    }

    /// Sort out `paths`, with `taken` files chosen before.
    pub fn check(&self, paths: &[PathBuf], taken: usize) -> FileChoice {
        let room = self.room(taken);
        let mut choice = FileChoice::default();
        for path in paths {
            match self.refusal(path) {
                Some(reason) => choice.refused.push((name(path), reason.into())),
                None if choice.files.len() == room => {
                    let reason = match (self.multiple, self.max_files) {
                        (true, Some(most)) => (crate::locale().files.too_many)(most),
                        _ => crate::locale().files.only_one.into(),
                    };
                    choice.refused.push((name(path), reason.into()));
                }
                None => choice.files.push(path.clone()),
            }
        }
        choice
    }

    fn refusal(&self, path: &Path) -> Option<String> {
        let Ok(file) = fs::metadata(path) else {
            return Some(crate::locale().files.unreadable.into());
        };
        if file.is_dir() {
            return Some(crate::locale().files.folder.into());
        }
        let extension = path.extension().unwrap_or_default().to_string_lossy();
        let fits = |one: &SharedString| one.eq_ignore_ascii_case(&extension);
        if !self.types.is_empty() && !self.types.iter().any(fits) {
            return Some((crate::locale().files.wrong_type)(&self.names()));
        }
        let most = self.max_size.filter(|most| file.len() > *most)?;
        Some((crate::locale().files.too_large)(&readable(most)))
    }
}

/// Starts a sentence that is put together from parts.
fn capital(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

fn name(path: &Path) -> SharedString {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned().into()
}

/// Open the system window for files. `done` gets what was picked, unchecked, or
/// nothing when the window was closed. The window cannot filter by type, so
/// check the files with the same rule. In a browser it only says that files
/// cannot be chosen.
pub fn pick_files(
    prompt: impl Into<SharedString>,
    rule: &FileRule,
    window: &mut Window,
    cx: &mut App,
    done: impl FnOnce(Option<Vec<PathBuf>>, &mut Window, &mut App) + 'static,
) {
    // A browser hands over the contents of a file but no path to it.
    if cfg!(target_family = "wasm") {
        Toast::new(crate::locale().files.unavailable).show(window, cx);
        return done(None, window, cx);
    }
    let picked = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: rule.multiple,
        prompt: Some(prompt.into()),
    });
    window
        .spawn(cx, async move |cx| {
            let paths = picked.await.ok().and_then(Result::ok).flatten();
            let _ = cx.update(|window, cx| done(paths, window, cx));
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::FileRule;
    use std::fs;

    #[test]
    fn every_refused_file_has_a_reason() {
        let folder = std::env::temp_dir().join(format!("quirekit-files-{}", std::process::id()));
        fs::create_dir_all(folder.join("相册.docx")).unwrap();
        let file = |name: &str, bytes: usize| {
            let path = folder.join(name);
            fs::write(&path, vec![0; bytes]).unwrap();
            path
        };
        let paths = [
            file("行程.DOCX", 8),
            file("地图.png", 8),
            file("长卷.docx", 4096),
            folder.join("相册.docx"),
            folder.join("不存在.docx"),
            file("附录.docx", 8),
            file("目录.docx", 8),
        ];
        let rule = FileRule::new()
            .types(["docx", "pdf"])
            .max_size(2048)
            .max_files(3);
        let choice = rule.check(&paths, 1);
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(choice.files, [paths[0].clone(), paths[5].clone()]);
        let reasons: Vec<_> = choice.refused.iter().map(|(_, why)| why.as_ref()).collect();
        assert_eq!(
            reasons,
            [
                "格式不符，只支持 DOCX、PDF",
                "文件超过 2 KB",
                "不能添加文件夹",
                "无法读取这个文件",
                "最多添加 3 个文件",
            ]
        );
        assert_eq!(
            rule.describe(),
            "支持 DOCX、PDF，单个不超过 2 KB，最多 3 个"
        );
        assert_eq!((rule.room(3), FileRule::new().room(1)), (0, 1));
    }
}
