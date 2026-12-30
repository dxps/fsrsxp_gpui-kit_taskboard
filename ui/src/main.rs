use gpui_kit::{prelude::*, *};
use std::{borrow::Cow, cell::RefCell};

mod board;
mod card;
mod model;
mod theme;

thread_local! {
    // Dropping the handle drops the app, so it must outlive `main`.
    static APP: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
}

use board::Board;

fn main() {
    gpui_kit::platform::web_init();

    let handle = gpui_kit::platform::single_threaded_web().run_embedded(|cx| {
        // The browser gives GPUI no system fonts, so the app ships its own.
        let font = include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf");
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(font.as_slice())])
            .expect("failed to load font");

        gpui_kit::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|_| Board::new())
        })
        .detach_and_log_err(cx);
    });
    APP.with(|slot| *slot.borrow_mut() = Some(handle));
}
