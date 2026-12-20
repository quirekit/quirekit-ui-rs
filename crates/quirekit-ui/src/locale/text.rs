//! The text of each group of controls. Fields quote their English text.
use jiff::civil::Weekday;

/// Words that several controls share.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Common {
    /// “Cancel”
    pub cancel: &'static str,
    /// “Confirm”
    pub confirm: &'static str,
    /// “Close”
    pub close: &'static str,
    /// “Done”
    pub done: &'static str,
    /// “Retry”
    pub retry: &'static str,
    /// “Reload”
    pub reload: &'static str,
    /// “Edit”
    pub edit: &'static str,
    /// “Delete”
    pub delete: &'static str,
    /// “More”
    pub more: &'static str,
    /// “Start”
    pub start: &'static str,
    /// “End”
    pub end: &'static str,
    /// In a field where nothing is chosen.
    pub placeholder: &'static str,
    /// “Loading…”
    pub loading: &'static str,
    /// “Updating…”
    pub updating: &'static str,
    /// “Submitting…”
    pub submitting: &'static str,
    /// “Working…”
    pub working: &'static str,
    /// “Couldn't complete the action. Try again.”
    pub failed: &'static str,
    /// “No actions available”
    pub no_actions: &'static str,
    /// “No matches”
    pub no_matches: &'static str,
    /// “Clear {label}”
    pub clear: fn(label: &str) -> String,
    /// “Remove {label}”
    pub remove: fn(label: &str) -> String,
    /// The first of `all` chosen names, when there is no room for the rest.
    pub and_more: fn(first: &str, all: usize) -> String,
    /// “More options for {label}”
    pub more_options: fn(label: &str) -> String,
}

/// Attached files.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Attachment {
    /// “Attachments”
    pub label: &'static str,
    /// “Open”
    pub open: &'static str,
    /// “Download”
    pub download: &'static str,
    /// “Remove”
    pub remove: &'static str,
    /// “Uploading”
    pub uploading: &'static str,
    /// “Upload failed”
    pub failed: &'static str,
    /// “Attachment unavailable”
    pub unavailable: &'static str,
    /// “Thumbnail failed to load”
    pub no_thumbnail: &'static str,
    /// “Show earlier attachments”
    pub earlier: &'static str,
    /// “Show later attachments”
    pub later: &'static str,
}

/// Choosing and dropping files.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Files {
    /// Part of a list, whose first letter is made a capital.
    pub types: fn(names: &str) -> String,
    /// “up to {most} each”
    pub size: fn(most: &str) -> String,
    /// “up to 3 files”
    pub count: fn(most: usize) -> String,
    /// “You can add up to 3 files”
    pub too_many: fn(most: usize) -> String,
    /// “Only one file can be chosen at a time”
    pub only_one: &'static str,
    /// “This file can't be read”
    pub unreadable: &'static str,
    /// “Files can't be chosen in a browser”
    pub unavailable: &'static str,
    /// “Folders can't be added”
    pub folder: &'static str,
    /// “Unsupported file type. Use {names}.”
    pub wrong_type: fn(names: &str) -> String,
    /// “File is larger than {most}”
    pub too_large: fn(most: &str) -> String,
}

/// Picking presets and other choices.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct ChoicePicker {
    /// “Search options”
    pub search: &'static str,
    /// “Loading options…”
    pub loading: &'static str,
    /// “No matching options”
    pub empty: &'static str,
    /// “Some selected values have no matching option and are kept as is.”
    pub unknown: &'static str,
    /// “3 selected”
    pub selected: fn(count: usize) -> String,
    /// “Preset selected”
    pub preset: &'static str,
    /// “No preset selected”
    pub no_preset: &'static str,
}

/// The palette and the color editor.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Color {
    /// “Choose color”
    pub label: &'static str,
    /// “Current color”
    pub current: &'static str,
    /// “Recent colors”
    pub recent: &'static str,
    /// “Preset colors”
    pub presets: &'static str,
    /// “No color”
    pub none: &'static str,
    /// “Automatic”
    pub automatic: &'static str,
    /// “More colors”
    pub more: &'static str,
    /// “Custom color”
    pub editor: &'static str,
    /// “Back to colors”
    pub back: &'static str,
    /// “Apply”
    pub apply: &'static str,
    /// “Format”
    pub format: &'static str,
    /// “Color input format”
    pub format_label: &'static str,
    /// “Value”
    pub value: &'static str,
    /// “HEX color value”
    pub hex: &'static str,
    /// “Pick from screen”
    pub eyedropper: &'static str,
    /// “Saturation and brightness”
    pub area: &'static str,
    /// “Hue”
    pub hue: &'static str,
    /// “Opacity”
    pub opacity: &'static str,
    /// “Saturation {saturation}%, brightness {brightness}%”
    pub area_value: fn(saturation: f32, brightness: f32) -> String,
}

