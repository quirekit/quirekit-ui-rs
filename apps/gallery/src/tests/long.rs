//! Lists of ten thousand rows build only the rows in view.
use super::*;
use gpui_kit::{
    Bounds, Entity, IntoElement, Pixels, Render, ScrollHandle, SharedString, WindowHandle, point,
    size,
};
use quirekit_ui::{Column, Controls, TreeNode};
use std::{rc::Rc, time::Instant};

const COUNT: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Table,
    Tree,
}

struct Long {
    kind: Kind,
    height: Option<f32>,
    built: Rc<std::cell::Cell<usize>>,
    nodes: Rc<[TreeNode]>,
    open: Vec<SharedString>,
    chosen: Option<SharedString>,
}

impl Render for Long {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Controls::desktop(Colors::current(cx));
        let chosen = self.chosen.clone();
        let content = match self.kind {
            Kind::Table => {
                let built = self.built.clone();
                let columns = [Column::new("名称"), Column::new("大小").width(92.).end()];
                let table = ui.table("long", "文件", columns, COUNT, move |at, _, _| {
                    built.set(built.get() + 1);
                    [format!("第 {at} 行"), format!("{at} KB")]
                        .map(|text| div().child(text).into_any_element())
                        .into()
                });
                let table = match self.height {
                    Some(height) => table.height(height),
                    None => table,
                };
                table
                    .on_select(cx.listener(|this, at: &usize, _, cx| {
                        this.chosen = Some(at.to_string().into());
                        cx.notify();
                    }))
                    .into_any_element()
            }
            Kind::Tree => {
                let tree = ui.tree(
                    "long",
                    "目录",
                    self.nodes.clone(),
                    &self.open,
                    |_, _, _| {},
                    cx.listener(|this, key: &SharedString, _, cx| {
                        this.chosen = Some(key.clone());
                        cx.notify();
                    }),
                );
                let tree = match self.height {
                    Some(height) => tree.height(height),
                    None => tree,
                };
                tree.selected(chosen).into_any_element()
            }
        };
        div().size_full().child(content)
    }
}

fn open(
    cx: &mut TestAppContext,
    kind: Kind,
    height: Option<f32>,
) -> (WindowHandle<Root>, Entity<Long>) {
    cx.update(gpui_kit::init);
    cx.update(quirekit_ui::apply_theme);
    let mut long = None;
    let handle = cx.open_window(size(px(600.), px(600.)), |window, cx| {
        let view =
            cx.new(|_| Long {
                kind,
                height,
                built: Rc::default(),
                nodes: (0..COUNT / 100)
                    .map(|at| {
                        TreeNode::new(format!("{at}"), format!("第 {at} 卷")).children((0..99).map(
                            |page| TreeNode::new(format!("{at}-{page}"), format!("第 {page} 篇")),
                        ))
                    })
                    .collect(),
                open: (0..COUNT / 100).map(|at| at.to_string().into()).collect(),
                chosen: None,
            });
        long = Some(view.clone());
        Root::new(view, window, cx)
    });
    (handle, long.unwrap())
}

