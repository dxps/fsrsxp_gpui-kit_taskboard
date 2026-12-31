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
 └─ App (cx)                     owns all state
     └─ Window
         └─ Root                 added by gpui_kit::open_window
             └─ Entity<Board>    your state
                  └─ render() → div → children
```

- State lives in entities. Board is a struct that GPUI owns, and you reach it through a context (cx).
- The UI is a function of that state. render() builds a fresh element tree. After changing state, you call cx.notify() to redraw.
- There is no HTML or CSS for your UI. GPUI draws on a canvas with WebGPU or WebGL2. Methods such as .flex().gap_2() replace Tailwind-style classes.

<br/>

## Steps

This section includes some notes regarding the aforementioned roadmap steps.

### Step 1: get text into the browser

Tools. You already have `trunk` and the `wasm32-unknown-unknown` target.

```
dev.sh
ui/
  Cargo.toml
  index.html
  assets/fonts/IBMPlexSans-Regular.ttf
  src/main.rs
```

### Step 2: header, sidebar and three columns

What you learn: a screen is a tree of `div()`s. Each parent decides the direction of its children, and each child either has a set size or takes the space left.

```
Board (flex_col)
├─ header          fixed height
└─ row (flex_1)
   ├─ sidebar      fixed width
   └─ content (flex_1, flex_col)
      ├─ title
      └─ row (flex_1) → column | column | column   (each flex_1)
```

### Step 3: task cards from Rust data

What you learn: the UI is derived from data. You store a list of tasks; `render()` filters it into columns and counts it. You never add a card to the screen directly.

```
Board (entity)  owns  Vec<Task>
   └─ render() → 3 columns → filter by status → TaskCard per task
```

There are two kinds of UI type here:

- `Render` (`Board`): a view that lives in an entity and keeps state between frames.
- `RenderOnce` (`TaskCard`): a component built from data, drawn once and then discarded.

### Step 4: add a task on click

What you learn: the loop behind every GPUI interaction.

`click → listener → change the Board's state → cx.notify() → render() runs again`

You don't touch cards or counters. You push to `self.tasks`, and step 3's rendering does the rest.

Things to notice:

- `.id(...)` is required for `on_click`. GPUI rebuilds elements every frame, so the ID is how it recognizes the same button between frames. Each column needs a different one.
- `cx.listener` connects an event to your entity. It gives the closure `this` (`&mut Board`) along with a `cx` for it.
- `move` copies status into the closure, so each column's button remembers its own column.