/// Discussions beside a document.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Comment {
    /// “Comment”
    pub label: &'static str,
    /// “Comment by {author}”
    pub by: fn(author: &str) -> String,
    /// “Reply”
    pub reply: &'static str,
    /// “Save”
    pub save: &'static str,
    /// “Edited”
    pub edited: &'static str,
    /// “More actions”
    pub more: &'static str,
    /// “Resolve”
    pub resolve: &'static str,
    /// “Reopen”
    pub reopen: &'static str,
    /// “Resolved”
    pub resolved: &'static str,
    /// “Previous comment”
    pub previous: &'static str,
    /// “Next comment”
    pub next: &'static str,
    /// “Comment {at} of {of}”
    pub position: fn(at: usize, of: usize) -> String,
    /// “2 replies”
    pub replies: fn(count: usize) -> String,
    /// “Comment on a position”
    pub point: &'static str,
    /// “Original text was deleted”
    pub deleted: &'static str,
    /// “Original text can't be found”
    pub unavailable: &'static str,
    /// The keys that send, on a Mac.
    pub send_command: &'static str,
    /// The keys that send, elsewhere.
    pub send_control: &'static str,
    /// “Mention someone”
    pub mention: &'static str,
    /// “Searching…”
    pub finding: &'static str,
    /// “Could not find people. Type or click in the field to retry.”
    pub not_found: &'static str,
    /// “No matching people”
    pub nobody: &'static str,
}

/// Tracked changes, and the marks for changes and comments.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Review {
    /// “Comments & revisions”
    pub label: &'static str,
    /// “2 comments and revisions”
    pub count: fn(count: usize) -> String,
    /// “Previous revision”
    pub previous: &'static str,
    /// “Next revision”
    pub next: &'static str,
    /// “Accept”
    pub accept: &'static str,
    /// “Reject”
    pub reject: &'static str,
    /// “Show full change”
    pub expand: &'static str,
    /// “Collapse change”
    pub collapse: &'static str,
    /// “Handle separately”
    pub separate: &'static str,
}

/// The differences between two texts.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Diff {
    /// “Diff”
    pub diff: &'static str,
    /// “Source”
    pub source: &'static str,
    /// “View”
    pub view: &'static str,
    /// “Not a valid unified diff, showing source”
    pub broken: &'static str,
    /// “Copy diff”
    pub copy: &'static str,
    /// “Show 20 lines above”
    pub before: fn(count: usize) -> String,
    /// “Show 20 lines below”
    pub after: fn(count: usize) -> String,
    /// “Added”
    pub added: &'static str,
    /// “Removed”
    pub removed: &'static str,
    /// “Unchanged”
    pub unchanged: &'static str,
}

/// A table and how it is sorted.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Table {
    /// “No data”
    pub empty: &'static str,
    /// “ascending”
    pub ascending: &'static str,
    /// “descending”
    pub descending: &'static str,
    /// “not sorted”
    pub unsorted: &'static str,
}

/// Calendars, clocks and their fields.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Date {
    /// “Calendar”
    pub calendar: &'static str,
    /// “Previous”
    pub previous: &'static str,
    /// “Next”
    pub next: &'static str,
    /// The first column of a calendar, unless the host chooses one.
    pub week_start: Weekday,
    /// From Monday on.
    pub weekdays: [&'static str; 7],
    /// “2026”
    pub year: fn(year: i16) -> String,
    /// “May 2026”
    pub year_month: fn(year: i16, month: i8) -> String,
    /// “May”
    pub month: fn(month: i8) -> String,
    /// “May 1”
    pub day: fn(month: i8, day: i8) -> String,
    /// Above the columns of a clock.
    pub units: [&'static str; 3],
    /// “09 hours”
    pub hour: fn(at: usize) -> String,
    /// “30 minutes”
    pub minute: fn(at: usize) -> String,
    /// “15 seconds”
    pub second: fn(at: usize) -> String,
    /// The parts of a value, in the order they are written.
    pub date: &'static str,
    /// “hh:mm”
    pub time: &'static str,
    /// “hh:mm:ss”
    pub exact_time: &'static str,
    /// “Now”
    pub now: &'static str,
    /// “Start or end”
    pub side: &'static str,
    /// “Choose both complete date-times before confirming.”
    pub incomplete_range: &'static str,
    /// “Choose both complete times before confirming.”
    pub incomplete_times: &'static str,
    /// “Choose a date and time”
    pub incomplete_date: &'static str,
    /// “Select a complete time”
    pub incomplete_time: &'static str,
    /// “This date is unavailable”
    pub refused: &'static str,
    /// “End must not be before start”
    pub reversed: &'static str,
}

/// States, steps, notices and where the reader is.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Display {
    /// “Online”
    pub online: &'static str,
    /// “Away”
    pub away: &'static str,
    /// “Busy”
    pub busy: &'static str,
    /// “Offline”
    pub offline: &'static str,
    /// The states of a step.
    pub failed: &'static str,
    /// “Completed”
    pub completed: &'static str,
    /// “In progress”
    pub active: &'static str,
    /// “Not started”
    pub waiting: &'static str,
    /// “Dismiss alert”
    pub dismiss: &'static str,
    /// “Breadcrumb”
    pub path: &'static str,
    /// “current page”
    pub current_page: &'static str,
    /// “Selected objects have different values”
    pub mixed: &'static str,
}

