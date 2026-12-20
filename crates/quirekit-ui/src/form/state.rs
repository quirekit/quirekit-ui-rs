//! What a form checks, and when it says so. The host keeps the values.
use super::{Controls, Field};
use crate::locale::{self, Locale, locale};
use futures_channel::oneshot;
use gpui_kit::{
    AnyElement, App, Context, ElementId, Entity, FocusHandle, Focusable, Role, SharedString,
    Subscription, Task, TestSupportExt, Window, div, prelude::*, px,
};
use std::rc::Rc;

/// When a field is first checked. One that shows an error is checked again
/// with every change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValidateOn {
    /// When the field is left.
    #[default]
    Blur,
    /// With every change.
    Change,
    /// Only when the form is sent.
    Submit,
}

/// Why a form could not be saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormFailure {
    /// What is wrong with single fields, by name.
    pub fields: Vec<(SharedString, SharedString)>,
    /// What went wrong as a whole, shown below the fields.
    pub message: Option<SharedString>,
}

impl FormFailure {
    /// A failure of the form as a whole.
    pub fn message(text: impl Into<SharedString>) -> Self {
        Self {
            message: Some(text.into()),
            ..Self::default()
        }
    }

    /// Add what is wrong with one field.
    pub fn field(mut self, name: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        self.fields.push((name.into(), text.into()));
        self
    }
}

/// What is wrong with a value, or why that could not be found out.
type Answer = Result<Option<SharedString>, SharedString>;

type Rule = dyn Fn(&App) -> Option<SharedString>;
type SlowRule = dyn Fn(&mut App) -> Task<Answer>;

/// What is wrong, and how this library says so if those are its own words.
struct Wrong {
    text: SharedString,
    own: Option<fn(&Locale, &str) -> String>,
}

impl Wrong {
    fn own(words: fn(&Locale, &str) -> String, label: &str) -> Self {
        Self {
            text: words(&locale(), label).into(),
            own: Some(words),
        }
    }

    /// Says the same in the language in use.
    fn translate(&mut self, label: &str) {
        if let Some(words) = self.own {
            self.text = words(&locale(), label).into();
        }
    }
}

impl From<SharedString> for Wrong {
    fn from(text: SharedString) -> Self {
        Self { text, own: None }
    }
}

enum Check {
    /// Whether there is no value.
    Missing(Box<dyn Fn(&App) -> bool>),
    Now(Box<Rule>),
    Later(Box<SlowRule>),
}

type Save = Rc<dyn Fn(&mut Window, &mut App) -> Task<Result<(), FormFailure>>>;

/// One field of a form: its name, its label and what its value must be.
pub struct FormField {
    name: SharedString,
    label: SharedString,
    required: bool,
    checks: Vec<Check>,
    on: Option<ValidateOn>,
    depends: Vec<SharedString>,
    disabled: bool,
    error: Option<Wrong>,
    /// A rule that has not answered yet.
    pending: Option<Task<()>>,
    touched: bool,
    focus: Option<FocusHandle>,
}

impl FormField {
    /// A field that gives its value under `name` and is shown as `label`.
    pub fn new(name: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            required: false,
            checks: Vec::new(),
            on: None,
            depends: Vec::new(),
            disabled: false,
            error: None,
            pending: None,
            touched: false,
            focus: None,
        }
    }

    /// Ask for a value. `missing` says whether there is none.
    pub fn required(mut self, missing: impl Fn(&App) -> bool + 'static) -> Self {
        self.checks.push(Check::Missing(Box::new(missing)));
        self.required = true;
        self
    }

    /// Say what is wrong with the value, or nothing. The first rule that
    /// finds something decides.
    pub fn rule(mut self, check: impl Fn(&App) -> Option<SharedString> + 'static) -> Self {
        self.checks.push(Check::Now(Box::new(check)));
        self
    }

    /// A rule that takes time, such as asking whether a name is taken. It runs
    /// once the rules before it found nothing. `Err` says why it could not be
    /// checked, and is shown below the form.
    pub fn rule_async(
        mut self,
        check: impl Fn(&mut App) -> Task<Result<Option<SharedString>, SharedString>> + 'static,
    ) -> Self {
        self.checks.push(Check::Later(Box::new(check)));
        self
    }

    /// Check this field at another time than the rest of the form.
    pub fn validate_on(mut self, on: ValidateOn) -> Self {
        self.on = Some(on);
        self
    }

    /// Check this field again when one of these changes.
    pub fn depends_on(mut self, names: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.depends.extend(names.into_iter().map(Into::into));
        self
    }
}

