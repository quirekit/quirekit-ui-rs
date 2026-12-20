use gpui_kit::{App, Window};
use std::rc::Rc;

/// A command without a value.
pub(crate) type Run = Rc<dyn Fn(&mut Window, &mut App)>;
/// Reports the next value. The host decides whether to keep it.
pub type Handler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
/// Reports the position of a row.
pub(crate) type Pick = Rc<dyn Fn(usize, &mut Window, &mut App)>;
