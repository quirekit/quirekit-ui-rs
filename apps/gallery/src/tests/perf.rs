//! Frame cost of motion on a guide page.
//! `cargo test --release -p quirekit-gallery frame_cost -- --ignored --nocapture` prints a report.
use super::*;
use gpui_kit::WindowHandle;
use std::time::{Duration, Instant};

fn open(cx: &mut TestAppContext, page: &'static str) -> WindowHandle<Root> {
    let (handle, _) = open_gallery(cx, 1060., 1200.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("docs", cx);
        open_page(w, page, cx);
        w.render_frame(cx);
    })
    .unwrap();
    cx.run_until_parked();
    handle
}

/// Draw frames the way the platform does, without the forced refresh of `render_frame`,
/// until nothing asks for another one. Returns the time of each frame.
fn play(cx: &mut TestAppContext, handle: WindowHandle<Root>) -> Vec<Duration> {
    let mut times = vec![];
    for _ in 0..200 {
        cx.executor().advance_clock(Duration::from_millis(16));
        let waiting = cx
            .update_window(handle.into(), |_, w, cx| {
                let waiting = w.simulate_next_frame(cx);
                let start = Instant::now();
                w.draw(cx).clear(cx);
                times.push(start.elapsed());
                waiting
            })
            .unwrap();
        if waiting == 0 {
            break;
        }
    }
    times
}

#[gpui_kit::test]
fn motion_on_a_page_leaves_the_directory_alone(cx: &mut TestAppContext) {
    for (page, target) in [("Switch", "demo-switch"), ("Tabs", "demo-comments")] {
        let handle = open(cx, page);
        play(cx, handle);
        // The click, and the callbacks it queues for the next frame, may refresh the
        // whole window; the motion that follows must not.
        cx.update_window(handle.into(), |_, w, cx| {
            w.click(target, cx);
            w.draw(cx).clear(cx);
            w.simulate_next_frame(cx);
            w.draw(cx).clear(cx);
        })
        .unwrap();
        crate::docs::reset_directory_renders();
        let frames = play(cx, handle).len();
        assert!(frames > 3, "{page} should animate");
        assert_eq!(crate::docs::directory_renders(), 0, "{page}");
    }
}

#[gpui_kit::test]
#[ignore]
fn frame_cost(cx: &mut TestAppContext) {
    for (page, target) in [("Switch", "demo-switch"), ("Tabs", "demo-comments")] {
        let handle = open(cx, page);
        play(cx, handle);
        let full = cx
            .update_window(handle.into(), |_, w, cx| {
                (0..5)
                    .map(|_| {
                        w.refresh();
                        let start = Instant::now();
                        w.draw(cx).clear(cx);
                        start.elapsed()
                    })
                    .min()
                    .unwrap()
            })
            .unwrap();
        cx.update_window(handle.into(), |_, w, cx| w.click(target, cx))
            .unwrap();
        let mut times = play(cx, handle);
        times.sort();
        let median = times[times.len() / 2];
        let max = times[times.len() - 1];
        eprintln!(
            "{page:8} whole page {full:>9.2?}  during motion: median {median:>9.2?}, max {max:>9.2?}, {} frames",
            times.len()
        );
    }
}
