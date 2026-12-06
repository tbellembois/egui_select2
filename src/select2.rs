use eframe::egui;
use egui::{
    Button, FontId, Margin, Pos2, Rect, Stroke, Ui,
    text::{LayoutJob, TextWrapping},
};
use serde::{Deserialize, Serialize};
use std::{
    iter::FromIterator,
    sync::{Arc, Mutex, TryLockError},
    time::Duration,
};

const DEFAULT_CLOSE_ON_SELECT: bool = true;
const DEFAULT_DISABLED: bool = false;
const DEFAULT_MULTIPLE: bool = false;
const DEFAULT_READ_ONLY: bool = true;
const DEFAULT_SCROLL_MIN_HEIGHT: f32 = 400.0;
const DEFAULT_MINIMUM_INPUT_LENGTH: usize = 1;
const DEFAULT_MIN_SIZE: egui::Vec2 = egui::Vec2::new(0.0, 0.0);
const DEFAULT_MAXIMUM_SUGGESTIONS_NUMBER: usize = 10;
const DEFAULT_SHOW_BORDER_WHEN_SELECTED: bool = false;
const DEFAULT_SELECTED_CORNER_RADIUS: f32 = 0.0;
const DEFAULT_LOADING_TEXT: &str = "Loading";
const DEFAULT_NO_RESULTS_TEXT: &str = "No results";
const DEFAULT_ADD_TEXT: &str = "Add";
const DEFAULT_NEW_TEXT: &str = "New";
const DEFAULT_CLEAR_ALL_TEXT: &str = "Clear all";
const DEFAULT_LOAD_MORE_TEXT: &str = "Load more results";
const DEFAULT_HINT_TEXT: &str = "Search";
const DEFAULT_MULTI_VALUED_TEXT: &str = "Multi-valued";

pub type SharedSelect2Items = Arc<Mutex<Option<SelectItems>>>;
pub type LoadSuggestionsFn = Arc<dyn Fn(&SharedSelect2Items, usize, usize, &str) + Send + Sync>;
pub type FormatSuggestionFn =
    Box<dyn Fn(&mut Ui, bool, &SelectItem) -> egui::Response + Send + Sync>;
pub type FormatErrorFn = Box<dyn Fn(&mut Ui, &str) -> egui::Response + Send + Sync>;
pub type ValidateNewItemFn = Arc<dyn Fn(&str) -> Result<String, String> + Send + Sync>;

/// Widget configuration.
pub struct Configuration {
    /// The minimum number of characters required to trigger a suggestion load.
    pub minimum_input_length: usize,
    /// The maximum number of suggestions to load at once.
    pub maximum_suggestions_number: usize,
    /// Whether to close the widget when a suggestion is selected.
    pub close_on_select: bool,
    /// Whether user interaction with the entire widget is disabled.
    pub disabled: bool,
    /// Whether the widget supports multiple selections.
    pub multiple: bool,
    /// The minimum scroll height of the suggestion list.
    pub scroll_min_height: f32,
    /// The minimum size of the widget.
    pub min_size: egui::Vec2,
    /// Whether the widget is read-only.
    pub read_only: bool,
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            minimum_input_length: DEFAULT_MINIMUM_INPUT_LENGTH,
            maximum_suggestions_number: DEFAULT_MAXIMUM_SUGGESTIONS_NUMBER,
            close_on_select: DEFAULT_CLOSE_ON_SELECT,
            disabled: DEFAULT_DISABLED,
            multiple: DEFAULT_MULTIPLE,
            scroll_min_height: DEFAULT_SCROLL_MIN_HEIGHT,
            min_size: DEFAULT_MIN_SIZE,
            read_only: DEFAULT_READ_ONLY,
        }
    }
}

// Widget translations.
#[derive(Clone)]
pub struct Translations {
    pub loading: String,
    pub no_results: String,
    pub new: String,
    pub add: String,
    pub clear_all: String,
    pub load_more: String,
    pub hint: String,
    pub multi_valued: String,
}

impl Default for Translations {
    fn default() -> Self {
        Self {
            loading: DEFAULT_LOADING_TEXT.to_string(),
            no_results: DEFAULT_NO_RESULTS_TEXT.to_string(),
            add: DEFAULT_ADD_TEXT.to_string(),
            new: DEFAULT_NEW_TEXT.to_string(),
            clear_all: DEFAULT_CLEAR_ALL_TEXT.to_string(),
            load_more: DEFAULT_LOAD_MORE_TEXT.to_string(),
            hint: DEFAULT_HINT_TEXT.to_string(),
            multi_valued: DEFAULT_MULTI_VALUED_TEXT.to_string(),
        }
    }
}

// Widget selected layout.
#[derive(Debug, Clone)]
pub struct SelectedLayout {
    /// Show border around the widget when items are selected.
    pub show_border_when_selected: bool,
    /// The stroke style of the border when items are selected.
    pub border_when_selected_stroke: egui::Stroke,
    /// The margin of the border when items are selected.
    pub border_when_selected_margin: egui::Margin,
    /// The corner radius of the border when items are selected.
    pub border_when_selected_corner_radius: f32,
}

impl Default for SelectedLayout {
    fn default() -> Self {
        Self {
            show_border_when_selected: DEFAULT_SHOW_BORDER_WHEN_SELECTED,
            border_when_selected_stroke: Stroke::default(),
            border_when_selected_margin: Margin::default(),
            border_when_selected_corner_radius: DEFAULT_SELECTED_CORNER_RADIUS,
        }
    }
}

/// A select item.
/// The `id` is used to identify the item, and the `label` is the text to display.
/// The `id` is None for new items only (when `read_only` is false).
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct SelectItem {
    pub id: Option<u64>,
    pub label: String,
}