/// The fields of a form, what is wrong with them, and whether it is being saved.
pub struct FormState {
    fields: Vec<FormField>,
    on: ValidateOn,
    save: Save,
    /// The checks or the save of a submission.
    submitting: Option<Task<()>>,
    /// Who waits for the checks to end.
    waiting: Vec<oneshot::Sender<bool>>,
    failure: Option<Wrong>,
    _subscriptions: Vec<Subscription>,
}

impl FormState {
    /// `save` runs once every field is right. The form waits for its task
    /// and takes no second submission until then.
    pub fn new(
        fields: impl IntoIterator<Item = FormField>,
        save: impl Fn(&mut Window, &mut App) -> Task<Result<(), FormFailure>> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut subscriptions = vec![locale::changed(cx, |this, cx| {
            for field in &mut this.fields {
                if let Some(wrong) = &mut field.error {
                    wrong.translate(&field.label);
                }
            }
            if let Some(failure) = &mut this.failure {
                failure.translate("");
            }
            cx.notify();
        })];
        let fields = fields.into_iter().map(|mut field| {
            let focus = cx.focus_handle();
            let name = field.name.clone();
            subscriptions.push(cx.on_focus_out(&focus, window, move |this, _, _, cx| {
                this.left(&name, cx);
            }));
            field.focus = Some(focus);
            field
        });
        let fields = fields.collect();
        Self {
            fields,
            on: ValidateOn::default(),
            save: Rc::new(save),
            submitting: None,
            waiting: Vec::new(),
            failure: None,
            _subscriptions: subscriptions,
        }
    }

    /// Choose when values are checked.
    pub fn validate_on(mut self, on: ValidateOn) -> Self {
        self.on = on;
        self
    }

    /// Whether the form is being checked for a save or saved. Make the controls
    /// read-only meanwhile.
    pub fn is_submitting(&self) -> bool {
        self.submitting.is_some()
    }

    /// Whether a rule has not answered yet.
    pub fn is_validating(&self) -> bool {
        self.fields.iter().any(|field| field.pending.is_some())
    }

    /// What the field says is wrong.
    pub fn error(&self, name: &str) -> Option<&SharedString> {
        Some(&self.field(name)?.error.as_ref()?.text)
    }

    /// What the last attempt to save failed with.
    pub fn failure(&self) -> Option<&SharedString> {
        self.failure.as_ref().map(|wrong| &wrong.text)
    }

    fn field(&self, name: &str) -> Option<&FormField> {
        self.fields.iter().find(|field| field.name == name)
    }

    /// Take a field out of the checks, or put it back.
    pub fn set_disabled(&mut self, name: &str, disabled: bool, cx: &mut Context<Self>) {
        if let Some(field) = self.fields.iter_mut().find(|field| field.name == name) {
            field.disabled = disabled;
            if disabled {
                field.error = None;
                field.pending = None;
            }
            self.settle(cx);
        }
    }

    /// Report or clear an error the host found.
    pub fn set_error(&mut self, name: &str, error: Option<SharedString>, cx: &mut Context<Self>) {
        if let Some(field) = self.fields.iter_mut().find(|field| field.name == name) {
            field.error = error.map(Into::into);
            field.pending = None;
            self.settle(cx);
        }
    }

    fn check_where(&mut self, mut which: impl FnMut(&FormField) -> bool, cx: &mut Context<Self>) {
        for at in 0..self.fields.len() {
            if which(&self.fields[at]) {
                self.check(at, 0, cx);
            }
        }
        self.settle(cx);
    }

