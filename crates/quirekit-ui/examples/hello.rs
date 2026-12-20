//! The smallest application: a field, a button and a message.
use gpui_kit::{component::input::InputState, *};
use quirekit_ui::{ButtonKind, Colors, Controls, Locale, Toast, Tone};

struct Hello {
    title: Entity<InputState>,
}

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::current(cx);
        let ui = Controls::desktop(colors);
        let title = self.title.clone();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .bg(colors.surface)
            .child(div().w(px(240.)).child(ui.input("title", "Title", &title)))
            .child(
                ui.button("save", "Save", ButtonKind::Primary)
                    .on_click(move |_, window, cx| {
                        Toast::new(format!("Saved {}", title.read(cx).value()))
                            .tone(Tone::Success)
                            .show(window, cx);
                    }),
            )
    }
}

fn main() {
    application().with_assets(quirekit_ui::Assets).run(|cx| {
        gpui_kit::init(cx);
        quirekit_ui::set_locale(Locale::english(), cx);
        quirekit_ui::apply_theme(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            let title = cx.new(|cx| InputState::new(window, cx).default_value("Draft"));
            cx.new(|_| Hello { title })
        })
        .detach_and_log_err(cx);
    });
}
