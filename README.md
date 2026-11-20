# egui_select2

A [Select2](https://select2.org/)-inspired searchable selection widget for
[egui](https://github.com/emilk/egui).

- Local or remote suggestions with pagination.
- Single or multiple selection.
- Custom suggestion rendering, including images.
- Optional custom-item creation and validation.
- Configurable selection styling and translations.
- Whole-widget disabling and keyboard navigation.
- Automatic input debounce, loading checks, and repaint scheduling.

The current version targets **egui/eframe 0.37** and requires **Rust 1.92.0 or newer**.

![basic](screenshots/basic.png)
![add](screenshots/add.png)
![pictures](screenshots/pictures.png)

## Quick start

Keep an `EguiSelect2` instance in your application state, assign a loader, and call
`ui()` each frame. The following native example uses the `egui_select2`, `egui`,
and `eframe` crates:

```rust
use std::sync::Arc;

use egui_select2::select2::{EguiSelect2, SelectItem, SelectItems, SharedSelect2Items};

fn load_suggestions(
    suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    let query = query.to_lowercase();
    let matches: Vec<SelectItem> = (0..100)
        .map(|id| SelectItem {
            id: Some(id),
            label: format!("Item {id}"),
        })
        .filter(|item| item.label.to_lowercase().contains(&query))
        .collect();

    let total = matches.len();
    let items = matches.into_iter().skip(offset).take(limit).collect();

    // Replace this cache even if an earlier loader poisoned its mutex.
    let mut results = suggestions
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *results = Some(SelectItems { items, total });
}

struct MyApp {
    select: EguiSelect2,
}

impl Default for MyApp {
    fn default() -> Self {
        let mut select = EguiSelect2::default();
        select.load_suggestions = Arc::new(load_suggestions);
        select.configuration.multiple = true;
        select.configuration.close_on_select = false;

        Self { select }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.select.ui(ui);

            ui.separator();
            for item in &self.select.selected {
                ui.label(&item.label);
            }
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    eframe::run_native(
        "Select2 example",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}
```

`ui()` processes completed loads, starts new requests, schedules the 400 ms input
debounce, and wakes egui when a loader finishes. **Do not add continuous
`request_repaint()` calls for this widget.** The public `check_loading()` method is
retained for compatibility, but manual calls are no longer required.

## Loading suggestions

The loader receives a shared result slot, page size, offset, and search query:

```rust
use std::sync::{Arc, Mutex};

use egui_select2::select2::SelectItems;

pub type SharedSelect2Items = Arc<Mutex<Option<SelectItems>>>;
pub type LoadSuggestionsFn =
    Arc<dyn Fn(&SharedSelect2Items, usize, usize, &str) + Send + Sync>;
```

For each request:

1. Filter or query your data using `query`.
2. Return at most `limit` items, starting at `offset`.
3. Set `total` to the number of matching items **before pagination**.
4. Publish `Some(SelectItems { items, total })` to the supplied result slot
   **before the callback returns**.

On native targets, the widget runs the callback on a worker thread. Perform slow
work before acquiring the result mutex, then hold the lock only while publishing
the page. Do not launch background work and return before it publishes results:
the widget's completion repaint is requested when the callback returns.

The first page replaces the displayed suggestions. **Load more results** requests
the next page and appends items, deduplicating by ID. Give existing suggestions
stable, unique IDs and honor the supplied offset.

An empty successful search must still publish a result with an empty `items`
vector and `total: 0`. The loader API currently has no structured error result;
handle network and parsing failures in your application and publish an empty
result if necessary to complete the request. Returning without publishing a
result leaves loading pending.

### Data types

```rust
pub struct SelectItem {
    pub id: Option<u64>,
    pub label: String,
}

pub struct SelectItems {
    pub items: Vec<SelectItem>,
    pub total: usize,
}
```

Use `Some(id)` for existing suggestions. The widget assigns `None` to newly created
items. Both types support cloning, comparison, defaults, and Serde serialization
and deserialization.

`SelectItems` also implements `FromIterator<SelectItem>`; collecting sets `total`
to the collected length. For a paginated response, set `total` explicitly to the
full matching count instead.

## Configuration

Set options through `select.configuration`:

| Field | Default | Behavior |
| --- | --- | --- |
| `multiple` | `false` | Allow multiple selected items instead of replacing the current selection. |
| `read_only` | `true` | Prevent creating custom items; existing suggestions can still be selected and removed. |
| `close_on_select` | `true` | Close the popup after selecting an existing or custom item. |
| `disabled` | `false` | Disable input, item removal, Clear all, and popup/keyboard interaction. |
| `minimum_input_length` | `1` | Minimum search length for debounced loading; currently measured in UTF-8 bytes. |
| `maximum_suggestions_number` | `10` | Page size passed to the loader. |
| `scroll_min_height` | `400.0` | Minimum scrolled height, capped by the popup's viewport-relative maximum. |
| `min_size` | `egui::vec2(0.0, 0.0)` | Minimum size used for the input and selected-item buttons. |

Focusing or clicking an empty input, or reopening with ArrowDown, can request
suggestions without meeting `minimum_input_length`.

`read_only` only controls **creation**, not whether selection can change. Use
`disabled` to prevent all user interaction. The widget also respects disabled
parent scopes such as `ui.add_enabled_ui(false, ...)`.

Disabling dismisses the popup while preserving input, selections, and cached
suggestions. Programmatic changes, including `clear_selected_items()`, remain
available.

### Selection behavior

Mouse, keyboard, and custom-item selection share the same selection and cleanup
rules:

- Single-selection mode replaces the previous item; multiple-selection mode
  appends items that are not already selected.
- Existing selections are compared by ID and label. Custom items are deduplicated
  by label against all selected items.
- A completed selection clears the search input, validation error, and keyboard
  highlight, including when an already-selected item is chosen again.
- `close_on_select` applies to existing suggestions and custom items alike.

Read or update selections through the public `selected: Vec<SelectItem>` field.
Call `clear_selected_items()` to clear them programmatically. In the enabled UI,
click a selected-item button to remove that item or use **Clear all**.

## Popup and keyboard controls

The dropdown uses egui's popup positioning and outside-click handling. It opens
on input focus gain, a click, an edit, or ArrowDown; simply retaining focus does
not reopen a dismissed popup.

| Interaction | Behavior |
| --- | --- |
| ArrowDown | Open the popup if closed and move the highlight down. |
| ArrowUp | Move the highlight up while the popup is open. |
| Enter | Select the highlighted suggestion; without a highlight, try creating the input as a custom item when creation is allowed. |
| Escape | Dismiss the popup without clearing the search or cached suggestions. |
| Tab / focus change | Leave normal focus navigation to egui; losing input focus dismisses the popup. |
| Click outside | Dismiss the popup. |
| Click the input or popup controls | Interact without treating the click as an outside dismissal. |

Popup navigation belongs to the focused search field. Handled unmodified keys
are consumed before text editing; modified arrow keys are left to text editing.
Selecting with Enter retains input focus. Escape dismissal persists until a new
opening interaction, and ArrowDown can reopen cached suggestions.

## Custom suggestion rendering

Assign a `Box` containing a renderer that receives the UI, keyboard-highlight
state, and item, and returns the selectable control's response:

```rust
use egui_select2::select2::{EguiSelect2, SelectItem};

fn customize(select: &mut EguiSelect2) {
    select.format_suggestion = Box::new(|ui, highlighted, item: &SelectItem| {
        ui.add(
            egui::Button::new(format!("{} — {:?}", item.label, item.id))
                .selected(highlighted),
        )
    });
}
```

The callback type is:

```rust
use egui_select2::select2::SelectItem;

pub type FormatSuggestionFn =
    Box<dyn Fn(&mut egui::Ui, bool, &SelectItem) -> egui::Response + Send + Sync>;
```

The boolean indicates the keyboard highlight, not whether the item is already in
`selected`. The widget uses the returned response to handle selection and scroll
highlighted items into view. See `examples/src/pictures.rs` for image rendering.

## Custom-item validation

Set `read_only = false` to enable custom-item creation. An optional validator can
reject input or normalize the label that will be stored:

```rust
use std::sync::Arc;

use egui_select2::select2::EguiSelect2;

fn enable_custom_items(select: &mut EguiSelect2) {
    select.configuration.read_only = false;
    select.validate_new_item = Some(Arc::new(|input: &str| {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            Err("Input cannot be empty".to_owned())
        } else {
            Ok(trimmed.to_owned())
        }
    }));
}
```

The callback type is `Arc<dyn Fn(&str) -> Result<String, String> + Send + Sync>`.
`Ok(label)` supplies the new item's label; `Err(message)` displays a validation
error and preserves the input and existing selection. Validation runs on input
changes and again when creating an item, so keep validators fast and free of
side effects. Existing suggestions do not pass through the custom-item creation
validator when selected.

## Translations and selected-item styling

Customize visible strings through `select.translations`:

- `loading`
- `no_results`
- `new`
- `add`
- `clear_all`
- `load_more`
- `hint`
- `multi_valued`

Defaults are English. For example, set
`select.translations.hint = "Search people".to_owned()`.

`select.selected_layout` controls the optional border shown when items are
selected:

- `show_border_when_selected` — disabled by default.
- `border_when_selected_stroke`
- `border_when_selected_margin`
- `border_when_selected_corner_radius`

See `examples/src/selected_stroke.rs` for a styled example.

## Run examples

Run one example at a time:

```sh
cargo run --example basic
```

| Example | Demonstrates |
| --- | --- |
| `basic` | Local suggestions and custom-item creation. |
| `remote` | HTTP-backed suggestions from an external service. |
| `pictures` | Custom suggestion rendering with local images. |
| `disabled` | A disabled widget with existing selections. |
| `validate` | Custom-item validation and label normalization. |
| `selected_stroke` | A border around selected values. |
| `several_vertical` | Multiple widgets arranged vertically. |
| `several_horizontal` | Multiple widgets arranged horizontally. |
| `long` | Long item labels. |

The remote example makes network requests and is a demonstration, not a
production-ready loader. Production HTTP loaders should handle status/errors,
encode query parameters, supply stable IDs, and implement pagination.

### WebAssembly note

The examples use native `eframe` runners. On `wasm32`, the loader closure is
scheduled on the browser event loop, not a worker thread. Do not use blocking
sleeps or blocking HTTP there. The current synchronous callback contract does
not provide an asynchronous browser-fetch interface.

## Contributing

There is room for improvement. Pull requests are welcome.