    /// Run the rules of a field from `step` on. What it says stays until there
    /// is an answer, and an answer to an earlier value is dropped.
    fn check(&mut self, at: usize, step: usize, cx: &mut Context<Self>) {
        let field = &mut self.fields[at];
        field.pending = None;
        let checks = if field.disabled {
            0
        } else {
            field.checks.len()
        };
        for step in step..checks {
            let later = match &field.checks[step] {
                Check::Missing(missing) => {
                    if !missing(cx) {
                        continue;
                    }
                    let words = |words: &Locale, label: &str| (words.form.required)(label);
                    field.error = Some(Wrong::own(words, &field.label));
                    return;
                }
                Check::Now(check) => match check(cx) {
                    None => continue,
                    error => {
                        field.error = error.map(Into::into);
                        return;
                    }
                },
                Check::Later(check) => check(cx),
            };
            field.pending = Some(cx.spawn(async move |this, cx| {
                let answer = later.await;
                this.update(cx, |this, cx| this.answered(at, step, answer, cx))
                    .ok();
            }));
            return;
        }
        field.error = None;
    }

    fn answered(&mut self, at: usize, step: usize, answer: Answer, cx: &mut Context<Self>) {
        match answer {
            Ok(None) => self.check(at, step + 1, cx),
            Ok(error) => {
                self.fields[at].pending = None;
                self.fields[at].error = error.map(Into::into);
            }
            Err(failure) => {
                self.fields[at].pending = None;
                self.fields[at].error =
                    Some(Wrong::own(|words, _| words.form.unchecked.into(), ""));
                self.failure = Some(failure.into());
            }
        }
        self.settle(cx);
    }

    /// Answer whoever waits for the checks, once they are all done.
    fn settle(&mut self, cx: &mut Context<Self>) {
        if !self.is_validating() {
            let right = self.fields.iter().all(|field| field.error.is_none());
            for waiting in self.waiting.drain(..) {
                waiting.send(right).ok();
            }
        }
        cx.notify();
    }

    /// Call this when the value of a field changed.
    pub fn changed(&mut self, name: &str, cx: &mut Context<Self>) {
        let on = self.on;
        self.check_where(
            |field| {
                let shown = field.error.is_some() || field.pending.is_some();
                if field.name == name {
                    shown || field.on.unwrap_or(on) == ValidateOn::Change
                } else {
                    (shown || field.touched) && field.depends.iter().any(|one| one == name)
                }
            },
            cx,
        );
    }

    /// The keyboard left a field.
    fn left(&mut self, name: &str, cx: &mut Context<Self>) {
        if self.is_submitting() {
            return;
        }
        let on = self.on;
        for field in self.fields.iter_mut().filter(|field| field.name == name) {
            field.touched = true;
        }
        self.check_where(
            |field| {
                field.name == name
                    && field.pending.is_none()
                    && (field.error.is_some() || field.on.unwrap_or(on) == ValidateOn::Blur)
            },
            cx,
        );
    }

    fn check_all(&mut self, cx: &mut Context<Self>) {
        for field in &mut self.fields {
            field.touched = true;
        }
        self.check_where(|_| true, cx);
    }

    /// Check every field. Answers whether all are right, or `false` when the
    /// form was reset meanwhile.
    pub fn validate(&mut self, cx: &mut Context<Self>) -> Task<bool> {
        let (tell, told) = oneshot::channel();
        self.waiting.push(tell);
        self.check_all(cx);
        cx.background_spawn(async move { told.await.unwrap_or(false) })
    }

