//! The domain: plain Rust data that knows nothing about the UI.

use gpui_kit::SharedString;

#[derive(Clone, Copy, PartialEq)]
pub enum Status {
    Todo,
    InProgress,
    Done,
}

impl Status {
    /// Column order on the board.
    pub const ALL: [Status; 3] = [Status::Todo, Status::InProgress, Status::Done];
}

#[derive(Clone, Copy)]
pub enum Priority {
    High,
    Medium,
    Low,
}

#[derive(Clone)]
pub struct Task {
    pub title: SharedString,
    pub priority: Priority,
    pub status: Status,
}

impl Task {
    pub fn new(title: impl Into<SharedString>, priority: Priority, status: Status) -> Self {
        Self {
            title: title.into(),
            priority,
            status,
        }
    }
}

pub fn sample_tasks() -> Vec<Task> {
    use Priority::*;
    use Status::*;

    vec![
        Task::new("Design domain model", High, Todo),
        Task::new("Create board layout", Medium, Todo),
        Task::new("Add task dialog", Low, Todo),
        Task::new("Configure WASM", High, InProgress),
        Task::new("Implement state", Medium, InProgress),
        Task::new("Initialize project", Low, Done),
    ]
}