/// A collection of select items retrieved by the `load_suggestions` function.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct SelectItems {
    pub items: Vec<SelectItem>,
    pub total: usize,
}

impl FromIterator<SelectItem> for SelectItems {
    fn from_iter<I: IntoIterator<Item = SelectItem>>(iter: I) -> Self {
        let items: Vec<_> = iter.into_iter().collect();
        let total = items.len();
        SelectItems { items, total }
    }
}

/// A select2 like widget.
/// Typical usage in egui:
/// ```
/// // Define your select in your app state.
/// struct MyApp {
///     my_select: EguiSelect2,
/// ...
/// }
///
/// // Define your load_suggestions function.
/// fn my_load_suggestions(suggestions: SharedSelect2Items, limit: usize, offset: usize, query: &str) {
///     // Do not unwrap() in your code, handle the error instead.
///     let mut locked_suggestions = suggestions.lock().unwrap();
///
///     // Perform your request (local or remote) using `offset`, `limit`, and `query`.
///     // Turn the results into a `SelectItems` struct and assign it to `locked_suggestions`.
///     ...
///     *locked_suggestions = Some(SelectItems { items, total });
/// }
///
/// // Initialize your select with default values.
/// // And attach your load_suggestions function.
/// impl Default for MyApp {
///     fn default() -> Self {
///         let mut my_select = EguiSelect2::default();
///         // required
///         my_select.load_suggestions = Box::new(my_load_suggestions);
///
///         Self { my_select }
///     }
/// }
///
/// // Use the select in your UI.
/// // Loading and repaint scheduling are managed by the widget.
/// impl eframe::App for MyApp {
///     fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
///         self.my_select.ui(ui);
///     }
/// }
/// ```
pub struct EguiSelect2 {
    /// The function to load suggestions. Publish results before returning so the
    /// widget can wake egui when loading finishes.
    pub load_suggestions: LoadSuggestionsFn,

    /// The function to format a suggestion in the dropdown.
    pub format_suggestion: FormatSuggestionFn,

    /// The function to format errors.
    pub format_error: FormatErrorFn,

    /// The function to validate the input text.
    pub validate_new_item: Option<ValidateNewItemFn>,

    /// The translations for the widget.
    pub translations: Translations,

    /// Widget configuration.
    pub configuration: Configuration,

    /// Widget selected layout.
    pub selected_layout: SelectedLayout,

    /// The selected items.
    pub selected: Vec<SelectItem>,

    /// The suggestions to display.
    pub suggestions: SharedSelect2Items,

    /// The input text.
    input: String,
    /// The validation error, if any.
    validation_error: Option<String>,
    /// The new suggestions to display.
    pending_suggestions: SharedSelect2Items,
    /// The offset of the suggestions to load. Automatically managed by the widget.
    offset: usize,
    /// Whether the widget has more suggestions to load.
    has_more: bool,
    /// Whether the widget must load suggestions.
    request_loading: bool,
    /// A thread has been spawned to load suggestions.
    is_loading: bool,
    /// The last time the input was edited. Automatically managed by the widget to debounce input events.
    last_edit_time: f64,
    /// The last input text that triggered a suggestion load. Automatically managed by the widget to debounce input events.
    autocomplete_triggered_for: String,
    /// The index of the highlighted suggestion.
    highlighted: Option<usize>,
    /// Whether the widget is open.
    open: bool,
    /// The unique id of the widget.
    id: String,
    /// The rectangle of the input field.
    input_rect: egui::Rect,
    /// Retained so legacy calls to `check_loading` can also wake the owning UI.
    repaint_context: Option<egui::Context>,
}

impl Default for EguiSelect2 {
    /// Creates a new `EguiSelect2` with default values.
    /// You need to provide at least a `load_suggestions` function to load suggestions.
    fn default() -> Self {
        let rng: u64 = rand::random();
        let rng_string = rng.to_string();

        Self {
            // Customizable parameters.
            load_suggestions: Arc::new(|_, _, _, _| ()),
            format_suggestion: Box::new(|ui, selected, select_item| {
                ui.add(
                    egui::Button::new(&select_item.label)
                        .selected(selected)
                        .stroke(Stroke::NONE)
                        .min_size(egui::vec2(ui.available_width(), 0.0)),
                )
            }),
            format_error: Box::new(|ui, str| ui.colored_label(egui::Color32::RED, str)),
            configuration: Configuration::default(),
            selected_layout: SelectedLayout::default(),
            translations: Translations::default(),
            validate_new_item: None,

            // Internal attributes.
            id: rng_string,
            input_rect: Rect {
                min: Pos2 { x: 0.0, y: 0.0 },
                max: Pos2 { x: 0.0, y: 0.0 },
            },
            offset: 0,
            input: String::default(),
            selected: Vec::new(),
            suggestions: SharedSelect2Items::default(),
            pending_suggestions: SharedSelect2Items::default(),
            has_more: true,
            request_loading: false,
            is_loading: false,
            highlighted: None,
            open: false,
            last_edit_time: 0.0,
            autocomplete_triggered_for: String::default(),
            validation_error: None,
            repaint_context: None,
        }
    }
}

