use super::*;

// Query the cursor the rendered frame resolved at the hit point, not a builder's style.
#[gpui_kit::test]
fn pointer_follows_the_active_target(cx: &mut TestAppContext) {
    let (window, _) = open_gallery(cx, 1060., 920.);
    let mut check = |click: Option<&'static str>, targets: &[(&'static str, &'static str)]| {
        if let Some(id) = click {
            cx.update_window(window.into(), |_, w, cx| {
                w.render_frame(cx);
                match id {
                    "menu-copy" => w.within("rows").click(("item", 0usize), cx),
                    _ if id.starts_with(char::is_uppercase) => open_page(w, id, cx),
                    _ => w.click(id, cx),
                }
            })
            .unwrap();
        }
        for &(id, expected) in targets {
            cx.update_window(window.into(), |_, w, cx| match id {
                "more" => w.within("demo-stepper").hover(id, cx),
                "copies-less" => w.within("copies").hover("less", cx),
                "menu-copy" => w.within("rows").hover(("item", 0usize), cx),
                "menu-paste" => w.within("rows").hover(("item", 2usize), cx),
                "demo-ink" | "demo-alignment" => w.within(id).hover(0usize, cx),
                _ => w.hover(id, cx),
            })
            .unwrap();
            let style = cx.update(|app| {
                app.debug_state()["windows"][0]["cursor_style"]
                    .as_str()
                    .unwrap_or("Arrow")
                    .to_string()
            });
            assert_eq!(style, expected, "hovering {id}");
        }
    };
    let hand = "PointingHand";
    let text = "IBeam";
    let disabled = "OperationNotAllowed";
    check(
        None,
        &[
            ("docs", hand),
            ("reset", disabled),
            ("settings", hand),
            ("bold", hand),
            ("title", text),
            ("clear", hand),
        ],
    );
    check(
        Some("docs"),
        &[
            ("Button", hand),
            ("tab-api", hand),
            ("tab-examples", hand),
            ("tab-interaction", hand),
            ("docs-search", text),
            ("demo-input", text),
            ("demo-readonly", text),
            ("demo-disabled", disabled),
            ("demo-reset", hand),
            ("demo-code", hand),
        ],
    );
    check(
        Some("Button"),
        &[("demo-button", hand), ("demo-inactive", disabled)],
    );
    check(
        Some("Checkbox"),
        &[("demo-header", hand), ("demo-watermark", disabled)],
    );
    check(Some("Switch"), &[("demo-remind", hand)]);
    check(Some("demo-switch"), &[("demo-remind", disabled)]);
    check(
        Some("RadioGroup"),
        &[("demo-radio-1", hand), ("demo-radio-3", disabled)],
    );
    check(Some("Segmented"), &[("demo-segment-0", hand)]);
    check(
        Some("Tabs"),
        &[("demo-comments", hand), ("scope-team", disabled)],
    );
    check(Some("Select"), &[("demo-font", hand), ("street", disabled)]);
    check(
        Some("city"),
        &[("city-suzhou", hand), ("city-shaoxing", disabled)],
    );
    check(Some("Menu"), &[("demo-menu-button", hand)]);
    check(
        Some("demo-menu-button"),
        &[("menu-copy", hand), ("menu-paste", disabled)],
    );
    check(Some("menu-copy"), &[("demo-menu-button", hand)]);
    check(
        Some("Stepper"),
        &[("more", hand), ("copies-less", disabled)],
    );
    check(Some("Swatches"), &[("demo-ink", hand)]);
    check(Some("IconChoices"), &[("demo-alignment", hand)]);
    check(Some("Button"), &[("save-copy", hand)]);
    check(Some("save-copy"), &[("save-copy", disabled)]);
    check(
        Some("submit-job"),
        &[("submit-job", "Arrow"), ("finish-job", hand)],
    );
    check(
        Some("finish-job"),
        &[("submit-job", hand), ("finish-job", disabled)],
    );
}