/// The emoji picker.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Emoji {
    /// “Emoji”
    pub label: &'static str,
    /// “Search emoji”
    pub search: &'static str,
    /// “Search results”
    pub results: &'static str,
    /// “No matching emoji”
    pub empty: &'static str,
    /// “Common”
    pub common: &'static str,
    /// “Recently used”
    pub recent: &'static str,
}

/// Forms and text fields.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Form {
    /// “Enter {label}”
    pub required: fn(label: &str) -> String,
    /// “Validation failed. Try again.”
    pub unchecked: &'static str,
    /// “Submission failed. Try again.”
    pub failed: &'static str,
    /// “Show password”
    pub show_password: &'static str,
    /// “Hide password”
    pub hide_password: &'static str,
}

/// Trees and levels to choose from.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Hierarchy {
    /// “Search”
    pub search: &'static str,
    /// “Back from {branch}”
    pub back: fn(branch: &str) -> String,
}

/// Choosing the size of a table.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    /// “3 rows × 4 columns”
    pub size: fn(rows: usize, columns: usize) -> String,
    /// The same for screen readers.
    pub spoken_size: fn(rows: usize, columns: usize) -> String,
    /// “Custom size…”
    pub custom: &'static str,
    /// “Rows”
    pub rows: &'static str,
    /// “Columns”
    pub columns: &'static str,
    /// “Back to grid”
    pub back: &'static str,
    /// “Insert”
    pub insert: &'static str,
}

/// Pages of a list and of a carousel.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Page {
    /// “Pagination”
    pub label: &'static str,
    /// “Previous page”
    pub previous: &'static str,
    /// “Next page”
    pub next: &'static str,
    /// “Page {page}”
    pub number: fn(page: usize) -> String,
}

/// The handles of selected text.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Selection {
    /// “Move cursor”
    pub caret: &'static str,
    /// “Adjust selection start”
    pub start: &'static str,
    /// “Adjust selection end”
    pub end: &'static str,
}

/// Toolbars, and the bar over a screen keyboard.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Toolbar {
    /// “Scroll back”
    pub back: &'static str,
    /// “Scroll forward”
    pub forward: &'static str,
    /// “Keyboard”
    pub keyboard: &'static str,
    /// “Hide keyboard”
    pub hide_keyboard: &'static str,
}

/// Fields for single values.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Value {
    /// “Increase”
    pub increase: &'static str,
    /// “Decrease”
    pub decrease: &'static str,
    /// “Increase, now {value}”
    pub step_up: fn(value: &str) -> String,
    /// “Decrease, now {value}”
    pub step_down: fn(value: &str) -> String,
    /// “{label} start”
    pub range_start: fn(label: &str) -> String,
    /// “{label} end”
    pub range_end: fn(label: &str) -> String,
    /// “4 of 5 stars”
    pub rating: fn(value: &str, count: usize) -> String,
    /// “Copied”
    pub copied: &'static str,
    /// “Couldn't copy. The browser doesn't allow it”
    pub copy_refused: &'static str,
    /// “Not set”
    pub not_set: &'static str,
    /// “Edit title”
    pub edit: fn(label: &str) -> String,
    /// “click to edit”
    pub click_to_edit: &'static str,
}

/// A picture and its preview.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Image {
    /// “Preview image”
    pub open: &'static str,
    /// “Preview image: {name}”
    pub open_named: fn(name: &str) -> String,
    /// “Preview”
    pub hint: &'static str,
    /// “Loading image”
    pub loading: &'static str,
    /// “Image failed to load”
    pub failed: &'static str,
    /// “Reload thumbnail {name}”
    pub reload_thumbnail: fn(name: &str) -> String,
    /// “Image preview”
    pub preview: &'static str,
    /// “Close preview”
    pub close: &'static str,
    /// “Previous image”
    pub previous: &'static str,
    /// “Next image”
    pub next: &'static str,
    /// “Image tools”
    pub toolbar: &'static str,
    /// “Zoom out”
    pub zoom_out: &'static str,
    /// “Zoom in”
    pub zoom_in: &'static str,
    /// “Fit to window”
    pub fit: &'static str,
    /// “Rotate left”
    pub rotate_left: &'static str,
    /// “Rotate right”
    pub rotate_right: &'static str,
    /// “Download image”
    pub download: &'static str,
    /// “Image list”
    pub list: &'static str,
    /// “View image {at}: {name}”
    pub view: fn(at: usize, name: &str) -> String,
    /// “No images to preview”
    pub empty: &'static str,
    /// “Loading image…”
    pub opening: &'static str,
}