impl EguiSelect2 {
    /// Create a new `EguiSelect2` widget with custom configuration.
    ///
    /// # Arguments
    ///
    /// * `load_suggestions` - Function called to load suggestions when the user types in the input field.
    /// * `hint` - Placeholder text shown when the input field is empty.
    /// * `format_suggestion` - Optional function to customize how suggestions are displayed in the dropdown.
    /// * `format_error` - Optional function to customize how validationerrors are displayed.
    /// * `validate_new_item` - Optional function to validate custom text entered by the user.
    /// * `translations` - Optional translations for UI text elements like buttons and messages.
    /// * `configuration` - Optional configuration for widget behavior like minimum input length and maximum suggestions.
    /// * `selected_layout` - Optional configuration for the appearance of selected items.
    ///
    /// # Returns
    ///
    /// A new `EguiSelect2` instance configured with the provided parameters and default values for any unspecified fields.
    pub fn new(
        load_suggestions: LoadSuggestionsFn,
        hint: &str,
        translations: Option<Translations>,
        format_suggestion: Option<FormatSuggestionFn>,
        format_error: Option<FormatErrorFn>,
        validate_new_item: Option<ValidateNewItemFn>,
        configuration: Option<Configuration>,
        selected_layout: Option<SelectedLayout>,
    ) -> Self {
        let mut this = EguiSelect2 {
            load_suggestions,
            ..Default::default()
        };

        if let Some(format_suggestion) = format_suggestion {
            this.format_suggestion = format_suggestion;
        }
        if let Some(format_error) = format_error {
            this.format_error = format_error;
        }

        this.validate_new_item = validate_new_item;
        this.translations = translations.unwrap_or_default();
        this.configuration = configuration.unwrap_or_default();
        this.selected_layout = selected_layout.unwrap_or_default();

        this.translations.hint = hint.to_string();

        this
    }

    /// Clear the selected items.
    pub fn clear_selected_items(&mut self) {
        self.selected.clear();
    }

    /// Checks if the widget is loading suggestions and loads them if necessary.
    ///
    /// Called automatically by [`Self::ui`]; manual calls are no longer required.
    pub fn check_loading(&mut self) {
        if self.request_loading && !self.is_loading {
            let cloned_load_fn = Arc::clone(&self.load_suggestions);
            let cloned_new_suggestions = Arc::clone(&self.pending_suggestions);
            let limit = self.configuration.maximum_suggestions_number;
            let offset = self.offset;
            let query = self.input.clone();
            let repaint_context = self.repaint_context.clone();

            log::debug!("spawning load_suggestions");

            // Trigger the load.
            crate::spawn::spawn(move || {
                (cloned_load_fn)(&cloned_new_suggestions, limit, offset, &query);
                // Completion must wake an idle application; otherwise results would
                // remain pending until the next unrelated input event.
                if let Some(ctx) = repaint_context {
                    ctx.request_repaint();
                }
            });

            self.is_loading = true;
            if let Some(ctx) = &self.repaint_context {
                // One follow-up frame displays loading state, including for pagination.
                ctx.request_repaint();
            }
        }

        if self.request_loading {
            // Acquire the locks on (new) suggestions.
            // We have to ensure not to take locks in the reverse order in the code to avoid deadlocks.
            // new_suggestions.lock();
            // suggestions.lock();
            let mut locked_suggestions = match self.suggestions.try_lock() {
                Ok(locked_suggestions) => locked_suggestions,
                Err(TryLockError::WouldBlock) => {
                    // A completion wakeup may coincide with a consumer holding the
                    // public suggestions lock. Retry rather than losing that wakeup.
                    if let Some(ctx) = &self.repaint_context {
                        ctx.request_repaint_after(Duration::from_millis(16));
                    }
                    return;
                }
                Err(e) => {
                    log::error!("locked_suggestions lock error: {e}");
                    return;
                }
            };
            let mut locked_new_suggestions = match self.pending_suggestions.try_lock() {
                Ok(locked_new_suggestions) => locked_new_suggestions,
                Err(TryLockError::WouldBlock) => {
                    if let Some(ctx) = &self.repaint_context {
                        ctx.request_repaint_after(Duration::from_millis(16));
                    }
                    return;
                }
                Err(e) => {
                    log::error!("locked_new_suggestions lock error: {e}");
                    return;
                }
            };

            // If there are new suggestions, append or replace them in the existing suggestions.
            if let Some(new_suggestions) = locked_new_suggestions.as_ref() {
                log::debug!("load_suggestions finished");

                // If the offset is 0, replace the existing suggestions with the new ones.
                if self.offset == 0 {
                    *locked_suggestions = Some(new_suggestions.clone());
                    self.offset = new_suggestions.items.len();
                } else if let Some(suggestions) = locked_suggestions.as_mut() {
                    // Deduplication.
                    for item in &new_suggestions.items {
                        if !suggestions.items.iter().any(|x| x.id == item.id) {
                            suggestions.items.push(item.clone());
                        }
                    }
                    self.offset = suggestions.items.len();
                } else {
                    *locked_suggestions = Some(new_suggestions.clone());
                    self.offset = new_suggestions.items.len();
                }

                // Increase the offset for the next query and check if there are more suggestions to load.
                self.has_more = self.offset < new_suggestions.total;

                // Loading complete.
                self.is_loading = false;
                self.request_loading = false;
                self.highlighted = None;
                *locked_new_suggestions = None;
            }
        }
    }

    // Render the selected items as clickable labels.
    fn render_selected_items(&mut self, ui: &mut egui::Ui, min_size: egui::Vec2) {
        let default_text_color = ui.style().visuals.text_color();

        if !self.selected.is_empty() {
            ui.vertical(|ui| {
                // Index of the item to remove.
                let mut remove_idx = None;

                ui.spacing_mut().item_spacing.x = 6.0;
                ui.spacing_mut().item_spacing.y = 6.0;

                for (i, item) in self.selected.iter().enumerate() {
                    let mut display_label = item.label.clone();
                    if item.id.is_none() {
                        display_label = format!("{display_label} [ {} ]", self.translations.new);
                    }

                    // 1. Create the LayoutJob
                    let mut job = LayoutJob::simple(
                        display_label,
                        FontId::default(),
                        default_text_color,
                        f32::INFINITY, // Don't limit width here, we do it in 'wrap'
                    );

                    // 2. Enforce Single Line Truncation
                    job.wrap = TextWrapping {
                        max_width: self.input_rect.width(), // The available width
                        max_rows: 1, // CRITICAL: Force 1 line. Anything longer is truncated.
                        break_anywhere: false, // Keep words intact if possible
                        overflow_character: Some('…'), // Add ellipsis
                    };

                    // 3. Pass the Job directly to Button::new
                    let button = Button::new(job).truncate().min_size(min_size);

                    // 4. Add with fixed size
                    let response = ui
                        .add_sized([self.input_rect.width(), 0.0], button)
                        .on_hover_text(item.label.clone());

                    if response.clicked() {
                        remove_idx = Some(i);
                    }
                }

                let link = egui::Link::new(&self.translations.clear_all);
                if ui.add_sized([self.input_rect.width(), 0.0], link).clicked() {
                    self.clear_selected_items();
                }

                // Remove the selected item if the user clicks on it.
                if let Some(i) = remove_idx {
                    self.selected.remove(i);
                }
            });
        }
    }

