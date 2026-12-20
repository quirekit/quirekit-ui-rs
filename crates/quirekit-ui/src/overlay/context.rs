use super::menu::{Menu, MenuItem, MenuState, measure};
use crate::Controls;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Pixels, Point, StyleRefinement, TestSupportExt as _,
    Window, div, prelude::*,
};

type Items = Box<dyn FnOnce(&mut App) -> Vec<MenuItem>>;

/// An area whose commands open at the pointer on a secondary click.
#[derive(IntoElement)]
pub struct ContextMenu {
    ui: Controls,
    id: ElementId,
    items: Items,
    content: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Controls {
    /// Open `items` at the pointer over the children.
    pub fn context_menu(
        self,
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = MenuItem>,
    ) -> ContextMenu {
        let items: Vec<_> = items.into_iter().collect();
        self.context_menu_with(id, move |_| items)
    }

    /// A context menu whose commands take work to decide: `items` runs only
    /// while the menu is open.
    #[doc(hidden)]
    pub fn context_menu_with(
        self,
        id: impl Into<ElementId>,
        items: impl FnOnce(&mut App) -> Vec<MenuItem> + 'static,
    ) -> ContextMenu {
        ContextMenu {
            ui: self,
            id: id.into(),
            items: Box::new(items),
            content: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl ParentElement for ContextMenu {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

/// Sizes the area, which is full width by default.
impl Styled for ContextMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state((self.id.clone(), "menu"), cx, |_, _| MenuState::default());
        let place = window.use_keyed_state((self.id.clone(), "place"), cx, |_, _| Place::default());
        let at = place.read(cx).pointer;
        let items = if state.read(cx).open {
            (self.items)(cx)
        } else {
            Vec::new()
        };
        let open = state.clone();
        let area = place.clone();
        let mut area_div = div().id(self.id.clone()).test_support().relative().w_full();
        area_div.style().refine(&self.style);
        area_div
            .on_mouse_down(gpui_kit::MouseButton::Right, move |event, _, cx| {
                cx.stop_propagation();
                place.update(cx, |place, _| {
                    place.pointer = event.position - place.area.origin;
                });
                open.update(cx, |state, cx| {
                    state.reset(true);
                    cx.notify();
                });
            })
            .children(self.content)
            .child(measure(move |bounds, cx| {
                area.update(cx, |place, _| place.area = bounds);
            }))
            .child(
                div()
                    .absolute()
                    .left(at.x)
                    .top(at.y)
                    .child(Menu::at_pointer(
                        self.ui,
                        (self.id, "commands").into(),
                        items,
                        state,
                    )),
            )
    }
}

/// The last press relative to the area, so the menu follows a page that scrolls.
#[derive(Default)]
struct Place {
    area: Bounds<Pixels>,
    pointer: Point<Pixels>,
}
