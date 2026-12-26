//! ChatPage.
use crate::settings::SettingsView;
use crate::theme::content;
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};

impl SettingsView {
    #[expect(clippy::too_many_lines, reason = "older than the limit")]
    pub(super) fn chat_page(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = self.prefs.clone();
        let transcript =
            vec![
                // The title sits at the top of the two pictures.
                self.row_parts(
                    Some("transcript-layout"),
                    true,
                    "对话记录布局",
                    Some(self.description(
                        "以全宽样式或右对齐聊天气泡样式显示提示词。",
                    )),
                    vec![self.transcript_layouts(&p.transcript_layout, cx)],
                    true,
                ),
                self.row(
                    Some("anchor-prompts"),
                    false,
                    "将提示词固定在顶部",
                    Some("将新提示词置于顶部，回复显示在下方。".into()),
                    vec![self.toggle(
                        "anchor-prompts",
                        "将提示词固定在顶部",
                        p.anchor_prompts,
                        false,
                        cx,
                        |this, on, cx| this.update(cx, |p| p.anchor_prompts = on),
                    )],
                ),
                self.row(
                    Some("paced-reveal"),
                    false,
                    "平滑文本显示",
                    Some("逐步平滑显示流式输出文本。".into()),
                    vec![self.toggle(
                        "paced-reveal",
                        "平滑文本显示",
                        p.paced_reveal,
                        false,
                        cx,
                        |this, on, cx| this.update(cx, |p| p.paced_reveal = on),
                    )],
                ),
            ];
        let composer = vec![
            self.row(
                Some("follow-up"),
                true,
                "追问行为",
                Some("将追问排队等待当前回合完成，或立即引导当前回合。".into()),
                vec![self.segmented(
                    "follow-up",
                    "追问行为",
                    &p.follow_up,
                    &[("queue", "排队"), ("steer", "引导")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.follow_up = v.into()),
                )],
            ),
            self.row(
                Some("model-controls"),
                false,
                "模型控制",
                Some("在选择器旁显示模型选项，而非收在模型菜单内。".into()),
                vec![self.segmented(
                    "model-controls",
                    "模型控制",
                    &p.model_controls,
                    &[("menu", "菜单内"), ("beside", "选择器旁")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.model_controls = v.into()),
                )],
            ),
            self.row(
                Some("composer-autocorrect"),
                false,
                "自动更正",
                Some("对提示词进行拼写检查和自动更正。".into()),
                vec![self.toggle(
                    "composer-autocorrect",
                    "自动更正",
                    p.autocorrect,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.autocorrect = on),
                )],
            ),
        ];
        let editor = vec![
            self.row(
                Some("file-tabs"),
                true,
                "文件标签页",
                Some("选择文件的打开位置。".into()),
                vec![self.segmented(
                    "file-tabs",
                    "文件标签页",
                    &p.file_tabs,
                    &[("pane", "对话旁"), ("workspace", "顶部栏")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.file_tabs = v.into()),
                )],
            ),
            self.row(
                Some("file-word-wrap"),
                false,
                "自动换行",
                Some("长行自动换行以适配编辑器宽度。".into()),
                vec![self.toggle(
                    "file-word-wrap",
                    "自动换行",
                    p.file_word_wrap,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.file_word_wrap = on),
                )],
            ),
            self.row(
                Some("show-excluded-files"),
                false,
                "显示被忽略的文件",
                Some("在文件浏览器中显示 Git 忽略的文件和文件夹（如构建产物和依赖）。".into()),
                vec![self.toggle(
                    "show-excluded-files",
                    "显示被忽略的文件",
                    p.show_excluded_files,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.show_excluded_files = on),
                )],
            ),
            self.row(
                Some("format-on-save"),
                false,
                "保存时格式化",
                Some("保存前使用 Prettier 格式化受支持的文件。".into()),
                vec![self.toggle(
                    "format-on-save",
                    "保存时格式化",
                    p.format_on_save,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.format_on_save = on),
                )],
            ),
        ];
        let review = vec![self.row(
            Some("diff-view"),
            true,
            "Diff 视图",
            Some("在编辑器中或统一 Diff 视图中审查变更。".into()),
            vec![self.segmented(
                "diff-view",
                "Diff 视图",
                &p.diff_view,
                &[("editor", "编辑器"), ("unified", "统一视图")],
                cx,
                |this, v, cx| this.update(cx, |p| p.diff_view = v.into()),
            )],
        )];
        let extras = vec![
            self.row(
                Some("composer-mascot"),
                true,
                "输入框吉祥物",
                Some("代理工作时显示项目吉祥物。".into()),
                vec![self.toggle(
                    "composer-mascot",
                    "输入框吉祥物",
                    p.composer_mascot,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.composer_mascot = on),
                )],
            ),
            self.row(
                Some("empty-session-games"),
                false,
                "空会话小游戏",
                Some("在空白会话中显示可玩的小游戏。".into()),
                vec![self.toggle(
                    "empty-session-games",
                    "空会话小游戏",
                    p.empty_session_games,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.empty_session_games = on),
                )],
            ),
        ];
        vec![
            self.group(None, true, "对话记录", None, None, transcript),
            self.group(None, false, "输入框", None, None, composer),
            self.group(None, false, "编辑器", None, None, editor),
            self.group(None, false, "代码审查", None, None, review),
            self.group(None, false, "更多", None, None, extras),
        ]
    }
}

impl SettingsView {
    /// Full width and Chat as small transcripts: your prompt tinted across
    /// the column, or as a bubble on the right.
    fn transcript_layouts(&self, value: &str, cx: &mut Context<Self>) -> AnyElement {
        let line = |width: f32, alpha: f32| {
            div()
                .h(px(6.))
                .w(gpui::relative(width))
                .rounded(px(3.))
                .bg(content(alpha))
        };
        // Your prompt, in the accent, so the two layouts read apart.
        let mine = || crate::theme::accent_color().opacity(0.55);
        div()
            .id("segmented-transcript-layout")
            .debug_selector(|| "settings-segmented-transcript-layout".into())
            .role(gpui::Role::RadioGroup)
            .aria_label("对话记录布局")
            .flex()
            .gap(px(14.))
            .children(
                [("full", "全宽"), ("chat", "气泡")].map(|(option, label)| {
                    let on = value == option;
                    let preview =
                        div()
                            .w(px(112.))
                            .h(px(72.))
                            .rounded(px(10.))
                            .p(px(8.))
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .bg(content(0.04))
                            .map(|d| {
                                if option == "chat" {
                                    d.child(div().flex().justify_end().child(
                                        div().w(px(56.)).h(px(9.)).rounded(px(5.)).bg(mine()),
                                    ))
                                } else {
                                    d.child(line(1., 0.).h(px(8.)).bg(mine()))
                                }
                            })
                            .child(line(0.92, 0.14))
                            .child(line(0.7, 0.1))
                            .child(line(0.85, 0.1));
                    crate::settings::widgets::picture_option(
                        SharedString::from(format!("segmented-transcript-layout-{option}")),
                        preview,
                        label,
                        on,
                    )
                    .debug_selector(move || format!("settings-transcript-layout-{option}"))
                    .role(gpui::Role::RadioButton)
                    .aria_label(label)
                    .aria_selected(on)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.update(cx, |p| p.transcript_layout = option.into())
                    }))
                }),
            )
            .into_any_element()
    }
}
