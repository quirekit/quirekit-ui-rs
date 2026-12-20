//! Forms, groups of fields, and choices made in a panel of their own.
use super::state::flag;
use super::*;
use crate::words::{fill, t};
use gpui_kit::{
    AppContext, Entity, Subscription, Task, TestSupportExt,
    component::input::{InputEvent, InputState, TextareaState},
};
use quirekit_ui::{
    ButtonKind, CheckboxState, Choice, FormFailure, FormField, FormState, IconName, SheetAction,
    SheetGroup,
};
use std::time::Duration;

pub(super) const ENTRIES: &[Entry] = &[
    page(&FORM, "表单", "检查填写的内容，提交并指出哪里需要修改。"),
    page(&FIELDSET, "字段组", "把相关的字段放在同一个标题下。"),
    page(
        &CHOICE_PICKER,
        "选项选择器",
        "在单独的面板里挑选，确认后生效。",
    ),
];

pub(super) const SHEETS: &[Entry] = &[page(
    &ACTION_SHEET,
    "动作面板",
    "从屏幕底部列出几项操作，适合手指点按。",
)];

/// What is typed into the form example, and its checks.
pub(in crate::docs) struct Forms {
    title: Entity<InputState>,
    about: Entity<TextareaState>,
    form: Entity<FormState>,
    name: Entity<InputState>,
    /// Asks whether the name is taken.
    unique: Entity<FormState>,
    owner: Entity<InputState>,
    group: Entity<InputState>,
    _events: Vec<Subscription>,
}

const TITLE: &str = "季度设计回顾";
/// A name that is taken.
const PROJECT: &str = "季度设计方案";
const ABOUT: &str = "记录本季度的设计决策与下一步计划。";

impl Forms {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Guide>) -> Self {
        let mut line =
            |value: &'static str| cx.new(|cx| InputState::new(window, cx).default_value(value));
        let (title, owner, group) = (line(t(TITLE)), line(t("陈宇")), line(t(PROJECT)));
        let name = line(t(PROJECT));
        let about = cx.new(|cx| TextareaState::new(window, cx).default_value(t(ABOUT)));
        let (value, guide) = (title.clone(), cx.weak_entity());
        let length = title.clone();
        let fields = [
            FormField::new("title", t("文档标题"))
                .required(move |cx| value.read(cx).value().trim().is_empty())
                .rule(move |cx| {
                    let length = length.read(cx).value().trim().chars().count();
                    (length < 4).then(|| t("标题至少需要 4 个字符").into())
                }),
            FormField::new("about", t("简介")),
        ];
        let save = move |_: &mut Window, cx: &mut App| -> Task<Result<(), FormFailure>> {
            let guide = guide.clone();
            cx.spawn(async move |cx| {
                let wait = Duration::from_millis(650);
                cx.background_executor().timer(wait).await;
                let saved = guide.update(cx, |guide, cx| {
                    let kit = &mut guide.samples.kit;
                    match kit.index("form.fails", 0) {
                        0 => {
                            let title = kit.forms.title.read(cx).value().trim().to_owned();
                            kit.put_names("form.saved", &[title.into()]);
                            cx.notify();
                            Ok(())
                        }
                        1 => Err(FormFailure::message(t("网络连接中断，内容已保留，请重试"))),
                        _ => Err(FormFailure::default().field("title", t("这个标题已经被使用"))),
                    }
                });
                saved.unwrap_or(Ok(()))
            })
        };
        let form = cx.new(|cx| FormState::new(fields, save, window, cx));
        let (typed, guide) = (name.clone(), cx.weak_entity());
        let empty = name.clone();
        let taken = move |cx: &mut App| {
            let name = typed.read(cx).value().trim().to_owned();
            let wait = cx.background_executor().timer(Duration::from_millis(900));
            let guide = guide.clone();
            cx.spawn(async move |cx| {
                wait.await;
                let offline =
                    guide.read_with(cx, |guide, _| guide.samples.kit.is("unique.off", false));
                match offline {
                    Ok(true) => Err(t("无法连接服务器，请稍后重试").into()),
                    _ => Ok((name == t(PROJECT)).then(|| t("这个名称已经被使用").into())),
                }
            })
        };
        let field = FormField::new("name", t("项目名称"))
            .required(move |cx| empty.read(cx).value().trim().is_empty())
            .rule_async(taken);
        let keep = |_: &mut Window, _: &mut App| Task::ready(Ok(()));
        let unique = cx.new(|cx| FormState::new([field], keep, window, cx));
        let events = vec![
            cx.observe(&unique, |_, _, cx| cx.notify()),
            cx.subscribe(&name, |guide, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    let form = guide.samples.kit.forms.unique.clone();
                    form.update(cx, |form, cx| form.changed("name", cx));
                }
            }),
            cx.observe(&form, |_, _, cx| cx.notify()),
            cx.subscribe(&title, |guide, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    let form = guide.samples.kit.forms.form.clone();
                    form.update(cx, |form, cx| form.changed("title", cx));
                }
            }),
        ];
        Self {
            title,
            about,
            form,
            name,
            unique,
            owner,
            group,
            _events: events,
        }
    }

    /// Puts the first values back, unless they are being saved.
    fn reset(&self, window: &mut Window, cx: &mut Context<Guide>) {
        if !self.form.update(cx, |form, cx| form.reset(cx)) {
            return;
        }
        self.title
            .update(cx, |title, cx| title.set_value(t(TITLE), window, cx));
        self.about
            .update(cx, |about, cx| about.set_value(t(ABOUT), window, cx));
    }
}

