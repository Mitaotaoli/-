//! GeneralPage: the version card, then Alerts and Workspace.
use crate::glass::{self, Button, Tone};
use crate::notifications::updater::{self, Action};
use crate::settings::SettingsView;
use crate::theme::*;
use gpui::{
    AnyElement, Context, FontWeight, Role, SharedString, div, linear_color_stop, linear_gradient,
    prelude::*, px,
};

/// The pill beside the version: what the last check found. Before any check
/// has finished it says nothing rather than claim the build is current.
pub(in crate::settings) fn version_pill(action: &Action, current: bool) -> Option<(String, Tone)> {
    match action {
        Action::Install(_) => Some(("有可用更新".into(), Tone::Waiting)),
        Action::Busy(label) => Some((label.clone(), Tone::Running)),
        Action::Check if current => Some(("已是最新版本".into(), Tone::Ok)),
        Action::Check => None,
    }
}

impl SettingsView {
    #[expect(clippy::too_many_lines, reason = "older than the limit")]
    pub(super) fn general_page(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = self.prefs.clone();
        let alerts = vec![
            self.row(
                Some("sounds"),
                true,
                "提示音",
                Some("在有动态、回合完成及应用更新时播放提示音。".into()),
                vec![
                    self.toggle("sounds", "提示音", p.sounds, false, cx, |this, on, cx| {
                        this.update(cx, |p| p.sounds = on)
                    }),
                ],
            ),
            self.row(
                Some("notifications"),
                false,
                "通知",
                Some("在提醒到期、代理完成任务或需要输入时发送通知。".into()),
                {
                    let mut controls = self.notification_permission_controls(cx);
                    controls.push(self.toggle(
                        "notifications",
                        "通知",
                        p.notifications,
                        false,
                        cx,
                        |this, on, cx| {
                            this.update(cx, |p| p.notifications = on);
                            if on {
                                this.probe_notification_permission(true, cx);
                            }
                        },
                    ));
                    controls
                },
            ),
        ];
        let mut workspace = Vec::new();
        if cfg!(target_os = "macos") {
            // A shortcut another app holds reads as waiting on you, under
            // the description it qualifies.
            let description = div()
                .child(
                    div()
                        .mt(px(2.))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(4.))
                        .text_size(px(12.))
                        .line_height(px(18.))
                        .text_color(content(0.62))
                        .child("在任意应用中按")
                        .child(
                            div()
                                .debug_selector(|| "settings-quick-composer-keys".into())
                                .px(px(5.))
                                .rounded(px(4.))
                                .border_1()
                                .border_color(glass::edge())
                                .font_family(crate::fonts::monospace())
                                .text_size(px(10.5))
                                .line_height(px(16.))
                                .child(super::keybindings::quick_composer_label(&p)),
                        )
                        .child(
                            "即可唤起。按 Return 在后台启动会话；按 ⌘Return 打开会话。",
                        ),
                )
                .when_some(self.ctx.quick_error.clone(), |d, error| {
                    d.child(
                        div()
                            .debug_selector(|| "settings-quick-composer-error".into())
                            .mt(px(6.))
                            .text_size(px(12.))
                            .line_height(px(18.))
                            .text_color(Tone::Waiting.ink())
                            .child(error),
                    )
                })
                .into_any_element();
            workspace.push(self.row_parts(
                Some("quick-composer"),
                true,
                "快速输入框",
                Some(description),
                vec![self.toggle(
                    "quick-composer",
                    "快速输入框",
                    p.quick_composer,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.quick_composer = on),
                )],
                false,
            ));
        }
        workspace.push(self.row(
            Some("keep-awake"),
            !cfg!(target_os = "macos"),
            "保持屏幕唤醒",
            Some("防止空闲时屏幕变暗或锁定，避免锁屏暂停正在运行的代理。".into()),
            vec![self.segmented(
                "keep-awake",
                "保持屏幕唤醒",
                &p.keep_awake,
                &gespan_keep_awake::Mode::ALL.map(|mode| (mode.as_str(), mode.label())),
                cx,
                |this, value, cx| this.update(cx, |p| p.keep_awake = value.into()),
            )],
        ));
        workspace.push(self.row(
            Some("action-opens-terminal"),
            false,
            "运行脚本时显示终端",
            Some(
                "运行脚本时打开终端；关闭后脚本将在后台运行。".into(),
            ),
            vec![self.toggle(
                "action-opens-terminal",
                "运行脚本时显示终端",
                p.action_opens_terminal,
                false,
                cx,
                |this, on, cx| this.update(cx, |p| p.action_opens_terminal = on),
            )],
        ));
        workspace.push(self.row(
            Some("terminal-placement"),
            false,
            "终端",
            Some("新终端的打开位置：对话下方、右侧面板或独立标签页。".into()),
            vec![self.segmented(
                "terminal-placement",
                "终端",
                p.terminal_placement(),
                &[("bottom", "底部"), ("panel", "侧边面板"), ("title", "标题栏")],
                cx,
                |this, v, cx| this.update(cx, |p| p.set_terminal_placement(v)),
            )],
        ));
        if cfg!(target_os = "windows") {
            workspace.push(self.row(
                Some("close-to-tray"),
                false,
                "关闭时最小化到托盘",
                Some("关闭窗口时隐藏到系统托盘而不退出，以便运行中的代理继续工作。可通过托盘图标重新打开，或在托盘菜单中彻底退出。关闭此选项则直接关闭窗口。".into()),
                vec![self.toggle(
                    "close-to-tray",
                    "关闭时最小化到托盘",
                    p.close_to_tray,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.close_to_tray = on),
                )],
            ));
        }
        if cfg!(target_os = "macos") {
            workspace.push(self.row(
                Some("pilot-menu-bar-icon"),
                false,
                "菜单栏图标",
                Some(
                    "从 macOS 菜单栏与 Pilot 对话或打开快速输入框。".into(),
                ),
                vec![self.toggle(
                    "pilot-menu-bar-icon",
                    "菜单栏图标",
                    p.pilot_menu_bar_icon,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.pilot_menu_bar_icon = on),
                )],
            ));
        }
        vec![
            self.version_card(cx),
            self.group(None, true, "提醒", None, None, alerts),
            self.group(None, false, "工作区", None, None, workspace),
        ]
    }

    /// The build you are running, first, because it is what people come
    /// here to check: the app tile, the version and what the last check
    /// found, with release notes and harness updates as icon actions.
    fn version_card(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let updater = cx
            .try_global::<updater::Shared>()
            .map(|shared| shared.0.clone());
        let action = updater
            .as_ref()
            .map(|u| updater::action(u, cx))
            .unwrap_or(Action::Check);
        let detail = updater.as_ref().and_then(|u| updater::status(u, cx));
        let current = updater.as_ref().is_some_and(|u| updater::is_current(u, cx));
        let pill = version_pill(&action, current);
        // The pill already says the build is current.
        let detail = detail
            .filter(|_| !current)
            .unwrap_or_else(|| "查看更新日志并检查应用和代理更新。".into());
        let flash = self.flashing(Some("update"));
        glass::card()
            .debug_selector(|| "settings-row-update".into())
            .relative()
            .p(px(16.))
            .flex()
            .items_center()
            .gap(px(14.))
            .when(flash, |d| d.border_color(accent_color().opacity(0.6)))
            .child(self.reveal_probe("update"))
            .child(
                div()
                    .size(px(40.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(11.))
                    .border_1()
                    .border_color(glass::edge())
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(gpui::Hsla::from(gpui::rgb(0xc0affc)).opacity(0.35), 0.),
                        linear_color_stop(accent_color().opacity(0.25), 1.),
                    ))
                    .text_size(px(16.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(content(1.))
                    .child("G"),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .line_height(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(content(1.))
                                    .child(format!("Gespan {}", updater::version())),
                            )
                            .when_some(pill, |d, (label, tone)| {
                                d.child(
                                    glass::status(label, tone)
                                        .debug_selector(|| "settings-version-status".into()),
                                )
                            }),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(content(0.55))
                            .child(detail),
                    ),
            )
            .child(
                self.icon_action_with_tip("whats-new", "star", "更新日志")
                    .on_click(
                        cx.listener(|_, _, _, cx| {
                            cx.emit(crate::settings::SettingsEvent::WhatsNew)
                        }),
                    ),
            )
            .child(
                self.icon_action_with_tip(
                    "check-harness-updates",
                    "hammer",
                    "检查代理更新",
                )
                .on_click(cx.listener(|_, _, _, cx| {
                    cx.emit(crate::settings::SettingsEvent::CheckHarnessUpdates)
                })),
            )
            .child(self.app_update_button(action, updater, cx))
            .into_any_element()
    }

    fn icon_action_with_tip(
        &self,
        id: &'static str,
        icon: &'static str,
        label: &'static str,
    ) -> gpui::Stateful<gpui::Div> {
        glass::icon_button(id, icon)
            .role(Role::Button)
            .aria_label(label)
            .debug_selector(move || format!("settings-{id}"))
            .tooltip(move |_, cx| cx.new(|_| crate::conversation::HintTooltip(label)).into())
    }

    /// Check for updates, or once one is found, install it in place.
    fn app_update_button(
        &self,
        action: Action,
        updater: Option<gpui::Entity<updater::Updater>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let named = |button: gpui::Stateful<gpui::Div>, label: SharedString| {
            button
                .debug_selector(|| "settings-check-updates".into())
                .role(Role::Button)
                .aria_label(label)
                .h(px(30.))
        };
        match action {
            Action::Install(version) => {
                let label = SharedString::from(format!("更新至 {version}"));
                named(
                    glass::button("check-updates", label.clone(), Button::Primary),
                    label,
                )
                .on_click(move |_, _, cx| {
                    if let Some(updater) = &updater {
                        updater::install(updater, cx)
                    }
                })
                .into_any_element()
            }
            Action::Busy(label) => {
                let label = SharedString::from(label);
                named(
                    glass::button("check-updates", label.clone(), Button::Glass),
                    label,
                )
                .opacity(0.6)
                .into_any_element()
            }
            Action::Check => named(
                glass::button("check-updates", "检查更新", Button::Glass),
                "检查更新".into(),
            )
            .on_click(
                cx.listener(|_, _, _, cx| cx.emit(crate::settings::SettingsEvent::CheckAppUpdates)),
            )
            .into_any_element(),
        }
    }
}