    // Render the input text field.
    fn render_input(&mut self, ui: &mut egui::Ui, min_size: egui::Vec2) -> egui::Response {
        let hint_text = if self.configuration.multiple {
            format!(
                "{} [ {} ]",
                self.translations.hint, self.translations.multi_valued
            )
        } else {
            self.translations.clone().hint
        };

        let input_widget = egui::TextEdit::singleline(&mut self.input)
            .hint_text(&hint_text)
            .min_size(min_size);

        let input_resp = ui.add(input_widget);

        // Show validation error, if any.
        if let Some(err) = &self.validation_error {
            (self.format_error)(ui, err);
        }

        // Disabled egui controls ignore input, but our debounce and focus logic must
        // also stop so it cannot request suggestions or reopen the popup.
        if !ui.is_enabled() {
            return input_resp;
        }

        // Set last edit time on input change and validate input.
        if input_resp.changed() {
            self.validation_error = None;

            if !self.input.is_empty()
                && let Some(validator) = &self.validate_new_item
                && let Err(err) = validator(&self.input)
            {
                self.validation_error = Some(err);
            } else {
                self.validation_error = None;
            }

            self.last_edit_time = ui.input(|i| i.time);
        }

        // Debounce delay (seconds).
        let delay = 0.4;

        if self.input != self.autocomplete_triggered_for
            && !self.request_loading
            && self.configuration.minimum_input_length <= self.input.len()
        {
            let now = ui.input(|i| i.time);
            let remaining = delay - (now - self.last_edit_time);
            if remaining <= 0.0 {
                self.close_suggestions();
                self.autocomplete_triggered_for = self.input.clone();
                self.offset = 0;
                self.request_loading = true;
            } else {
                // Arrange the debounce frame instead of relying on continuous app
                // repainting. Subsequent edits schedule their own updated deadline.
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f64(remaining));
            }
        }

        // Trigger autocomplete on first click when input is empty.
        if input_resp.clicked() && self.input.is_empty() {
            self.close_suggestions();
            self.autocomplete_triggered_for = self.input.clone();
            self.offset = 0;
            self.request_loading = true;
            self.validation_error = None;
        }

        // Open suggestions on focus.
        if input_resp.has_focus() && !self.request_loading {
            self.open = true;
        }

