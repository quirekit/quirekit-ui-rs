use super::{GAP, appear, step};
use crate::IconName;
use crate::{Button, Controls};
use gpui_kit::{
    Anchor, AnyElement, App, Bounds, Context, ElementId, Entity, FocusHandle, KeyDownEvent, Pixels,
    Role, ScrollHandle, SharedString, TestSupportExt, Window,
    base::{
        self, A11yDisabledExt, DeferredPopover, GlobalState, POPUP_PRIORITY, Placement, Positioner,
    },
    canvas,
    component::{Icon, Sizable},
    deferred, div,
    prelude::*,
    px,
};
use std::{collections::HashMap, rc::Rc};

/// Row height, inset and icon size of the web menu's regular density.
const ROW: f32 = 32.;
const INSET: f32 = 12.;
const ICON: f32 = 16.;

type Run = Rc<dyn Fn(&mut Window, &mut App)>;
type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// One row of a menu. Build the list on each render so labels and checks follow the host.
pub struct MenuItem {
    label: SharedString,
    kind: Kind,
    icon: Option<IconName>,
    shortcut: Option<SharedString>,
    sample: Option<Rc<dyn Fn() -> AnyElement>>,
    mark: Option<Mark>,
    disabled: bool,
    danger: bool,
}

/// Whether an option is on, and whether others may be on with it.
#[derive(Clone, Copy)]
enum Mark {
    Check(bool),
    Radio(bool),
}

impl Mark {
    fn on(self) -> bool {
        match self {
            Self::Check(on) | Self::Radio(on) => on,
        }
    }
}

enum Kind {
    Action(Option<Run>),
    Submenu(Vec<MenuItem>),
    Panel(Content),
    Content(Content),
    Heading,
    Separator,
}

impl FluentBuilder for MenuItem {}

impl MenuItem {
    fn of(label: impl Into<SharedString>, kind: Kind) -> Self {
        Self {
            label: label.into(),
            kind,
            icon: None,
            shortcut: None,
            sample: None,
            mark: None,
            disabled: false,
            danger: false,
        }
    }

    /// A row with a label. It does nothing until it gets a command.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self::of(label, Kind::Action(None))
    }

    /// Open another list beside this row.
    pub fn submenu(
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = MenuItem>,
    ) -> Self {
        Self::of(label, Kind::Submenu(items.into_iter().collect()))
    }

    /// Open other content beside this row, such as a color palette. The content
    /// closes the menu through the host's `MenuHandle`.
    pub fn panel(
        label: impl Into<SharedString>,
        content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self::of(label, Kind::Panel(Rc::new(content)))
    }

    /// Show other content between the rows, such as a search field or a grid of
    /// icons. It never receives the highlight and closes the menu through the
    /// host's `MenuHandle`. Keys typed in it are its own, but for those that move
    /// through the rows and leave the menu.
    pub fn content(content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        Self::of("", Kind::Content(Rc::new(content)))
    }

    /// Name the rows that follow. A heading never receives the highlight.
    pub fn heading(label: impl Into<SharedString>) -> Self {
        Self::of(label, Kind::Heading)
    }

    /// A line between rows.
    pub fn separator() -> Self {
        Self::of("", Kind::Separator)
    }

    /// Show an icon before the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Display text only. The host still binds the key.
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// Show what the row stands for after its label, such as a line as it
    /// will be drawn.
    pub fn sample(mut self, sample: impl Fn() -> AnyElement + 'static) -> Self {
        self.sample = Some(Rc::new(sample));
        self
    }

    /// Make the row an option that is on or off by itself. The check shows at
    /// the end of the row, after the icon, label and shortcut. Call it for
    /// every option, also the ones that are off, so the rows keep one width.
    pub fn checked(mut self, checked: bool) -> Self {
        self.mark = Some(Mark::Check(checked));
        self
    }

    /// Make the row one choice of a group with a single value. It looks like
    /// `checked` and is announced as a radio item.
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.mark = Some(Mark::Radio(chosen));
        self
    }

    /// Show the row but do not let it be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Color an action that removes content.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// The menu closes first, so the handler may open a dialog or move focus.
    pub fn on_select(mut self, run: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        if let Kind::Action(action) = &mut self.kind {
            *action = Some(Rc::new(run));
        }
        self
    }

    fn selectable(&self) -> bool {
        !self.disabled
            && !matches!(
                self.kind,
                Kind::Heading | Kind::Separator | Kind::Content(_)
            )
    }

    /// Whether the row opens something beside it.
    fn nests(&self) -> bool {
        matches!(self.kind, Kind::Submenu(_) | Kind::Panel(_))
    }
}

