//! Controlled native UI for document tools. The caller owns values and commands.
//! Initialize GPUI Kit and register [`Assets`], which embeds the icons, logo and progress marks.

#![warn(missing_docs, unreachable_pub)]

// The GPUI derive macros resolve their traits through the canonical crate name.
extern crate gpui_kit as gpui;

#[macro_use]
mod setters;
mod action_sheet;
mod attachment;
mod block_handle;
mod button;
mod choice_picker;
mod choices;
mod color;
mod comment;
mod data;
mod date;
mod display;
mod emoji;
mod form;
mod gallery;
mod handler;
mod hierarchy;
mod hold;
mod icons;
mod inspector;
mod lines;
pub mod locale;
pub mod motion;
mod overlay;
mod panes;
mod preset_picker;
mod scroll;
mod selection;
mod short;
mod steady;
mod stepper;
mod tabs;
mod task;
mod theme;
mod toolbar;
mod value;
mod viewer;

pub use action_sheet::{ActionSheet, SheetAction, SheetGroup};
pub use attachment::{
    AttachmentAction, AttachmentItem, AttachmentState, Attachments, AttachmentsLayout, Thumbnails,
};
pub use block_handle::{BlockHandle, BlockTone};
pub use button::{Button, ButtonLook, toggle_button, tool_button};
pub use choice_picker::ChoicePicker;
pub use choices::{IconChoice, Swatch, icon_choices, ink_button, swatches};
pub use color::{ColorEdit, ColorPicker, ColorValue};
pub use comment::{
    ChangeCard, ChangeEvent, CommentDraft, CommentEvent, CommentMention, CommentMessage,
    CommentPeople, CommentQuote, CommentRail, CommentThread,
};
pub use data::{Column, DiffViewer, Finder, ListBox, ResultList, Table, Tree, TreeNode};
pub use date::{
    Calendar, CalendarEvent, CalendarState, DateField, DateFieldEvent, DateFieldState, civil,
};
pub use display::{
    Alert, Avatar, AvatarGroup, Badge, Breadcrumb, Card, CardLook, Collapsible, Descriptions,
    Empty, Presence, Progress, Shimmer, Skeleton, Statistic, Step, Steps, Tag, TimelineItem,
};
pub use emoji::EmojiPicker;
pub use form::{
    ButtonKind, Checkbox, Choice, ChoiceGroup, Controls, Feedback, Field, Fieldset, Form,
    FormFailure, FormField, FormState, InputLook, SegmentShape, Switch, TextInput, ValidateOn,
};
pub use gallery::{PresetGallery, SymbolPicker};
pub use gpui_kit::base::CheckboxState;
pub use hierarchy::{Cascader, TreeSelect};
pub use icons::{
    AccentIcon, Assets, FileIcon, FileKind, IconGroup, IconName, Logo, Spinner, SpinnerSize,
};
pub use inspector::{Inspector, InspectorSection};
pub use locale::{Locale, locale, set_locale};
pub use overlay::{
    Combobox, Confirm, ContextMenu, Dialog, DialogSize, FloatingPanel, GridPicker, HoverCard, Menu,
    MenuHandle, MenuItem, Popover, Select, Side, SplitButton, Toast, Tooltip,
};
pub use panes::Carousel;
pub use preset_picker::PresetPicker;
pub use scroll::{ScrollArea, ScrollAxis, ScrollEdge, scroll_to_edge};
pub use selection::{
    CaretLine, GestureEvent, GestureSample, HandleDrag, HandleEnd, HandleEvent, Nudge,
    SelectionEnd, SelectionGesture, SelectionHandles, SelectionShape, selection_gesture,
};
pub use steady::steady;
pub use stepper::stepper;
pub use theme::{
    ChoiceColors, Colors, ControlSize, Fill, MEDIUM, Tone, ToneColors, ToolFace, ToolStyle,
    apply_theme,
};
pub use toolbar::{
    BarLook, Beside, EditBar, EditEntry, EditRequest, ToolIcon, ToolSplit, Toolbar, action_button,
    menu_button, tool_split, toolbar,
};
pub use value::{
    CopyButton, DropZone, Editable, EditableVariant, FileChoice, FileRule, NumberField, Pagination,
    PinField, Rating, Slider, TagsField, ToggleGroup, copy_text, pick_files,
};
pub use viewer::{Image, ImagePreview, PreviewImage};

use internal::{MathIcon, mix};

/// What QuireKit's own editor and chat share with this crate. It may change or
/// go away in any release; do not build on it.
#[doc(hidden)]
pub mod internal {
    pub use crate::{
        button::text_toggle,
        color::next_gesture,
        comment::{ReviewMark, ReviewMore, ReviewRow, written_on},
        handler::Handler,
        icons::MathIcon,
        lines::{LineChoice, LineSample, line_choices},
        overlay::step,
        theme::mix,
    };
}
