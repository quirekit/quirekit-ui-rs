//! Changes the language under an open window. GPUI Kit keeps its language for the
//! whole process, so this stays apart from the other tests.
extern crate gpui_kit as gpui;

use gpui_kit::{
    Context, Entity, TestAppContext, VisualTestContext, Window, base::Root, div, prelude::*, px,
    size, test::TestWindowExt,
};
use quirekit_ui::{
    CalendarState, Colors, Controls, FormField, FormState, IconName, Locale, apply_theme, locale,
    set_locale,
};

struct Page {
    calendar: Entity<CalendarState>,
    form: Entity<FormState>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Controls::desktop(Colors::current(cx));
        div()
            .size_full()
            .child(ui.calendar(&self.calendar))
            .child(ui.emoji_picker("emoji", |_, _, _| {}))
            .child(ui.form("form", &self.form))
            .child(
                div().id("wrong").test_support().aria_label(
                    self.form
                        .read(cx)
                        .error("name")
                        .cloned()
                        .unwrap_or_default(),
                ),
            )
    }
}

use gpui_kit::TestSupportExt;

fn label(id: &'static str, cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.find(id).label().unwrap_or_default().to_string()
    })
}

#[gpui_kit::test]
fn an_open_window_follows_the_language(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(apply_theme);
    let mut page = None;
    let window = cx.open_window(size(px(900.), px(1200.)), |window, cx| {
        let view = cx.new(|cx| Page {
            calendar: cx.new(CalendarState::new),
            form: cx.new(|cx| {
                let name = FormField::new("name", "Name").required(|_| true);
                let save = |_: &mut Window, _: &mut gpui_kit::App| gpui_kit::Task::ready(Ok(()));
                FormState::new([name], save, window, cx)
            }),
        });
        page = Some(view.clone());
        Root::new(view, window, cx)
    });
    let page = page.unwrap();
    let cx = &mut VisualTestContext::from_window(window.into(), cx);
    cx.update(|_, cx| {
        let form = page.read(cx).form.clone();
        form.update(cx, |form, cx| form.validate(cx)).detach();
    });
    assert_eq!(label("calendar", cx), "日历");
    assert_eq!(label("query", cx), "搜索表情");
    assert_eq!(label("wrong", cx), "请填写Name");
    assert_eq!(&*gpui_kit::component::locale(), "zh-CN");
    assert_eq!(IconName::Close.label(), "关闭");

    cx.update(|_, cx| set_locale(Locale::english(), cx));
    cx.run_until_parked();
    assert_eq!(label("calendar", cx), "Calendar");
    assert_eq!(label("query", cx), "Search emoji");
    assert_eq!(label("wrong", cx), "Enter Name");
    assert_eq!(&*gpui_kit::component::locale(), "en");
    assert_eq!(IconName::Close.label(), "Close");

    // The host changes one text, and names one icon.
    let mut own = Locale::english();
    own.date.calendar = "Dates";
    own.name = |named| match named.key {
        "close" => "Shut",
        _ => named.english,
    };
    cx.update(|_, cx| set_locale(own, cx));
    cx.run_until_parked();
    assert_eq!(label("calendar", cx), "Dates");
    assert_eq!(label("query", cx), "Search emoji");
    assert_eq!(IconName::Close.label(), "Shut");
    assert_eq!(IconName::Check.label(), locale().common.confirm);

    // A change of the theme keeps the language.
    cx.update(|_, cx| apply_theme(cx));
    assert_eq!(&*gpui_kit::component::locale(), "en");
}