/// `trail` holds the submenu row opened at each level. `active` is the highlight in the last one.
#[derive(Default)]
pub(super) struct MenuState {
    pub(super) open: bool,
    trail: Vec<usize>,
    /// Whether the key being pressed is for content between the rows.
    typed: bool,
    /// What had the keyboard when each of them opened, to have it back.
    behind: Vec<Option<FocusHandle>>,
    active: Option<usize>,
    panels: HashMap<usize, Bounds<Pixels>>,
    rows: HashMap<(usize, usize), Bounds<Pixels>>,
    scroll: Vec<ScrollHandle>,
    /// Tells the popover that a press in a submenu is not a press outside.
    nested: Option<DeferredPopover>,
}

impl MenuState {
    pub(super) fn reset(&mut self, open: bool) {
        *self = Self {
            open,
            ..Self::default()
        };
    }

    /// Closes the submenus after the first `level`.
    fn leave(&mut self, level: usize, window: &mut Window, cx: &mut App) {
        self.trail.truncate(level);
        if let Some(Some(focus)) = self.behind.get(level) {
            focus.clone().focus(window, cx);
        }
        self.behind.truncate(level);
    }

    /// Opens the submenu of `row` in the last level.
    fn enter(&mut self, row: usize, window: &Window, cx: &App) {
        self.trail.push(row);
        self.behind.push(window.focused(cx));
    }

    fn point_at(
        &mut self,
        level: usize,
        row: usize,
        submenu: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        if submenu && self.trail.len() == level + 1 && self.trail[level] == row {
            return;
        }
        self.leave(level, window, cx);
        if submenu {
            self.enter(row, window, cx);
            self.active = None;
        } else {
            self.active = Some(row);
        }
        self.sync(cx);
    }

    fn highlighted(&self, level: usize) -> Option<usize> {
        if level < self.trail.len() {
            self.trail.get(level).copied()
        } else {
            self.active
        }
    }

    fn sync(&mut self, cx: &mut App) {
        if self.trail.is_empty() {
            self.nested = None;
        } else if self.nested.is_none() {
            self.nested = Some(GlobalState::register_deferred_popover(cx));
        }
    }

    fn scroll(&mut self, level: usize) -> ScrollHandle {
        while self.scroll.len() <= level {
            self.scroll.push(ScrollHandle::new());
        }
        self.scroll[level].clone()
    }
}

fn level(items: &[MenuItem], trail: &[usize]) -> usize {
    // The host may rebuild a shorter list while a submenu is open.
    let mut rows = items;
    for (depth, &row) in trail.iter().enumerate() {
        match rows.get(row) {
            Some(MenuItem {
                kind: Kind::Submenu(next),
                disabled: false,
                ..
            }) => rows = next,
            Some(MenuItem {
                kind: Kind::Panel(_),
                disabled: false,
                ..
            }) => rows = &[],
            _ => return depth,
        }
    }
    trail.len()
}

fn rows<'a>(items: &'a [MenuItem], trail: &[usize]) -> &'a [MenuItem] {
    trail
        .iter()
        .fold(items, |rows, &row| match &rows[row].kind {
            Kind::Submenu(next) => next,
            Kind::Panel(_) => &[],
            _ => rows,
        })
}

/// A list of commands opened by a button, with nested lists and complete keyboard control.
#[derive(IntoElement)]
pub struct Menu {
    ui: Controls,
    id: ElementId,
    trigger: Trigger,
    items: Items,
    anchor: Anchor,
    min_width: f32,
}

/// Opens and closes a menu that has no button of its own.
#[derive(Clone)]
pub struct MenuHandle(Entity<MenuState>);

impl MenuHandle {
    /// A menu that is closed.
    pub fn new(cx: &mut App) -> Self {
        Self(cx.new(|_| MenuState::default()))
    }