static FORM: Sheet = Sheet {
    name: "Form",
    signature: "ui.form(id, &state)\nui.form_field(&state, name, cx)",
    usage: "用于需要一起检查和保存的几个字段。改动立即生效的设置不需要表单。",
    pointer: "提交时检查全部字段，光标回到第一个需要修改的字段。保存期间不会重复提交。",
    keyboard: &[
        ("Tab", "依次访问字段和按钮。离开字段时检查它的内容。"),
        ("Enter", "在单行输入框中提交，在多行文本中换行。"),
    ],
    sizes: "字段之间和字段到按钮间距 12，按钮之间 6。宽度占满，由外层限制。",
    parameters: &[
        ID,
        (
            "state",
            "&Entity<FormState>",
            "必填",
            "字段、规则和提交方法。填写的内容仍由宿主保存。",
        ),
        ("form.action", "IntoElement", "无", "在字段下方加入按钮。"),
        (
            "FormField::required",
            "Fn(&App) -> bool",
            "选填",
            "必填，并标上星号。回调说明内容是否为空。",
        ),
        (
            "FormField::rule",
            "Fn(&App) -> Option<SharedString>",
            "无",
            "返回需要修改的原因。可以加多条，先出现的优先。",
        ),
        (
            "FormField::rule_async",
            "Fn(&mut App) -> Task<Result<Option<SharedString>, SharedString>>",
            "无",
            "需要等待的规则，例如查重名。前面的规则都通过后才执行，内容改动后丢弃旧结果。Err 表示没能检查。",
        ),
        (
            ".validate_on",
            "ValidateOn",
            "Blur",
            "离开字段 Blur、每次改动 Change，或只在提交时 Submit。有错误的字段随改动重新检查。",
        ),
        (
            "FormField::depends_on",
            "IntoIterator<Into<SharedString>>",
            "无",
            "这些字段改动后重新检查。",
        ),
        (
            "FormFailure",
            "message, field",
            "无",
            "没有保存的原因：整体的显示在按钮上方，单个字段的显示在字段下方。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let forms = &kit.forms;
        let saving = forms.form.read(cx).is_submitting();
        let fails = kit.index("form.fails", 0);
        let submit = forms.form.clone();
        let saved = kit.names("form.saved", &[]);
        let saved = match saved.first() {
            Some(title) => fill(t("最近保存：{}"), &[title]),
            None => t("尚未保存").into(),
        };
        let form = ui
            .form("demo-form", &forms.form)
            .child(
                ui.form_field(&forms.form, "title", cx)
                    .description(t("至少 4 个字符。"))
                    .child(
                        ui.input("form-title", t("文档标题"), &forms.title)
                            .invalid(forms.form.read(cx).error("title").is_some())
                            .read_only(saving),
                    ),
            )
            .child(
                ui.form_field(&forms.form, "about", cx)
                    .description(t("可选，简要说明文档内容。"))
                    .child(
                        ui.textarea("form-about", t("简介"), &forms.about, 3)
                            .read_only(saving),
                    ),
            )
            .action(
                ui.button("form-submit", t("保存文档"), ButtonKind::Primary)
                    .loading(saving)
                    .on_click(move |_, window, cx| {
                        submit.update(cx, |form, cx| form.submit(window, cx));
                    }),
            )
            .action(
                ui.button("form-reset", t("恢复初始值"), ButtonKind::Neutral)
                    .disabled(saving)
                    .on_click(press(cx, |g, window, cx| {
                        g.samples.kit.forms.reset(window, cx);
                    })),
            );
        let outcomes = [(t("保存成功"), 0), (t("网络中断"), 1), (t("标题重复"), 2)];
        let outcome = ui.segmented(
            "form-outcome",
            t("模拟结果"),
            outcomes.map(|(name, at)| Choice::new(("form-outcome", at), at, name)),
            &fails,
            super::state::index(cx, "form.fails"),
        );
        let checking = forms.unique.read(cx);
        let busy = checking.is_submitting();
        let wrong = checking.error("name").is_some();
        let check = forms.unique.clone();
        let unique = ui
            .form("unique-form", &forms.unique)
            .child(
                ui.form_field(&forms.unique, "name", cx)
                    .description(t("同一空间内不能重名。"))
                    .child(
                        ui.input("unique-name", t("项目名称"), &forms.name)
                            .invalid(wrong)
                            .read_only(busy),
                    ),
            )
            .action(
                ui.button("unique-submit", t("创建项目"), ButtonKind::Primary)
                    .loading(busy)
                    .on_click(move |_, window, cx| {
                        check.update(cx, |form, cx| form.submit(window, cx));
                    }),
            )
            .action(ui.switch(
                "unique-off",
                t("模拟断网"),
                kit.is("unique.off", false),
                flag(cx, "unique.off"),
            ));
        vec![
            story(
                "检查与保存",
                "清空标题后离开，或提交，查看提示。也可以模拟保存失败。",
                "let form = cx.new(|cx| FormState::new(\n    [FormField::new(\"title\", \"文档标题\").required(title_is_empty)],\n    save, // 返回 Task<Result<(), FormFailure>>\n    window, cx,\n));\n\nui.form(\"document\", &form)\n    .child(ui.form_field(&form, \"title\", cx).child(title_input))\n    .action(ui.button(\"save\", \"保存\", ButtonKind::Primary).on_click(submit))",
                column(16.)
                    .max_w(px(448.))
                    .mx_auto()
                    .child(row(0.).justify_start().child(outcome))
                    .child(form)
                    .child(
                        div()
                            .id("form-saved")
                            .test_support()
                            .aria_label(saved.clone())
                            .child(text(ui, saved)),
                    ),
                |g, window, cx| {
                    g.samples.kit.clear("form.");
                    g.samples.kit.forms.reset(window, cx);
                },
            ),
            story(
                "等待检查结果",
                "离开字段或提交时查重名。等待期间继续输入，会按新的内容重新检查。",
                "FormField::new(\"name\", \"项目名称\")\n    .required(name_is_empty)\n    .rule_async(|cx| name_is_taken(cx)) // 返回 Task<Result<Option<SharedString>, SharedString>>",
                column(0.).max_w(px(448.)).mx_auto().child(unique),
                |g, window, cx| {
                    g.samples.kit.clear("unique.");
                    let forms = &g.samples.kit.forms;
                    if forms.unique.update(cx, |form, cx| form.reset(cx)) {
                        forms
                            .name
                            .update(cx, |name, cx| name.set_value(t(PROJECT), window, cx));
                        // Putting the value back is not something typed.
                        forms.unique.update(cx, |form, cx| form.reset(cx));
                    }
                },
            ),
        ]
    },
};

static FIELDSET: Sheet = Sheet {
    name: "Fieldset",
    signature: "ui.fieldset(id, legend)",
    usage: "用于同属一件事的几个字段，如收货地址。只有一个字段时不需要分组。",
    pointer: "标题和说明不响应点击。停用时组内的控件也要停用。",
    keyboard: &[("Tab", "依次访问组内的控件，分组本身不接收焦点。")],
    sizes: "标题 14 半粗，说明 12。内容间距 12，描边款内边距 16、圆角 6。",
    parameters: &[
        ID,
        (
            "legend",
            "Into<SharedString>",
            "必填",
            "分组的标题，也供辅助功能读取。",
        ),
        (
            ".description",
            "Into<SharedString>",
            "不显示",
            "标题下的说明。",
        ),
        (
            ".error",
            "Option<SharedString>",
            "无",
            "整组的问题，替换说明。",
        ),
        (".outline", "—", "无边框", "四周加边框。"),
        (
            ".horizontal",
            "—",
            "上下排列",
            "内容横向排列，放不下时换行。",
        ),
        (".unnamed", "—", "显示标题", "只让辅助功能读取标题。"),
        (".meta", "IntoElement", "无", "标题右侧的内容，如状态。"),
        (".gap", "f32", "12", "内容之间的距离。"),
        (".disabled", "bool", "false", "标题变灰。控件由宿主停用。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let forms = &kit.forms;
        let options = [t("编辑"), t("评论"), t("下载")];
        let chosen = kit.set("fieldset.may", &[1]);
        let missing = chosen.is_empty().then(|| t("至少选择一项权限").into());
        let boxes = options.into_iter().enumerate().map(|(at, name)| {
            ui.checkbox(
                ("fieldset-may", at),
                name,
                if chosen.contains(&at) {
                    CheckboxState::Checked
                } else {
                    CheckboxState::Unchecked
                },
            )
            .on_change(cx.listener(move |g, _: &bool, _, cx| {
                g.samples.kit.toggle("fieldset.may", &[1], at);
                cx.notify();
            }))
        });
        vec![
            story(
                "相关的字段",
                "说明写在标题下面，不用在每个字段重复。",
                "ui.fieldset(\"document\", \"文档信息\")\n    .description(\"这些信息会显示在文档列表和分享页面。\")\n    .child(ui.field(\"标题\").child(title))\n    .child(ui.field(\"负责人\").child(owner))",
                ui.fieldset("demo-fieldset", t("文档信息"))
                    .description(t("这些信息会显示在文档列表和分享页面。"))
                    .child(ui.field(t("标题")).child(ui.input(
                        "fieldset-title",
                        t("标题"),
                        &forms.group,
                    )))
                    .child(ui.field(t("负责人")).child(ui.input(
                        "fieldset-owner",
                        t("负责人"),
                        &forms.owner,
                    ))),
                |g, window, cx| {
                    let forms = &g.samples.kit.forms;
                    for (field, value) in
                        [(&forms.group, t("季度设计方案")), (&forms.owner, t("陈宇"))]
                    {
                        field.update(cx, |field, cx| field.set_value(value, window, cx));
                    }
                },
            ),
            story(
                "横向与整组的错误",
                "取消所有选项，查看整组的提示。",
                "ui.fieldset(\"access\", \"协作者可以\")\n    .outline()\n    .horizontal()\n    .error(self.missing.clone())\n    .children(options)",
                ui.fieldset("demo-fieldset-row", t("协作者可以"))
                    .description(t("查看权限始终保留。"))
                    .outline()
                    .horizontal()
                    .error(missing)
                    .children(boxes),
                |g, _, _| g.samples.kit.clear("fieldset."),
            ),
        ]
    },
};

const DENSITIES: [(&str, &str); 4] = [
    ("紧凑", "在同一屏幕中展示更多内容"),
    ("舒适", "为文字与操作保留适当间距"),
    ("宽松", "适合触摸操作与长时间阅读"),
    ("自定义", "当前空间暂未开放"),
];
const LABELS: [(&str, &str); 5] = [
    ("设计", "视觉、交互与体验"),
    ("研究", "访谈与调研结论"),
    ("研发", "技术实现与协作"),
    ("市场", "内容推广与活动"),
    ("归档", "当前不可添加"),
];

static CHOICE_PICKER: Sheet = Sheet {
    name: "ChoicePicker",
    signature: "ui.choice_picker(id, title, choices, current, submit)",
    usage: "用于选项带说明、需要比较，或要一次选好几项的情况。只有几个短选项时用下拉选择。",
    pointer: "单选点一下就生效。多选先勾选，再点“完成”。点击外部或“取消”不改变原来的值。",
    keyboard: &[
        ("Enter / Space", "打开面板，或选择高亮的选项。"),
        ("↑ / ↓", "在选项间移动，搜索框保持焦点。"),
        ("Home / End", "跳到第一项或最后一项。"),
        ("Esc", "关闭面板，保留原来的值。"),
    ],
    sizes: "桌面面板宽 320，列表过长时滚动。手指操作时从底部滑出。",
    parameters: &[
        ID,
        (
            "title",
            "Into<SharedString>",
            "必填",
            "面板标题，也是没有选择时按钮的文字。",
        ),
        (
            "choices",
            "IntoIterator<Choice<T>>",
            "必填",
            "标签、说明、图标和停用状态。",
        ),
        (
            "current",
            "IntoIterator<T>",
            "必填",
            "当前的值。不在选项里的值会保留。",
        ),
        ("submit", "&[T]", "必填", "接收确认后的全部值。"),
        (".multiple", "—", "单选", "可以选多项，确认后生效。"),
        (".explicit", "—", "点一下生效", "单选也需要确认。"),
        (".searchable", "—", "不显示", "按标签和说明搜索。"),
        (
            ".on_query",
            "&str",
            "本地搜索",
            "由宿主搜索，配合 .loading 和 .search_error。",
        ),
        (".group", "label, choices", "无", "加入一组有标题的选项。"),
        (".busy", "bool", "false", "正在保存：面板保持打开。"),
        (
            ".error",
            "Option<SharedString>",
            "无",
            "没有保存的原因，按钮变为“重试”。",
        ),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let fails = kit.is("choice.fails", false);
        let list = |id: &'static str, all: &[(&'static str, &'static str)]| {
            let last = all.len() - 1;
            let all = all.iter().enumerate();
            all.map(|(at, &(name, about))| {
                let choice = Choice::new((id, at), at, t(name)).description(t(about));
                if at == last {
                    choice.disabled(true)
                } else {
                    choice
                }
            })
            .collect::<Vec<_>>()
        };
        let one = ui
            .choice_picker(
                "demo-density",
                t("显示密度"),
                list("density", &DENSITIES),
                [kit.index("choice.one", 1)],
                cx.listener(|g, chosen: &[usize], _, cx| {
                    if let Some(&at) = chosen.first() {
                        g.samples.kit.put("choice.one", at as f32);
                    }
                    cx.notify();
                }),
            )
            .description(t("选择适合当前屏幕的内容间距。"));
        let many = ui
            .choice_picker(
                "demo-labels",
                t("选择标签"),
                list("label", &LABELS),
                kit.set("choice.many", &[0]),
                cx.listener(|g, chosen: &[usize], _, cx| {
                    let kit = &mut g.samples.kit;
                    if !kit.is("choice.fails", false) {
                        kit.put_set("choice.many", chosen);
                    }
                    cx.notify();
                }),
            )
            .description(t("可选择多个标签，完成后统一保存。"))
            .multiple()
            .searchable()
            .error(fails.then(|| t("没有编辑权限，标签未改变").into()));
        vec![
            story(
                "选择一项",
                "点一下就生效，并关闭面板。",
                "ui.choice_picker(\"density\", \"显示密度\", densities, [self.density],\n    cx.listener(|this, chosen: &[Density], _, cx| this.set(chosen, cx)),\n)\n.description(\"选择适合当前屏幕的内容间距。\")",
                row(16.).child(one),
                |g, _, _| g.samples.kit.clear("choice.one"),
            ),
            story(
                "选择多项",
                "可以搜索。打开“模拟失败”，查看提示和重试。",
                "ui.choice_picker(\"labels\", \"选择标签\", labels, self.labels.clone(), submit)\n    .multiple()\n    .searchable()\n    .error(self.error.clone())",
                row(16.)
                    .child(many)
                    .child(div().w(px(120.)).child(ui.switch(
                        "demo-labels-fails",
                        t("模拟失败"),
                        fails,
                        flag(cx, "choice.fails"),
                    ))),
                |g, _, _| {
                    g.samples.kit.clear("choice.many");
                    g.samples.kit.clear("choice.fails");
                },
            ),
        ]
    },
};

static ACTION_SHEET: Sheet = Sheet {
    name: "ActionSheet",
    signature: "ui.action_sheet(id, title, open, close)",
    usage: "用于手机和平板上的几项操作。桌面上用菜单；需要填写内容时用对话框。",
    pointer: "从底部滑出，点一项执行并由宿主关闭。点击外部或“取消”关闭，不执行操作。",
    keyboard: &[
        ("Tab", "焦点只在面板内循环。"),
        ("Enter / Space", "执行当前操作。"),
        ("Esc", "关闭面板，焦点回到打开前的位置。"),
    ],
    sizes: "内容最宽 640，居中。每项高不低于 44，取消按钮高 44。过长时列表滚动。",
    parameters: &[
        ID,
        ("title", "Into<SharedString>", "必填", "面板的标题。"),
        (
            "open",
            "bool",
            "必填",
            "是否打开。每次渲染都要放入元素树，由它播放动画和恢复焦点。",
        ),
        ("close", "—", "必填", "请求关闭。"),
        (
            ".actions",
            "IntoIterator<SheetAction>",
            "无",
            "加入一组操作，组间有分隔线。",
        ),
        (
            ".group",
            "SheetGroup",
            "无",
            "加入一组操作，可以用 label 加标题。",
        ),
        (
            "SheetAction",
            ".description / .icon / .danger / .disabled",
            "无",
            "说明、图标、危险操作的颜色和停用。",
        ),
        (".busy", "bool", "false", "正在执行：面板不能关闭。"),
        (".error", "Option<SharedString>", "无", "没有完成的原因。"),
    ],
    stories: |g, l, cx| {
        let ui = l.ui;
        let kit = &g.samples.kit;
        let pick = |id: &'static str, label: &'static str, icon| {
            let run = act(cx, move |g, _, _| {
                g.samples.kit.put("sheet.open", 0.);
                g.samples.kit.put_names("sheet.done", &[label.into()]);
            });
            SheetAction::new(id, label, run).icon(icon)
        };
        let sheet = ui
            .action_sheet(
                "demo-sheet",
                t("项目文件操作"),
                kit.is("sheet.open", false),
                act(cx, |g, _, _| g.samples.kit.put("sheet.open", 0.)),
            )
            .description(t("查看协作记录或管理当前文档。"))
            .group(
                SheetGroup::new([
                    pick("sheet-review", t("标记待审"), IconName::Check),
                    pick("sheet-versions", t("查看版本记录"), IconName::File),
                ])
                .label(t("协作")),
            )
            .group(
                SheetGroup::new([
                    pick("sheet-move", t("移动到团队目录"), IconName::Copy)
                        .description(t("需要团队编辑权限"))
                        .disabled(true),
                    pick("sheet-trash", t("移到回收站"), IconName::Trash)
                        .description(t("可在回收站恢复"))
                        .danger(),
                ])
                .label(t("文档管理")),
            );
        let done = kit.names("sheet.done", &[t("尚未选择")])[0].clone();
        vec![story(
            "分组的操作",
            "不能使用的操作说明原因，危险操作放在最后。",
            "ui.action_sheet(\"file\", \"项目文件操作\", self.open, close)\n    .actions([\n        SheetAction::new(\"review\", \"标记待审\", review).icon(IconName::Check),\n        SheetAction::new(\"trash\", \"移到回收站\", trash).danger(),\n    ])",
            row(16.)
                .child(
                    ui.button("demo-sheet-open", t("打开分组操作"), ButtonKind::Neutral)
                        .on_click(press(cx, |g, _, _| g.samples.kit.put("sheet.open", 1.))),
                )
                .child(
                    div()
                        .id("sheet-done")
                        .test_support()
                        .aria_label(done.clone())
                        .child(text(ui, fill(t("最近动作：{}"), &[&done]))),
                )
                .child(sheet),
            |g, _, _| g.samples.kit.clear("sheet."),
        )]
    },
};
