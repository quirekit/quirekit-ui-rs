//! Files of the demo: picked, pasted or dropped, with an upload that only looks like one.
use super::{Talk, pause};
use gpui_kit::{App, AsyncApp, Context, SharedString, Task, WeakEntity, Window};
use quirekit_chat::Incoming;
use quirekit_gallery::t;
use quirekit_ui::{AttachmentAction, AttachmentItem, AttachmentState, FileRule, pick_files};
use std::{collections::HashMap, path::PathBuf};

const LARGEST: u64 = 20 * 1024 * 1024;
const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];

#[derive(Default)]
pub(super) struct Files {
    paths: HashMap<SharedString, PathBuf>,
    uploads: HashMap<SharedString, Task<()>>,
}

fn rule() -> FileRule {
    FileRule::new().multiple().max_size(LARGEST)
}

fn item(id: SharedString, file: &Incoming) -> AttachmentItem {
    let item = match file {
        Incoming::File(path) => {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let size = std::fs::metadata(path).map_or(0, |it| it.len());
            let picture = path
                .extension()
                .is_some_and(|end| PICTURES.iter().any(|it| end.eq_ignore_ascii_case(it)));
            let item = AttachmentItem::new(id, name.into_owned()).size(size);
            match picture {
                true => item.picture(path.clone()),
                false => item,
            }
        }
        Incoming::Image(image) => {
            AttachmentItem::new(id, t("粘贴的图片.png")).picture(image.clone())
        }
    };
    item.actions([
        AttachmentAction::Open,
        AttachmentAction::Retry,
        AttachmentAction::Remove,
    ])
}

impl Talk {
    pub(super) fn pick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.weak_entity();
        pick_files(
            t("添加附件"),
            &rule(),
            window,
            cx,
            move |picked, _, cx| {
                let files: Vec<_> = picked.into_iter().flatten().map(Incoming::File).collect();
                let _ = this.update(cx, |this, cx| this.add_files(&files, cx));
            },
        );
    }

    pub(super) fn add_files(&mut self, files: &[Incoming], cx: &mut Context<Self>) {
        for file in files {
            self.count += 1;
            let id = SharedString::from(format!("file{}", self.count));
            let mut item = item(id.clone(), file);
            if let Incoming::File(path) = file {
                self.files.paths.insert(id.clone(), path.clone());
                item.actions
                    .retain(|it| *it != AttachmentAction::Open || path.exists());
            } else {
                item.actions.retain(|it| *it != AttachmentAction::Open);
            }
            self.change(cx, |all| all.push(item));
            self.upload(&id, cx);
        }
    }

    pub(super) fn on_file(
        &mut self,
        id: &SharedString,
        act: AttachmentAction,
        cx: &mut Context<Self>,
    ) {
        match act {
            AttachmentAction::Open => self.open_file(id, cx),
            AttachmentAction::Retry => self.upload(id, cx),
            AttachmentAction::Remove => {
                self.files.uploads.remove(id);
                self.change(cx, |all| all.retain(|it| it.id != *id));
            }
            AttachmentAction::Download => {}
        }
    }

    pub(super) fn open_file(&self, id: &SharedString, cx: &mut App) {
        if let Some(path) = self.files.paths.get(id) {
            cx.open_with_system(path);
        }
    }

    fn upload(&mut self, id: &SharedString, cx: &mut Context<Self>) {
        let refused = self.files.paths.get(id).and_then(|path| {
            let choice = rule().check(std::slice::from_ref(path), 0);
            choice.refused.into_iter().next().map(|(_, reason)| reason)
        });
        if let Some(reason) = refused {
            self.state(id, AttachmentState::Failed, None, Some(reason), cx);
            return;
        }
        self.state(id, AttachmentState::Uploading, None, None, cx);
        let name = id.clone();
        let task = cx.spawn(async move |this, cx| {
            let _ = send(&this, &name, cx).await;
        });
        self.files.uploads.insert(id.clone(), task);
    }

    fn state(
        &self,
        id: &SharedString,
        state: AttachmentState,
        progress: Option<f32>,
        status: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.change(cx, |all| {
            if let Some(item) = all.iter_mut().find(|it| it.id == *id) {
                (item.state, item.progress, item.status) = (state, progress, status);
            }
        });
    }

    fn change(&self, cx: &mut Context<Self>, change: impl FnOnce(&mut Vec<AttachmentItem>)) {
        self.composer.update(cx, |composer, cx| {
            let mut all = composer.attachments().to_vec();
            change(&mut all);
            composer.set_attachments(all, cx);
        });
    }
}

async fn send(this: &WeakEntity<Talk>, id: &SharedString, cx: &mut AsyncApp) -> Option<()> {
    pause(600, cx).await;
    for part in 1..=8 {
        this.update(cx, |this, cx| {
            let done = part as f32 / 8.;
            this.state(id, AttachmentState::Uploading, Some(done), None, cx);
        })
        .ok()?;
        pause(150, cx).await;
    }
    this.update(cx, |this, cx| {
        this.state(id, AttachmentState::Ready, None, None, cx);
    })
    .ok()
}