    /// Renders the view that draws the menu when the menu changes.
    pub fn observe<V: 'static>(&self, cx: &mut Context<V>) {
        cx.observe(&self.0, |_, _, cx| cx.notify()).detach();
    }

    /// Whether the menu is open.
    pub fn is_open(&self, cx: &App) -> bool {
        self.0.read(cx).open
    }

    /// Open or close it.
    pub fn set_open(&self, open: bool, cx: &mut App) {
        self.0.update(cx, |state, cx| {
            if state.open != open {
                state.reset(open);
                cx.notify();
            }
        });
    }
}

type Build = Rc<dyn Fn(&mut App) -> Vec<MenuItem>>;

/// The rows of a menu, or how to make them once it is open.
enum Items {
    Ready(Vec<MenuItem>),
    Build(Build),
}

enum Trigger {
    Button(Box<Button>),
    /// Opened by the host at the position of this zero-sized element.
    Pointer(Entity<MenuState>),
}

impl Controls {
    /// A list of commands that `trigger` opens.
    pub fn menu(
        self,
        id: impl Into<ElementId>,
        trigger: Button,
        items: impl IntoIterator<Item = MenuItem>,
    ) -> Menu {
        Menu {
            ui: self,
            id: id.into(),
            trigger: Trigger::Button(Box::new(trigger)),
            items: Items::Ready(items.into_iter().collect()),
            anchor: Anchor::TopLeft,
            min_width: 176.,
        }
    }

    /// A menu whose rows are made only while it is open, for rows that are
    /// slow to work out.
    #[doc(hidden)]
    pub fn menu_with(
        self,
        id: impl Into<ElementId>,
        trigger: Button,
        items: impl Fn(&mut App) -> Vec<MenuItem> + 'static,
    ) -> Menu {
        Menu {
            items: Items::Build(Rc::new(items)),
            ..self.menu(id, trigger, [])
        }
    }

    /// A menu the host opens through `handle`, below the zero-sized element
    /// this makes.
    pub fn menu_at(
        self,
        id: impl Into<ElementId>,
        handle: &MenuHandle,
        items: impl IntoIterator<Item = MenuItem>,
    ) -> Menu {
        Menu::at_pointer(
            self,
            id.into(),
            items.into_iter().collect(),
            handle.0.clone(),
        )
    }
}

impl Menu {
    pub(super) fn at_pointer(
        ui: Controls,
        id: ElementId,
        items: Vec<MenuItem>,
        state: Entity<MenuState>,
    ) -> Self {
        Self {
            ui,
            id,
            trigger: Trigger::Pointer(state),
            items: Items::Ready(items),
            anchor: Anchor::TopLeft,
            min_width: 176.,
        }
    }

    /// The corner of the menu that meets the trigger. `TopRight` suits the end of a toolbar.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// The least width in logical pixels.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }
}

/// The columns a panel keeps beside its labels because some row fills them.
#[derive(Clone, Copy)]
struct Columns {
    icons: bool,
    marks: bool,
}

#[derive(Clone)]
struct Panels {
    ui: Controls,
    items: Rc<Vec<MenuItem>>,
    state: Entity<MenuState>,
    min_width: f32,
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (state, trigger) = match self.trigger {
            Trigger::Button(button) if button.inactive() => return button.into_any_element(),
            Trigger::Button(button) => {
                let key = (self.id.clone(), "menu");
                let state = window.use_keyed_state(key, cx, |_, _| MenuState::default());
                (state, Some(*button))
            }
            Trigger::Pointer(state) => (state, None),
        };
        let open = state.read(cx).open;
        let (items, build) = match self.items {
            Items::Ready(items) => (items, None),
            Items::Build(build) if open => (build(cx), None),
            Items::Build(build) => (Vec::new(), Some(build)),
        };
        let panels = Panels {
            ui: self.ui,
            items: Rc::new(items),
            state: state.clone(),
            min_width: self.min_width,
        };
        if open {
            let depth = level(&panels.items, &state.read(cx).trail);
            if depth < state.read(cx).trail.len() {
                state.update(cx, |state, cx| {
                    state.leave(depth, window, cx);
                    state.active = None;
                    state.sync(cx);
                });
            }
        }
        let popover = base::Popover::new(self.id)
            .anchor(self.anchor)
            .offset(px(GAP))
            .map(|s| match trigger {
                Some(button) => s.trigger(button),
                None => s.trigger_with(|_, _, _| div().size_0().into_any_element()),
            })
            .open(open)
            .on_open_change({
                let panels = panels.clone();
                move |&open, window, cx| {
                    let first = (open && window.last_input_was_keyboard())
                        .then(|| {
                            let enabled = match &build {
                                Some(build) => build(cx).iter().map(MenuItem::selectable).collect(),
                                None => panels.enabled(&[]),
                            };
                            step(&enabled, None, true)
                        })
                        .flatten();
                    panels.state.update(cx, |state, cx| {
                        state.reset(open);
                        state.active = first;
                        cx.notify();
                    });
                }
            })
            .when(open, |popover| {
                let panels = panels.clone();
                popover.content(move |_, window, cx| panels.render(window, cx))
            });
        // Keys bubble from the focused panel to this wrapper, which outlives every submenu.
        div()
            .flex_none()
            .when(open, |s| {
                s.on_key_down(move |event, window, cx| panels.key(event, window, cx))
            })
            .child(popover)
            .into_any_element()
    }
}

