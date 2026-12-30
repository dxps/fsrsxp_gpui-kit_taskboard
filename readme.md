# Fullstack Rust Experience using gpui-kit to build a taskboard

This is mainly a learning experience to get the mental model of <a href="https://gpui-kit.com" target="_">gpui-kit</a> framework by building a JIRA/Kanban-like board.

<br/>

## Proposed roadmap

| #   | You build                       | You learn                                |
| --- | ------------------------------- | ---------------------------------------- |
| 1   | Text in the browser, `./dev.sh` | App lifecycle, Render                    |
| 2   | Header, sidebar, three columns  | Element tree, flex layout, styling       |
| 3   | Task cards from Rust data       | Domain model, lists, reusable components |
| 4   | "+ Add task" adds a card        | Entities, events, `cx.notify()`          |
| 5   | Theme and icons                 | GPUI Kit components, assets              |
| 6   | "New task" dialog               | Inputs, focus, child entities            |
| 7   | Drag cards between columns      | Drag and drop                            |
| 8   | Filter, sort, "All tasks" view  | Shared state, navigation                 |

<br/>

## Mental model

```
Application
 └─ App (cx)             owns all state
     └─ Window
         └─ Root         added by gpui_kit::open_window
             └─ Entity<Board>    your state
                  └─ render() → div → children
```

- State lives in entities. Board is a struct that GPUI owns, and you reach it through a context (cx).
- The UI is a function of that state. render() builds a fresh element tree. After changing state, you call cx.notify() to redraw.
- There is no HTML or CSS for your UI. GPUI draws on a canvas with WebGPU or WebGL2. Methods such as .flex().gap_2() replace Tailwind-style classes.
