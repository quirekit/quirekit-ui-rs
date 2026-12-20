//! A row that takes its own width, up to the room there is.
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Size, Style, Window, px, size,
};

/// Holds `row` to the room it is offered. A row laid out by the framework alone
/// takes the width of its parts however little there is, and widens a parent
/// that has no width of its own.
pub(super) struct InRoom {
    row: AnyElement,
    fills: bool,
}

/// `row` takes the full width it is in. With `fills` it also asks for all the
/// room, not just its own width.
pub(super) fn in_room(row: impl IntoElement, fills: bool) -> InRoom {
    InRoom {
        row: row.into_any_element(),
        fills,
    }
}

impl Element for InRoom {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let free = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        let own = self.row.layout_as_root(free, window, cx);
        let fills = self.fills;
        let measure = move |known: Size<Option<Pixels>>,
                            room: Size<AvailableSpace>,
                            _: &mut Window,
                            _: &mut App| {
            let width = known.width.unwrap_or(match room.width {
                AvailableSpace::Definite(width) if fills => width,
                AvailableSpace::Definite(width) => own.width.min(width),
                AvailableSpace::MinContent => px(0.),
                AvailableSpace::MaxContent => own.width,
            });
            size(width, known.height.unwrap_or(own.height))
        };
        (
            window.request_measured_layout(Style::default(), measure),
            (),
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let room = bounds.size.map(AvailableSpace::Definite);
        self.row.prepaint_as_root(bounds.origin, room, window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.row.paint(window, cx);
    }
}