impl Panels {
    fn enabled(&self, trail: &[usize]) -> Vec<bool> {
        rows(&self.items, trail)
            .iter()
            .map(MenuItem::selectable)
            .collect()
    }

    fn close(&self, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.reset(false);
            cx.notify();
        });
    }

    fn choose(&self, trail: &[usize], row: usize, window: &mut Window, cx: &mut App) {
        let Some(item) = rows(&self.items, trail).get(row) else {
            return;
        };
        if let Kind::Action(run) = &item.kind
            && item.selectable()
        {
            let run = run.clone();
            self.close(cx);
            if let Some(run) = run {
                // The closing menu gives the keyboard back first, which may be
                // deferred as well.
                window.defer(cx, move |window, cx| {
                    window.defer(cx, move |window, cx| run(window, cx));
                });
            }
        }
    }

    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        if self
            .state
            .update(cx, |state, _| std::mem::take(&mut state.typed))
        {
            return;
        }
        let modifiers = event.keystroke.modifiers;
        if modifiers.platform || modifiers.control || modifiers.alt {
            return;
        }
        let (trail, active) = {
            let state = self.state.read(cx);
            (state.trail.clone(), state.active)
        };
        let enabled = self.enabled(&trail);
        let nested = active.filter(|&row| rows(&self.items, &trail)[row].nests() && enabled[row]);
        let move_to = |row: Option<usize>, cx: &mut App| {
            self.state.update(cx, |state, cx| {
                if let Some(row) = row {
                    state.active = Some(row);
                    state.scroll(state.trail.len()).scroll_to_item(row);
                }
                cx.notify();
            });
        };
        // Keys inside a panel are its own, except the one that leaves it.
        let in_panel = trail.split_last().is_some_and(|(&row, outer)| {
            matches!(
                rows(&self.items, outer).get(row).map(|item| &item.kind),
                Some(Kind::Panel(_))
            )
        });
        if in_panel && event.keystroke.key != "left" {
            return;
        }
        match event.keystroke.key.as_str() {
            "down" => move_to(step(&enabled, active, true), cx),
            "up" => move_to(step(&enabled, active, false), cx),
            "home" => move_to(step(&enabled, None, true), cx),
            "end" => move_to(step(&enabled, None, false), cx),
            "right" | "enter" | "space" if nested.is_some() => {
                let mut inner = trail.clone();
                inner.extend(nested);
                let first = step(&self.enabled(&inner), None, true);
                self.state.update(cx, |state, cx| {
                    for &row in &inner[trail.len()..] {
                        state.enter(row, window, cx);
                    }
                    state.active = first;
                    state.sync(cx);
                    cx.notify();
                });
            }
            "enter" | "space" => {
                if let Some(row) = active {
                    self.choose(&trail, row, window, cx);
                }
            }
            "left" if !trail.is_empty() => {
                self.state.update(cx, |state, cx| {
                    state.active = state.trail.last().copied();
                    state.leave(trail.len() - 1, window, cx);
                    state.sync(cx);
                    cx.notify();
                });
            }
            // Leaving the menu should not move focus through the page behind it.
            "tab" | "left" | "right" => {}
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
    }

    fn render(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let trail = self.state.read(cx).trail.clone();
        let root = self.panel(&[], window, cx);
        let nested = (1..=trail.len()).filter_map(|depth| {
            let parent = (depth - 1, trail[depth - 1]);
            let row = *self.state.read(cx).rows.get(&parent)?;
            let panel = self.panel(&trail[..depth], window, cx);
            Some(
                deferred(
                    Positioner::side(row)
                        .placement(Placement::Right)
                        .align(base::Align::Start)
                        .offset(px(GAP))
                        .margin(px(8.))
                        .occlude()
                        .child(panel),
                )
                .with_priority(POPUP_PRIORITY + depth),
            )
        });
        let nested = nested.collect::<Vec<_>>();
        div().child(root).children(nested).into_any_element()
    }

    fn panel(&self, trail: &[usize], window: &mut Window, cx: &mut App) -> AnyElement {
        let ui = self.ui;
        let depth = trail.len();
        if let Some((&row, outer)) = trail.split_last()
            && let Kind::Panel(content) = &rows(&self.items, outer)[row].kind
        {
            let content = content(window, cx);
            let panel = ui
                .overlay()
                .id(("menu", depth))
                .test_support()
                .relative()
                .p(px(12.))
                .child(content)
                .child(self.measure_panel(depth));
            return appear(self.keep_open(panel, depth), ("menu-enter", depth), cx);
        }
        let items = rows(&self.items, trail);
        let columns = Columns {
            icons: items.iter().any(|item| item.icon.is_some()),
            marks: items.iter().any(|item| item.mark.is_some()),
        };
        let highlighted = self.state.read(cx).highlighted(depth);
        let scroll = self.state.update(cx, |state, _| state.scroll(depth));
        let height = window.viewport_size().height - px(24.);
        let mut children = Vec::with_capacity(items.len());
        for (row, item) in items.iter().enumerate() {
            children.push(match &item.kind {
                Kind::Content(content) => self.content(content(window, cx), row, depth),
                _ => self.row(item, row, trail, columns, highlighted == Some(row)),
            });
        }
        let list = div()
            .id("rows")
            .flex()
            .flex_col()
            .p(px(4.))
            .max_h(height)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(children);
        let panel = ui
            .overlay()
            .id(("menu", depth))
            .test_support()
            .role(Role::Menu)
            .relative()
            .min_w(px(self.min_width))
            .max_w(px(320.))
            .child(list)
            .child(self.measure_panel(depth));
        appear(self.keep_open(panel, depth), ("menu-enter", depth), cx)
    }

    /// The host's own content between the rows.
    fn content(&self, content: AnyElement, row: usize, depth: usize) -> AnyElement {
        let (state, over) = (self.state.clone(), self.state.clone());
        div()
            .id(("content", row))
            .flex_none()
            .on_hover(move |&inside, window, cx| {
                over.update(cx, |state, cx| {
                    if inside && state.trail.len() > depth {
                        state.leave(depth, window, cx);
                        state.sync(cx);
                        cx.notify();
                    }
                });
            })
            .on_key_down(move |event, _, cx| {
                let key = event.keystroke.key.as_str();
                let moves = matches!(key, "up" | "down" | "escape" | "tab");
                // Stopping the key here would keep it from a text field too.
                state.update(cx, |state, _| {
                    state.typed = !moves && !(key == "enter" && state.active.is_some());
                });
            })
            .child(content)
            .into_any_element()
    }

    /// Records where the panel of one level shows.
    fn measure_panel(&self, depth: usize) -> impl IntoElement {
        let state = self.state.clone();
        measure(move |bounds, cx| {
            state.update(cx, |state, _| state.panels.insert(depth, bounds));
        })
    }

    /// The first nested panel drops the trail on a press outside every level,
    /// so the popover sees that press as its own.
    fn keep_open<E: InteractiveElement>(&self, panel: E, depth: usize) -> E {
        if depth != 1 {
            return panel;
        }
        let state = self.state.clone();
        panel.on_mouse_down_out(move |event, window, cx| {
            state.update(cx, |state, cx| {
                let deepest = state.trail.len();
                let inside = (0..=deepest)
                    .filter_map(|level| state.panels.get(&level))
                    .any(|panel| panel.contains(&event.position));
                if !inside {
                    state.leave(0, window, cx);
                    state.sync(cx);
                }
            });
        })
    }

    fn row(
        &self,
        item: &MenuItem,
        row: usize,
        trail: &[usize],
        columns: Columns,
        highlighted: bool,
    ) -> AnyElement {
        let ui = self.ui;
        let colors = ui.colors;
        let depth = trail.len();
        match item.kind {
            Kind::Separator => {
                return div()
                    .flex_none()
                    .h(px(1.))
                    .my(px(4.))
                    .mx(px(INSET))
                    .bg(colors.track)
                    .into_any_element();
            }
            Kind::Heading => {
                return div()
                    .flex_none()
                    .px(px(INSET))
                    .pt(px(6.))
                    .pb(px(2.))
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .text_color(colors.muted)
                    .child(item.label.clone())
                    .into_any_element();
            }
            _ => {}
        }
        let submenu = item.nests();
        let enabled = item.selectable();
        let (ink, soft) = if !enabled {
            let faded = colors.choice.disabled_text;
            (faded, faded)
        } else if item.danger {
            (colors.error, colors.error)
        } else {
            (colors.menu_ink(), colors.menu_ink())
        };
        let mark = item.mark.is_some_and(Mark::on).then(|| {
            Icon::new(IconName::Check)
                .with_size(px(ICON))
                .text_color(if enabled { colors.accent } else { ink })
        });
        let state = self.state.clone();
        let hover = move |inside: bool, window: &mut Window, cx: &mut App| {
            state.update(cx, |state, cx| {
                if inside && enabled {
                    state.point_at(depth, row, submenu, window, cx);
                } else if inside {
                    state.leave(depth, window, cx);
                    state.active = None;
                    state.sync(cx);
                } else if state.trail.len() == depth && state.active == Some(row) {
                    state.active = None;
                }
                cx.notify();
            });
        };
        let content = div()
            .id(("item", row))
            .test_support()
            .role(match item.mark {
                Some(Mark::Check(_)) => Role::MenuItemCheckBox,
                Some(Mark::Radio(_)) => Role::MenuItemRadio,
                None => Role::MenuItem,
            })
            .aria_label(item.label.clone())
            .when_some(item.mark, |s, mark| s.aria_toggled(mark.on().into()))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .h(ui.height().max(px(ROW)))
            .px(px(INSET))
            .rounded(px(4.))
            .font_weight(crate::MEDIUM)
            .text_color(ink)
            .when(highlighted, |s| {
                s.bg(colors.overlay_hover).aria_active_descendant()
            })
            .on_hover(move |&inside, window, cx| {
                // A key press ends the hover under a still pointer. Keep the keyboard highlight.
                if inside || !window.last_input_was_keyboard() {
                    hover(inside, window, cx);
                }
            })
            .when(columns.icons, |s| {
                s.child(
                    div().flex_none().size(px(ICON)).children(
                        item.icon
                            .map(|icon| Icon::new(icon).with_size(px(ICON)).text_color(soft)),
                    ),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(item.label.clone()),
            )
            .when_some(item.sample.as_ref(), |s, sample| {
                s.child(div().flex_none().child(sample()))
            })
            .when_some(item.shortcut.clone(), |s, keys| {
                s.child(
                    div()
                        .flex_none()
                        .pl(px(16.))
                        .text_size(px(12.))
                        .text_color(if enabled { colors.muted } else { soft })
                        .child(keys),
                )
            })
            .when(columns.marks && !submenu, |s| {
                s.child(
                    div()
                        .id("mark")
                        .test_support()
                        .flex_none()
                        .size(px(ICON))
                        .children(mark),
                )
            })
            .when(submenu, |s| {
                let state = self.state.clone();
                s.child(
                    Icon::new(IconName::ChevronRight)
                        .with_size(px(ICON))
                        .text_color(soft),
                )
                .child(measure(move |bounds, cx| {
                    state.update(cx, |state, _| state.rows.insert((depth, row), bounds));
                }))
            });
        if !enabled {
            return content
                .cursor_not_allowed()
                .a11y_disabled(true)
                .into_any_element();
        }
        let menu = self.clone();
        let trail = trail.to_vec();
        content
            .cursor_pointer()
            .on_click(move |_, window, cx| {
                if submenu {
                    menu.state.update(cx, |state, cx| {
                        state.point_at(depth, row, true, window, cx);
                        cx.notify();
                    });
                } else {
                    menu.choose(&trail, row, window, cx);
                }
            })
            .into_any_element()
    }
}

/// Record painted bounds without adding a node to the layout flow.
pub(crate) fn measure(record: impl Fn(Bounds<Pixels>, &mut App) + 'static) -> impl IntoElement {
    canvas(move |bounds, _, cx| record(bounds, cx), |_, _, _, _| {})
        .absolute()
        .inset_0()
}
