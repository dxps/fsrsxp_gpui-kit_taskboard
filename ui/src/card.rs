use gpui_kit::{prelude::*, *};

use crate::{
    model::{Priority, Task},
    theme,
};

/// A reusable piece of UI that holds no state of its own between frames.
#[derive(IntoElement)]
pub struct TaskCard {
    task: Task,
}

impl TaskCard {
    pub fn new(task: Task) -> Self {
        Self { task }
    }
}

impl RenderOnce for TaskCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (label, color) = match self.task.priority {
            Priority::High => ("High", theme::PRIORITY_HIGH),
            Priority::Medium => ("Medium", theme::PRIORITY_MEDIUM),
            Priority::Low => ("Low", theme::PRIORITY_LOW),
        };

        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_lg()
            .border_1()
            .border_color(rgb(theme::BORDER))
            .bg(rgb(theme::CARD))
            .child(self.task.title)
            .child(div().text_sm().text_color(rgb(color)).child(label))
    }
}
