//! Selecting by touch: the handles at the ends of a selection, and the long
//! press that starts one. The host owns the document and its selection.
mod gesture;
mod handles;
mod press;

pub use gesture::{GestureEvent, GestureSample, SelectionGesture, selection_gesture};
pub use handles::{
    CaretLine, HandleDrag, HandleEnd, HandleEvent, Nudge, SelectionEnd, SelectionHandles,
    SelectionShape,
};
