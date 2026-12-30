use gpui_kit::{prelude::*, *};

use crate::theme;

pub struct Board;

impl Render for Board {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(theme::BACKGROUND))
            .text_color(rgb(theme::TEXT))
            .child(header())
            .child(div().flex().flex_1().child(sidebar()).child(content()))
    }
}

fn header() -> Div {
    div()
        .flex()
        .items_center()
        .h_16()
        .px_6()
        .bg(rgb(theme::HEADER))
        .border_b_1()
        .border_color(rgb(theme::BORDER))
        .text_2xl()
        .font_weight(FontWeight::SEMIBOLD)
        .child("TaskBoard")
}

fn sidebar() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .w_56()
        .p_3()
        .bg(rgb(theme::SIDEBAR))
        .child(div().px_3().text_sm().child("WORKSPACE"))
        .child(nav_item("Board", true))
        .child(nav_item("All tasks", false))
        .child(nav_item("Archive", false))
}

fn nav_item(label: &'static str, active: bool) -> Div {
    let item = div().px_3().py_2().rounded_md().child(label);

    if active {
        item.bg(rgb(theme::SURFACE))
    } else {
        item.text_color(rgb(theme::TEXT_MUTED))
    }
}

fn content() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap_4()
        .p_6()
        .child(
            div()
                .text_2xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Project board"),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .gap_4()
                .child(column("To do", theme::TODO))
                .child(column("In progress", theme::IN_PROGRESS))
                .child(column("Done", theme::DONE)),
        )
}

fn column(title: &'static str, dot: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .p_4()
        .rounded_lg()
        .bg(rgb(theme::SURFACE))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().size_2().rounded_full().bg(rgb(dot)))
                .child(title),
        )
}