    /// Check every field, then save. The first one with an error gets the keyboard.
    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_submitting() {
            return;
        }
        self.failure = None;
        self.check_all(cx);
        if !self.is_validating() {
            return self.checked(window, cx);
        }
        let (tell, told) = oneshot::channel();
        self.waiting.push(tell);
        self.submitting = Some(cx.spawn_in(window, async move |this, cx| {
            if told.await.is_ok() {
                this.update_in(cx, |this, window, cx| this.checked(window, cx))
                    .ok();
            }
        }));
    }

    /// Every check of a submission is done: save, or show what is wrong.
    fn checked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        if self.fields.iter().any(|field| field.error.is_some()) {
            self.submitting = None;
            self.focus_first_error(window, cx);
            return;
        }
        let saved = (self.save.clone())(window, cx);
        self.submitting = Some(cx.spawn_in(window, async move |this, cx| {
            let result = saved.await;
            this.update_in(cx, |this, window, cx| {
                this.submitting = None;
                if let Err(failure) = result {
                    this.failure = match (failure.message, failure.fields.is_empty()) {
                        (None, true) => Some(Wrong::own(|words, _| words.form.failed.into(), "")),
                        (message, _) => message.map(Into::into),
                    };
                    for (name, text) in failure.fields {
                        this.set_error(&name, Some(text), cx);
                    }
                    this.focus_first_error(window, cx);
                }
                cx.notify();
            })
            .ok();
        }));
    }

    /// Forget every error and every check under way. The host puts the values
    /// back. Nothing happens while the form is being submitted.
    pub fn reset(&mut self, cx: &mut Context<Self>) -> bool {
        if self.is_submitting() {
            return false;
        }
        self.failure = None;
        self.waiting.clear();
        for field in &mut self.fields {
            field.error = None;
            field.pending = None;
            field.touched = false;
        }
        cx.notify();
        true
    }

    /// Move the keyboard to the first field with an error, once it is drawn.
    pub fn focus_first_error(&self, window: &mut Window, cx: &mut Context<Self>) {
        let wrong = self.fields.iter().find(|field| field.error.is_some());
        let Some(focus) = wrong.and_then(|field| field.focus.clone()) else {
            return;
        };
        window.defer(cx, move |window, cx| {
            if focus.contains_focused(window, cx) {
                return;
            }
            focus.focus(window, cx);
            window.focus_next(cx);
        });
    }
}

impl Focusable for FormState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        let first = self.fields.first().and_then(|field| field.focus.clone());
        first.unwrap_or_else(|| cx.focus_handle())
    }
}

/// Fields above each other, what went wrong, and the buttons.
#[derive(IntoElement)]
pub struct Form {
    ui: Controls,
    id: ElementId,
    state: Entity<FormState>,
    content: Vec<AnyElement>,
    actions: Vec<AnyElement>,
}

impl Controls {
    /// The fields of `state` with its buttons.
    pub fn form(self, id: impl Into<ElementId>, state: &Entity<FormState>) -> Form {
        Form {
            ui: self,
            id: id.into(),
            state: state.clone(),
            content: Vec::new(),
            actions: Vec::new(),
        }
    }

    /// The field called `name` in `state`, with its label and what is wrong
    /// with it around the control.
    pub fn form_field(
        self,
        state: &Entity<FormState>,
        name: impl Into<SharedString>,
        cx: &App,
    ) -> Field {
        let name = name.into();
        let Some(field) = state.read(cx).field(&name) else {
            return self.field(name);
        };
        let mut shown = self.field(field.label.clone());
        shown.required = field.required;
        shown.disabled = field.disabled;
        shown.busy = field.pending.is_some();
        shown.error = field.error.as_ref().map(|wrong| wrong.text.clone());
        shown.focus.clone_from(&field.focus);
        shown
    }
}

impl Form {
    /// Buttons below the fields, in reading order.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl ParentElement for Form {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Form {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let failure = state.failure().cloned();
        let submit = self.state.clone();
        div()
            .id(self.id)
            .test_support()
            .role(Role::Form)
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(12.))
            // Enter in a line of text submits, as a button of a form would.
            .on_action(move |_: &gpui_kit::component::input::Enter, window, cx| {
                submit.update(cx, |state, cx| state.submit(window, cx));
            })
            .children(self.content)
            .children(failure.map(|text| self.ui.alert_note(text)))
            .when(!self.actions.is_empty(), |s| {
                s.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.))
                        .mt(px(12.))
                        .children(self.actions),
                )
            })
    }
}