        input_resp
    }

    // Render keyboard actions for the widget.
    fn render_keyboard_actions(&mut self, ui: &mut egui::Ui) {
        // Raw input events remain visible even inside a disabled egui scope.
        if ui.is_enabled() && self.open {
            ui.input(|i| {
                if i.key_pressed(egui::Key::ArrowDown) {
                    self.move_down();
                }
                if i.key_pressed(egui::Key::ArrowUp) {
                    self.move_up();
                }
                if i.key_pressed(egui::Key::Enter) {
                    self.select_highlighted();
                }
                if i.key_pressed(egui::Key::Escape) {
                    self.close_suggestions();
                }
            });
        }
    }

    // Render the dropdown of suggestions.
    fn render_dropdown(
        &mut self,
        ui: &mut egui::Ui,
        suggestions: &SharedSelect2Items,
    ) -> Option<egui::Response> {
        if !ui.is_enabled() {
            return None;
        }

        // Styles.
        let visuals = ui.visuals();
        let style = ui.style();
        let widgets = &ui.visuals().widgets;
        let bg_stroke = widgets.noninteractive.bg_stroke;
        let bg_fill = widgets.inactive.bg_fill;
        let corner_radius = style.visuals.window_corner_radius;
        let extreme_bg_color = visuals.extreme_bg_color;

        if self.request_loading {
            ui.label(&self.translations.loading);
        }

        let mut response: Option<egui::Response> = None;

        if self.open && self.validation_error.is_none() {
            let mut clicked_item = None;
            let mut add_new_requested = false;

            let popup_response =
                egui::Area::new(egui::Id::unique(format!("popup_area_{}", self.id)))
                    .fixed_pos(
                        self.input_rect.left_top()
                            + egui::vec2(0.0, self.input_rect.height() + 0.2),
                    )
                    .default_width(self.input_rect.width())
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .fill(bg_fill)
                            .stroke(egui::Stroke::new(1.0, bg_stroke.color))
                            .show(ui, |ui| {
                                ui.set_width(self.input_rect.width());

                                let Ok(locked_suggestions) = suggestions.try_lock() else {
                                    log::error!("locked_suggestions lock error");
                                    return;
                                };

                                let mut input_in_suggestions = false;

                                if let Some(suggestions) = locked_suggestions.as_ref()
                                    && suggestions.total > 0
                                {
                                    let mut clicked_index = None;
                                    input_in_suggestions = suggestions
                                        .items
                                        .iter()
                                        .any(|item| item.label == self.input);

                                    egui::ScrollArea::vertical()
                                        .min_scrolled_height(self.configuration.scroll_min_height)
                                        .id_salt(egui::Id::unique(format!("scroll_{}", self.id)))
                                        .show(ui, |ui| {
                                            ui.set_width(self.input_rect.width());

                                            for (i, item) in suggestions.items.iter().enumerate() {
                                                let selected = self.highlighted == Some(i);
                                                let resp =
                                                    (self.format_suggestion)(ui, selected, item);

                                                if resp.clicked() {
                                                    clicked_index = Some(i);
                                                }

                                                if selected
                                                    && ui.input(|i| {
                                                        i.key_pressed(egui::Key::ArrowDown)
                                                            || i.key_pressed(egui::Key::ArrowUp)
                                                    })
                                                {
                                                    resp.scroll_to_me(Some(egui::Align::Center));
                                                }
                                            }

                                            ui.add_space(10.0);

                                            // Request the next page of suggestions.
                                            ui.with_layout(
                                                egui::Layout::top_down_justified(
                                                    egui::Align::Center,
                                                ),
                                                |ui| {
                                                    if self.has_more
                                                        && !self.request_loading
                                                        && ui
                                                            .link(&self.translations.load_more)
                                                            .clicked()
                                                    {
                                                        self.request_loading = true;
                                                    }
                                                },
                                            );
                                        });

                                    if let Some(i) = clicked_index {
                                        clicked_item = suggestions.items.get(i).cloned();
                                    }
                                } else {
                                    ui.label(&self.translations.no_results);
                                }

                                if !input_in_suggestions
                                    && !self.configuration.read_only
                                    && !self.input.is_empty()
                                    && self.validation_error.is_none()
                                {
                                    let frame = egui::Frame::new()
                                        .fill(extreme_bg_color)
                                        .inner_margin(5.0)
                                        .outer_margin(10.0)
                                        .corner_radius(corner_radius)
                                        .stroke(bg_stroke);

                                    frame.show(ui, |ui| {
                                        if ui
                                            .link(format!(
                                                "{} \"{}\"",
                                                self.translations.add, self.input
                                            ))
                                            .clicked()
                                        {
                                            add_new_requested = true;
                                        }
                                    });
                                }
                            });
                    });

            response = Some(popup_response.response);

            // Selection cleanup may lock suggestions, so apply it after rendering releases the lock.
            if let Some(item) = clicked_item {
                self.select_item(item);
            } else if add_new_requested {
                self.add_new();
            }
        }

        response
    }

    /// Renders the widget and manages debounced loading and repaint scheduling.
    pub fn ui(&mut self, ui: &mut egui::Ui) -> egui::Response {
        self.repaint_context = Some(ui.ctx().clone());
        let response = ui.vertical(|ui| {
            // Disable the complete child scope, including selected-item removal and
            // Clear all, without disabling controls that follow this widget.
            if self.configuration.disabled {
                ui.disable();
            }
            if ui.is_enabled() {
                // Apply completed results before rendering so focus can reopen the popup.
                self.check_loading();
            } else {
                // Also respect a disabled parent and dismiss a previously open popup.
                // Retain input and suggestions so disabling does not discard user data.
                self.open = false;
                self.highlighted = None;
            }

            let cloned_suggestions = Arc::clone(&self.suggestions);

            // Main frame.
            let mut frame = egui::Frame::new();

            // Border if defined.
            if self.selected_layout.show_border_when_selected && !self.selected.is_empty() {
                frame = frame
                    .stroke(self.selected_layout.border_when_selected_stroke)
                    .inner_margin(self.selected_layout.border_when_selected_margin)
                    .corner_radius(self.selected_layout.border_when_selected_corner_radius);
            }

            frame.show(ui, |ui| {
                // The border frame, when shown, takes room around the content:
                // keep the minimum width within the space left inside it, or
                // the widget grows every frame when its parent is sized from
                // the previous frame (e.g. an `egui::Grid` column).
                let min_size = egui::vec2(
                    self.configuration.min_size.x.min(ui.available_width()),
                    self.configuration.min_size.y,
                );
                // Render selected items.
                self.render_selected_items(ui, min_size);
                // Render input.
                let input_response = self.render_input(ui, min_size);
                // Render keyboard actions.
                self.render_keyboard_actions(ui);
                // Render dropdown.
                let maybe_dropdown_response = self.render_dropdown(ui, &cloned_suggestions);

                // Update input rect.
                self.input_rect = input_response.rect;

                // Close on pointer outside input or dropdown.
                if self.open {
                    if let Some(dropdown_response) = maybe_dropdown_response {
                        // egui hit-tests an area at its position before it is
                        // moved to fit the screen: near the bottom of the window,
                        // `contains_pointer` misses the moved dropdown, which
                        // then closed before its items got the click. Look at
                        // the layer under the pointer instead.
                        let pointer_on_dropdown =
                            ui.ctx().pointer_interact_pos().is_some_and(|pos| {
                                ui.ctx().layer_id_at(pos) == Some(dropdown_response.layer_id)
                            });
                        if ui
                            .ctx()
                            .input(|i| i.pointer.button_down(egui::PointerButton::Primary))
                            && !input_response.contains_pointer()
                            && !pointer_on_dropdown
                        {
                            self.open = false;
                        }
                    } else if ui
                        .ctx()
                        .input(|i| i.pointer.button_down(egui::PointerButton::Primary))
                        && !input_response.contains_pointer()
                    {
                        self.open = false;
                    }
                }
            });

            // Start requests created by input or Load more in this very frame; an
            // idle application must not need another event just to launch the loader.
            if ui.is_enabled() {
                self.check_loading();
            }
        });

        response.response
    }

    // Close the suggestions
    fn close_suggestions(&mut self) {
        let Ok(mut locked_suggestions) = self.suggestions.try_lock() else {
            log::error!("locked_suggestions lock error");
            return;
        };
        *locked_suggestions = None;
        self.open = false;
        self.highlighted = None;
    }

    // Move the highlighted suggestion down.
    fn move_down(&mut self) {
        let Ok(locked_suggestions) = self.suggestions.try_lock() else {
            log::error!("locked_suggestions lock error");
            return;
        };

        let suggestions_length = match *locked_suggestions {
            Some(ref suggestions) => suggestions.items.len(),
            None => 0,
        };

        if let Some(i) = self.highlighted {
            // An item is highlighted, so move the highlight down.
            // Increment the highlighted index if it's not at the end of the suggestions.
            if i + 1 < suggestions_length {
                self.highlighted = Some(i + 1);
            }
        } else if suggestions_length > 0 {
            // No item is highlighted, so move to the first suggestion.
            self.highlighted = Some(0);
        }
    }

    // Move the highlighted suggestion up.
    fn move_up(&mut self) {
        // Decrement the highlighted index if it's not at the beginning of the suggestions.
        if let Some(i) = self.highlighted
            && i > 0
        {
            self.highlighted = Some(i - 1);
        }
    }

    // Select the highlighted suggestion.
    fn select_highlighted(&mut self) {
        if let Some(i) = self.highlighted {
            // Clone only the chosen item so cleanup can acquire the suggestions lock again.
            let item = {
                let Ok(suggestions) = self.suggestions.try_lock() else {
                    log::error!("locked_suggestions lock error");
                    return;
                };
                suggestions
                    .as_ref()
                    .and_then(|suggestions| suggestions.items.get(i))
                    .cloned()
            };

            if let Some(item) = item {
                self.select_item(item);
            }
        } else {
            self.add_new();
        }
    }

    // Both pointer and keyboard actions reach this helper after custom-item validation.
    fn select_item(&mut self, item: SelectItem) {
        // Custom items have no ID: preserve label-based deduplication, including against
        // existing selections. Suggestions retain their ID-and-label matching behavior.
        let already_selected = self.selected.iter().any(|selected| {
            selected.label == item.label && (item.id.is_none() || selected.id == item.id)
        });
        if !already_selected {
            if !self.configuration.multiple {
                self.selected.clear();
            }
            self.selected.push(item);
        }

        // Selecting an already-selected item still completes the interaction, so cleanup
        // must also run when deduplication leaves the selected values unchanged.
        self.input.clear();
        self.validation_error = None;
        self.highlighted = None;
        if self.configuration.close_on_select {
            self.close_suggestions();
        }
    }

    // Add a new custom item to the selected items.
    fn add_new(&mut self) {
        // Enforce creation restrictions here, not just on the dropdown's Add link:
        // Enter can reach this method without interacting with that link.
        if self.configuration.read_only || self.input.is_empty() {
            return;
        }

        let label = if let Some(validator) = &self.validate_new_item {
            match validator(&self.input) {
                Ok(validated) => validated,
                Err(err) => {
                    self.validation_error = Some(err);
                    return;
                }
            }
        } else {
            self.input.clone()
        };

        self.select_item(SelectItem { id: None, label });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: Option<u64>, label: &str) -> SelectItem {
        SelectItem {
            id,
            label: label.to_owned(),
        }
    }

    fn widget(multiple: bool, close_on_select: bool) -> EguiSelect2 {
        let mut widget = EguiSelect2::default();
        widget.configuration.multiple = multiple;
        widget.configuration.close_on_select = close_on_select;
        widget.configuration.read_only = false;
        widget.selected = vec![item(Some(1), "Selected")];
        widget.input = "Query".to_owned();
        widget.open = true;
        *widget.suggestions.lock().unwrap() = Some(SelectItems {
            items: vec![item(Some(2), "Suggestion")],
            total: 1,
        });
        widget
    }

    // Keeping the popup open must retain its suggestions for the next selection;
    // closing it must clear them without a failed attempt to reacquire its lock.
    fn assert_cleanup(widget: &EguiSelect2, close_on_select: bool) {
        assert_eq!(widget.input, "");
        assert!(widget.validation_error.is_none());
        assert!(widget.highlighted.is_none());
        assert_eq!(widget.open, !close_on_select);
        assert_eq!(
            widget.suggestions.lock().unwrap().is_none(),
            close_on_select
        );
    }

    #[test]
    fn existing_selection_paths_share_rules_and_cleanup() {
        // Exercise the pointer-selection helper and keyboard path under every
        // combination of selection cardinality and popup-closing policy.
        for multiple in [false, true] {
            for close_on_select in [false, true] {
                for keyboard in [false, true] {
                    let mut widget = widget(multiple, close_on_select);
                    widget.configuration.read_only = true;
                    widget.highlighted = Some(0);

                    if keyboard {
                        widget.select_highlighted();
                    } else {
                        widget.select_item(item(Some(2), "Suggestion"));
                    }

                    let mut expected = Vec::new();
                    if multiple {
                        expected.push(item(Some(1), "Selected"));
                    }
                    expected.push(item(Some(2), "Suggestion"));
                    assert_eq!(widget.selected, expected);
                    assert_cleanup(&widget, close_on_select);
                }
            }
        }
    }

    #[test]
    fn custom_selection_paths_share_rules_and_cleanup() {
        for multiple in [false, true] {
            for close_on_select in [false, true] {
                for keyboard in [false, true] {
                    let mut widget = widget(multiple, close_on_select);

                    if keyboard {
                        widget.select_highlighted();
                    } else {
                        widget.add_new();
                    }

                    let mut expected = Vec::new();
                    if multiple {
                        expected.push(item(Some(1), "Selected"));
                    }
                    expected.push(item(None, "Query"));
                    assert_eq!(widget.selected, expected);
                    assert_cleanup(&widget, close_on_select);
                }
            }
        }
    }

    #[test]
    fn read_only_prevents_custom_selection() {
        for keyboard in [false, true] {
            let mut widget = widget(false, true);
            widget.configuration.read_only = true;

            if keyboard {
                widget.select_highlighted();
            } else {
                widget.add_new();
            }

            assert_eq!(widget.selected, vec![item(Some(1), "Selected")]);
            assert_eq!(widget.input, "Query");
            assert!(widget.open);
            assert!(widget.suggestions.lock().unwrap().is_some());
        }
    }

    #[test]
    fn empty_input_does_not_create_custom_item() {
        let mut widget = widget(false, true);
        widget.input.clear();
        widget.select_highlighted();

        assert_eq!(widget.selected, vec![item(Some(1), "Selected")]);
        assert!(widget.open);
    }

    #[test]
    fn custom_selection_works_without_loaded_suggestions() {
        let mut widget = widget(false, true);
        *widget.suggestions.lock().unwrap() = None;
        widget.select_highlighted();

        assert_eq!(widget.selected, vec![item(None, "Query")]);
        assert_cleanup(&widget, true);
    }

    #[test]
    fn invalid_highlight_does_not_create_custom_item() {
        let mut widget = widget(false, true);
        widget.highlighted = Some(10);
        widget.select_highlighted();

        assert_eq!(widget.selected, vec![item(Some(1), "Selected")]);
        assert_eq!(widget.input, "Query");
        assert!(widget.open);
    }

    #[test]
    fn validation_failure_preserves_selection_and_input() {
        let mut widget = widget(false, true);
        widget.validate_new_item = Some(Arc::new(|_| Err("Invalid input".to_owned())));
        widget.select_highlighted();

        assert_eq!(widget.selected, vec![item(Some(1), "Selected")]);
        assert_eq!(widget.input, "Query");
        assert_eq!(widget.validation_error.as_deref(), Some("Invalid input"));
        assert!(widget.open);
        assert!(widget.suggestions.lock().unwrap().is_some());
    }

    #[test]
    fn custom_selection_uses_validated_label() {
        let mut widget = widget(false, false);
        widget.input = " Query ".to_owned();
        widget.validate_new_item = Some(Arc::new(|input| Ok(input.trim().to_owned())));
        widget.validation_error = Some("Previous error".to_owned());
        widget.add_new();

        assert_eq!(widget.selected, vec![item(None, "Query")]);
        assert_cleanup(&widget, false);
    }

    // Run real egui frames to cover disabled controls as well as our raw-input handlers.
    fn render_frame(
        ctx: &egui::Context,
        widget: &mut EguiSelect2,
        events: Vec<egui::Event>,
        parent_disabled: bool,
    ) -> egui::FullOutput {
        render_frame_with_input(
            ctx,
            widget,
            egui::RawInput {
                events,
                ..Default::default()
            },
            parent_disabled,
        )
    }

    fn render_frame_with_input(
        ctx: &egui::Context,
        widget: &mut EguiSelect2,
        mut input: egui::RawInput,
        parent_disabled: bool,
    ) -> egui::FullOutput {
        input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0)));
        let mut output = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(!parent_disabled, |ui| {
                    let response = widget.ui(ui);
                    assert_eq!(
                        response.enabled(),
                        !parent_disabled && !widget.configuration.disabled
                    );
                });
                assert!(ui.button("Unrelated control").enabled());
            });
        });
        // Headless tests inspect shapes without uploading textures to a renderer.
        output.textures_delta.clear();
        output
    }

    fn render_at(ctx: &egui::Context, widget: &mut EguiSelect2, time: f64) -> egui::FullOutput {
        render_frame_with_input(
            ctx,
            widget,
            egui::RawInput {
                time: Some(time),
                ..Default::default()
            },
            false,
        )
    }

    #[test]
    fn debounce_schedules_a_frame_and_starts_loading_at_the_deadline() {
        let ctx = egui::Context::default();
        let mut widget = widget(false, true);
        widget.open = false;
        widget.autocomplete_triggered_for = widget.input.clone();
        let (requests, received) = std::sync::mpsc::channel();
        widget.load_suggestions = Arc::new(move |suggestions, limit, offset, query| {
            *suggestions.lock().unwrap() = Some(SelectItems::default());
            requests.send((limit, offset, query.to_owned())).unwrap();
        });

        // Let egui's initial layout repaints settle before measuring our debounce.
        for _ in 0..5 {
            let _ = render_at(&ctx, &mut widget, 0.0);
        }
        widget.input = "Edited".to_owned();
        widget.last_edit_time = 0.0;
        let output = render_at(&ctx, &mut widget, 0.1);
        let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        assert!(delay > Duration::ZERO);
        assert!(delay <= Duration::from_millis(301));
        assert!(!widget.request_loading);
        assert!(received.try_recv().is_err());

        // A later edit must postpone loading, even if the old deadline still
        // causes a frame: repaint requests cannot cancel an earlier wakeup.
        widget.input = "Updated".to_owned();
        widget.last_edit_time = 0.25;
        let _ = render_at(&ctx, &mut widget, 0.25);
        let _ = render_at(&ctx, &mut widget, 0.4);
        assert!(!widget.request_loading);
        assert!(received.try_recv().is_err());

        // Merely rendering the new deadline frame must launch the loader; no manual
        // check_loading call or additional pointer/keyboard event is necessary.
        let _ = render_at(&ctx, &mut widget, 0.65);
        assert_eq!(
            received.recv_timeout(Duration::from_secs(5)).unwrap(),
            (
                widget.configuration.maximum_suggestions_number,
                0,
                "Updated".to_owned()
            )
        );
    }

    #[test]
    fn loader_completion_wakes_idle_ui_and_results_are_applied_automatically() {
        let ctx = egui::Context::default();
        let mut widget = widget(false, true);
        widget.open = false;
        widget.autocomplete_triggered_for = widget.input.clone();
        widget.request_loading = true;
        let (finish, wait_for_finish) = std::sync::mpsc::channel();
        let wait_for_finish = Arc::new(Mutex::new(wait_for_finish));
        widget.load_suggestions = Arc::new(move |suggestions, _, _, _| {
            wait_for_finish
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(5))
                .unwrap();
            *suggestions.lock().unwrap() = Some(SelectItems {
                items: vec![item(Some(3), "Loaded")],
                total: 1,
            });
        });

        // Hold the worker until all startup and loading-state repaints settle.
        for _ in 0..5 {
            let _ = render_at(&ctx, &mut widget, 0.0);
        }
        let (wakeups, received) = std::sync::mpsc::channel();
        ctx.set_request_repaint_callback(move |info| {
            let _ = wakeups.send(info.delay);
        });
        finish.send(()).unwrap();
        assert_eq!(
            received.recv_timeout(Duration::from_secs(5)).unwrap(),
            Duration::ZERO
        );

        let _ = render_at(&ctx, &mut widget, 0.1);
        assert!(!widget.is_loading);
        assert!(!widget.request_loading);
        assert_eq!(
            widget.suggestions.lock().unwrap().as_ref().unwrap().items,
            vec![item(Some(3), "Loaded")]
        );

        for _ in 0..5 {
            let _ = render_at(&ctx, &mut widget, 0.2);
        }
        let output = render_at(&ctx, &mut widget, 0.3);
        assert_eq!(
            output.viewport_output[&egui::ViewportId::ROOT].repaint_delay,
            Duration::MAX
        );
    }

    #[test]
    fn completion_retries_when_the_suggestions_lock_is_busy() {
        let ctx = egui::Context::default();
        let mut widget = widget(false, true);
        widget.open = false;
        widget.autocomplete_triggered_for = widget.input.clone();
        for _ in 0..5 {
            let _ = render_at(&ctx, &mut widget, 0.0);
        }
        widget.request_loading = true;
        widget.is_loading = true;
        *widget.pending_suggestions.lock().unwrap() = Some(SelectItems::default());
        let suggestions = Arc::clone(&widget.suggestions);
        let locked = suggestions.lock().unwrap();
        let output = render_at(&ctx, &mut widget, 0.1);
        assert!(widget.is_loading);
        assert!(
            output.viewport_output[&egui::ViewportId::ROOT].repaint_delay
                <= Duration::from_millis(16)
        );

        drop(locked);
        let _ = render_at(&ctx, &mut widget, 0.2);
        assert!(!widget.is_loading);
        assert!(!widget.request_loading);
    }

    #[test]
    fn disabled_widget_suppresses_keyboard_popup_and_autocomplete() {
        for parent_disabled in [false, true] {
            let ctx = egui::Context::default();
            let mut widget = widget(true, false);
            widget.configuration.disabled = !parent_disabled;
            widget.highlighted = Some(0);
            widget.last_edit_time = -10.0;
            widget.format_suggestion =
                Box::new(|_, _, _| panic!("Disabled widgets must not render suggestions"));

            let events = [egui::Key::ArrowDown, egui::Key::Enter]
                .into_iter()
                .map(|key| egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                })
                .chain([egui::Event::Text("Changed".to_owned())])
                .collect();
            let _ = render_frame(&ctx, &mut widget, events, parent_disabled);

            assert_eq!(widget.selected, vec![item(Some(1), "Selected")]);
            assert_eq!(widget.input, "Query");
            assert!(!widget.open);
            assert!(widget.highlighted.is_none());
            assert!(!widget.request_loading);
            assert!(widget.suggestions.lock().unwrap().is_some());
        }
    }

    fn text_center(shape: &egui::Shape, label: &str) -> Option<Pos2> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                Some(text.pos + text.galley.size() * 0.5)
            }
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| text_center(shape, label)),
            _ => None,
        }
    }

    #[test]
    fn disabled_selection_controls_ignore_clicks_and_work_when_reenabled() {
        for label in ["Selected", "Clear all"] {
            let ctx = egui::Context::default();
            let mut widget = widget(true, false);
            widget.configuration.disabled = true;
            widget.autocomplete_triggered_for = widget.input.clone();

            // The first frame establishes the input width used by selected-item labels.
            let _ = render_frame(&ctx, &mut widget, Vec::new(), false);
            let output = render_frame(&ctx, &mut widget, Vec::new(), false);
            let pos = output
                .shapes
                .iter()
                .find_map(|shape| text_center(&shape.shape, label))
                .expect("Selection control should be visible even when disabled");

            // Click the same control before and after enabling. The enabled case also
            // verifies that the pointer events actually target an interactive control.
            for disabled in [true, false] {
                widget.configuration.disabled = disabled;
                let _ = render_frame(&ctx, &mut widget, Vec::new(), false);
                for pressed in [true, false] {
                    let _ = render_frame(
                        &ctx,
                        &mut widget,
                        vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                        false,
                    );
                }
                if disabled {
                    assert_eq!(widget.selected, vec![item(Some(1), "Selected")]);
                } else {
                    assert_eq!(widget.selected, Vec::<SelectItem>::new());
                }
            }
        }
    }

    #[test]
    fn duplicate_selections_still_apply_cleanup() {
        for multiple in [false, true] {
            for close_on_select in [false, true] {
                for custom in [false, true] {
                    let mut widget = widget(multiple, close_on_select);

                    if custom {
                        widget.input = "Selected".to_owned();
                        widget.add_new();
                    } else {
                        widget.select_item(item(Some(1), "Selected"));
                    }

                    assert_eq!(widget.selected, vec![item(Some(1), "Selected")]);
                    assert_cleanup(&widget, close_on_select);
                }
            }
        }
    }
}