fn step(cx: &mut TestAppContext, at: WindowHandle<Root>, run: impl FnOnce(&mut Window, &mut App)) {
    cx.update_window(at.into(), |_, w, cx| {
        w.render_frame(cx);
        run(w, cx);
    })
    .unwrap();
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_long_table_builds_the_rows_in_view_and_reaches_the_last_by_key(cx: &mut TestAppContext) {
    let (at, long) = open(cx, Kind::Table, Some(380.));
    step(cx, at, |w, _| {
        assert!(w.try_find(("row", 9usize)).is_some());
        assert!(w.try_find(("row", 40usize)).is_none());
    });
    let built = cx.read_entity(&long, |long, _| long.built.get());
    assert!(built < 200, "{built} rows were built");
    step(cx, at, |w, cx| w.click(("row", 3usize), cx));
    cx.read_entity(&long, |long, _| {
        assert_eq!(long.chosen.as_deref(), Some("3"))
    });
    step(cx, at, |w, cx| w.press("end", cx));
    step(cx, at, |w, cx| {
        assert!(w.try_find(("row", COUNT - 1)).is_some());
        assert!(w.try_find(("row", 3usize)).is_none());
        w.press("pageup", cx);
    });
    step(cx, at, |w, cx| w.press("enter", cx));
    cx.read_entity(&long, |long, _| {
        assert_eq!(long.chosen.as_deref(), Some("9990"))
    });
}

#[gpui_kit::test]
fn a_long_tree_keeps_the_selected_row_in_view(cx: &mut TestAppContext) {
    let (at, long) = open(cx, Kind::Tree, Some(320.));
    step(cx, at, |w, cx| {
        assert!(w.try_find("0-5").is_some());
        assert!(w.try_find("0-60").is_none());
        w.click("0-5", cx);
    });
    step(cx, at, |w, cx| w.press("pagedown", cx));
    cx.read_entity(&long, |long, _| {
        assert_eq!(long.chosen.as_deref(), Some("0-14"))
    });
    step(cx, at, |w, cx| {
        assert_eq!(w.find("0-14").selected(), Some(true));
        w.press("end", cx);
    });
    step(cx, at, |w, _| {
        assert_eq!(w.find("99-98").selected(), Some(true));
        assert!(w.try_find("0-14").is_none());
    });
}

/// A tree in a scrolling area that belongs to the host.
struct Followed {
    scroll: ScrollHandle,
    chosen: SharedString,
}

impl Render for Followed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Controls::desktop(Colors::current(cx));
        let nodes: Vec<_> = (0..40)
            .map(|at| TreeNode::new(format!("row-{at}"), format!("第 {at} 节")))
            .collect();
        ui.scroll_area("area")
            .scroll(self.scroll.clone())
            .h(px(200.))
            .child(
                ui.tree("outline", "大纲", nodes, &[], |_, _, _| {}, |_, _, _| {})
                    .selected(Some(self.chosen.clone()))
                    .ink_only()
                    .follow(self.scroll.clone()),
            )
    }
}

#[gpui_kit::test]
fn the_area_around_a_tree_follows_its_selected_row(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let scroll = ScrollHandle::new();
    let mut view = None;
    let at = cx.open_window(size(px(300.), px(300.)), |window, cx| {
        let followed = cx.new(|_| Followed {
            scroll: scroll.clone(),
            chosen: "row-20".into(),
        });
        view = Some(followed.clone());
        Root::new(followed, window, cx)
    });
    let view = view.unwrap();
    let shows = |cx: &mut TestAppContext, row: &'static str, edge: fn(Bounds<Pixels>) -> Pixels| {
        step(cx, at, |_, _| ());
        step(cx, at, |w, _| {
            assert_eq!(edge(w.find(row).bounds()), edge(scroll.bounds()), "{row}");
        });
    };
    shows(cx, "row-20", |it| it.bottom());
    let choose = |cx: &mut TestAppContext, row: &'static str| {
        cx.update(|cx| {
            view.update(cx, |view, cx| {
                view.chosen = row.into();
                cx.notify();
            })
        });
    };
    choose(cx, "row-3");
    shows(cx, "row-3", |it| it.top());
    // A row in view moves nothing, and scrolling by hand stays where it goes.
    choose(cx, "row-5");
    shows(cx, "row-3", |it| it.top());
    let top = point(px(0.), px(0.));
    scroll.set_offset(top);
    step(cx, at, |w, _| w.refresh());
    step(cx, at, |_, _| ());
    assert_eq!(scroll.offset(), top);
}

/// Run one at a time with `-- --ignored --nocapture long_cost`, so the memory of one run is
/// not counted in the next.
#[gpui_kit::test]
#[ignore]
fn long_cost(cx: &mut TestAppContext) {
    let resident = || {
        let id = std::process::id().to_string();
        let out = std::process::Command::new("ps")
            .args(["-o", "rss=", "-p", &id])
            .output();
        let text = String::from_utf8(out.unwrap().stdout).unwrap();
        text.trim().parse::<f64>().unwrap() / 1024.
    };
    for kind in [Kind::Table, Kind::Tree] {
        for height in [Some(400.), None] {
            let before = resident();
            let (at, _) = open(cx, kind, height);
            let mut times: Vec<_> = (0..if height.is_some() { 60 } else { 8 })
                .map(|frame| {
                    cx.update_window(at.into(), |_, w, cx| {
                        if height.is_some() {
                            let by = point(px(0.), px(-(frame as f32) * 60.));
                            w.scroll("long", gpui_kit::ScrollDelta::Pixels(by), cx);
                        }
                        w.refresh();
                        let start = Instant::now();
                        w.draw(cx).clear(cx);
                        start.elapsed()
                    })
                    .unwrap()
                })
                .collect();
            times.sort();
            eprintln!(
                "{kind:?} height {height:?}: median {:.2?}, max {:.2?}, +{:.0} MB",
                times[times.len() / 2],
                times[times.len() - 1],
                resident() - before
            );
        }
    }
}
