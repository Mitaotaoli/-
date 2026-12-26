use crate::{
    settings::{Section, SettingsEvent, SettingsView},
    theme::*,
};
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};

impl SettingsView {
    /// Which teams' issues reach the inbox, the Inbox's Teams filter here.
    pub(super) fn linear_teams(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let teams = self.ctx.linear_teams.clone();
        div()
            .debug_selector(|| "settings-linear-teams".into())
            .px_4()
            .py_3()
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child("团队"),
            )
            .child(
                div()
                    .mt_1()
                    .text_size(px(12.))
                    .text_color(content(0.45))
                    .child("未勾选的团队不会出现在收件箱中。"),
            )
            .child(div().mt_2().flex().flex_col().gap(px(2.)).children(
                teams.into_iter().enumerate().map(|(ix, (team, shown))| {
                    let id = team.id.clone();
                    div()
                        .id(SharedString::from(format!("settings-linear-team-{ix}")))
                        .debug_selector(move || format!("settings-linear-team-{ix}"))
                        .role(gpui::Role::CheckBox)
                        .aria_label(team.name.clone())
                        .aria_toggled(if shown {
                            gpui::Toggled::True
                        } else {
                            gpui::Toggled::False
                        })
                        .h(px(28.))
                        .px_2()
                        .rounded_md()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(px(13.))
                        .cursor_pointer()
                        .hover(|s| s.bg(content(0.05)))
                        .child(div().flex_1().min_w_0().truncate().child(team.name))
                        .when(!team.key.is_empty(), |d| {
                            d.child(
                                div()
                                    .flex_shrink_0()
                                    .text_color(content(0.4))
                                    .child(team.key),
                            )
                        })
                        .when(shown, |d| d.child(icon("check", 14.)))
                        .on_click(cx.listener(move |_, _, _, cx| {
                            cx.emit(SettingsEvent::ToggleLinearTeam(id.clone()))
                        }))
                }),
            ))
            .into_any_element()
    }

    /// Settings › Pull requests: which repositories Pull requests lists, review requests from
    /// other repos, how it opens, Notify me and bot folding. Hosts are
    /// connected in Connections.
    #[expect(clippy::too_many_lines, reason = "older than the limit")]
    pub(super) fn inbox_page(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(inbox) = self.ctx.inbox.clone() else {
            return vec![
                div()
                    .debug_selector(|| "settings-git-loading".into())
                    .px_4()
                    .py_3()
                    .text_size(px(12.))
                    .text_color(content(0.55))
                    .child("正在加载你的仓库…")
                    .into_any_element(),
            ];
        };
        let git = inbox.read(cx).git_settings();
        let search_input = inbox.read(cx).repo_search_input();
        let pointer = div()
            .debug_selector(|| "settings-git-connections".into())
            .px(px(4.))
            .flex()
            .items_center()
            .gap(px(4.))
            .text_size(px(12.5))
            .text_color(content(0.62))
            .child("配置拉取请求页面的显示内容和打开方式。代码托管服务请在")
            .child(
                div()
                    .id("settings-open-connections")
                    .debug_selector(|| "settings-open-connections".into())
                    .role(gpui::Role::Link)
                    .aria_label("打开连接设置")
                    .cursor_pointer()
                    .text_color(accent_color())
                    .child("连接")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.select_section(Section::Services, cx);
                        cx.emit(SettingsEvent::Section(Section::Services));
                    })),
            )
            .child("中配置。")
            .into_any_element();

        let mut repo_rows: Vec<AnyElement> = Vec::new();
        if git.repos.is_empty() {
            repo_rows.push(
                div()
                    .debug_selector(|| "settings-git-no-repos".into())
                    .px_4()
                    .py_3()
                    .text_size(px(12.))
                    .text_color(content(0.55))
                    .child(if git.loading {
                        "正在查找项目仓库…"
                    } else {
                        "请打开包含 GitHub、GitLab 或 Azure DevOps 远程仓库的项目，或在下方手动添加仓库。"
                    })
                    .into_any_element(),
            );
        }
        for (ix, row) in git.repos.iter().enumerate() {
            let host = gespan_core::inbox::provider_label(&row.provider);
            let control = if row.added {
                let (provider, repo) = (row.provider.clone(), row.repo.clone());
                let inbox = inbox.clone();
                crate::glass::button(
                    SharedString::from(format!("settings-git-remove-{ix}")),
                    "移除",
                    crate::glass::Button::Ghost,
                )
                .debug_selector(move || format!("settings-git-remove-{ix}"))
                .role(gpui::Role::Button)
                .aria_label(format!("移除 {}", row.repo))
                .h(px(28.))
                .on_click(move |_, _, cx| {
                    inbox.update(cx, |inbox, cx| {
                        inbox.remove_added_repo(&provider, &repo, cx)
                    })
                })
                .into_any_element()
            } else {
                let on = !row.hidden;
                let (provider, repo) = (row.provider.clone(), row.repo.clone());
                let inbox = inbox.clone();
                div()
                    .id(SharedString::from(format!("settings-git-repo-{ix}")))
                    .debug_selector(move || format!("settings-git-repo-{ix}"))
                    .role(gpui::Role::Switch)
                    .aria_label(format!("在拉取请求中显示 {}", row.repo))
                    .aria_toggled(if on {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .relative()
                    .flex_shrink_0()
                    .rounded_full()
                    .h(px(18.))
                    .w(px(30.))
                    .cursor_pointer()
                    .bg(if on { accent_color() } else { content(0.16) })
                    .child(
                        div()
                            .absolute()
                            .top(px(2.))
                            .left(px(if on { 14. } else { 2. }))
                            .size(px(14.))
                            .rounded_full()
                            .bg(gpui::rgb(0xffffff)),
                    )
                    .on_click(move |_, _, cx| {
                        inbox.update(cx, |inbox, cx| {
                            inbox.set_repo_hidden(&provider, &repo, on, cx)
                        })
                    })
                    .into_any_element()
            };
            repo_rows.push(self.row(
                None,
                ix == 0,
                row.repo.clone(),
                Some(format!("{} · {host}", row.source).into()),
                vec![control],
            ));
        }
        let hits = git.hits.iter().enumerate().map(|(ix, hit)| {
            let inbox = inbox.clone();
            let chosen = hit.clone();
            div()
                .id(SharedString::from(format!("settings-git-hit-{ix}")))
                .debug_selector(move || format!("settings-git-hit-{ix}"))
                .role(gpui::Role::Button)
                .aria_label(format!("添加 {}", hit.repo))
                .h(px(30.))
                .px_2()
                .rounded_md()
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .hover(|s| s.bg(content(0.05)))
                .text_size(px(12.5))
                .child(icon("plus", 13.).text_color(accent_color()))
                .child(div().flex_1().min_w_0().truncate().child(hit.repo.clone()))
                .child(
                    div()
                        .text_color(content(0.45))
                        .child(gespan_core::inbox::provider_label(&hit.provider)),
                )
                .on_click(move |_, _, cx| {
                    let hit = chosen.clone();
                    inbox.update(cx, |inbox, cx| inbox.add_searched_repo(hit, cx))
                })
                .into_any_element()
        });
        repo_rows.push(
            div()
                .debug_selector(|| "settings-git-add-repo".into())
                .px(px(16.))
                .py(px(12.))
                .border_t_1()
                .border_color(content(0.06))
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    crate::glass::field()
                        .child(
                            icon(if git.searching { "loader" } else { "search" }, 14.)
                                .text_color(content(0.55)),
                        )
                        .child(div().flex_1().min_w_0().child(search_input)),
                )
                .children(hits)
                .when_some(git.search_error.clone(), |d, error| {
                    d.child(
                        div()
                            .text_size(px(12.))
                            .text_color(crate::glass::Tone::Bad.ink())
                            .child(error),
                    )
                })
                .into_any_element(),
        );
        let repos = self.glass_group(
            Some("git-repos"),
            "我的仓库",
            Some("拉取请求仅列出以下仓库：你在 Gespan 中打开的项目的远程仓库以及你手动添加的仓库，不会拉取组织内的其他仓库。".into()),
            None,
            None,
            repo_rows,
        );

        let code_review = self.code_review_group(&git, &inbox, cx);
        let pref_toggle =
            |this: &Self,
             id: &'static str,
             label: &'static str,
             on: bool,
             cx: &mut Context<Self>,
             change: fn(&mut gespan_core::inbox::queue::Prefs, bool)| {
                let inbox = inbox.clone();
                this.toggle(id, label, on, false, cx, move |_, on, cx| {
                    inbox.update(cx, |inbox, cx| {
                        inbox.change_git_prefs(|p| change(p, on), cx)
                    })
                })
            };
        let other = self.glass_group(
            Some("git-other-repos"),
            "其他仓库",
            None,
            None,
            None,
            vec![self.row(
                Some("git-other-repos-row"),
                true,
                "显示来自其他仓库的审查请求",
                Some("在你有权限的所有仓库中搜索请求你审查的 PR，并折叠显示在列表下方，可一键添加仓库。".into()),
                vec![pref_toggle(self, "git-other-repos", "显示来自其他仓库的审查请求", git.other_repos, cx, |p, on| p.other_repos = on)],
            )],
        );
        let opens = {
            use gespan_core::inbox::queue::View;
            let inbox = inbox.clone();
            self.select(
                "git-opens-on",
                "默认打开视图",
                git.opens_on.id(),
                View::TABS
                    .into_iter()
                    .map(|view| {
                        (
                            view.id().to_string(),
                            SharedString::from(view.label()),
                            None,
                        )
                    })
                    .collect(),
                Some(160.),
                cx,
                move |_, value, cx| {
                    let view = View::TABS
                        .into_iter()
                        .find(|view| view.id() == value)
                        .unwrap_or_default();
                    inbox.update(cx, |inbox, cx| {
                        inbox.change_git_prefs(|p| p.opens_on = view, cx)
                    })
                },
            )
        };
        let opening = self.glass_group(
            Some("git-opening"),
            "打开拉取请求",
            None,
            None,
            None,
            vec![
                self.row(
                    Some("git-opens-on-row"),
                    true,
                    "默认打开视图",
                    Some("拉取请求页面首次打开时显示的视图，每页 25 条。".into()),
                    vec![opens],
                ),
                self.row(
                    Some("git-keep-filters-row"),
                    false,
                    "记住各视图的筛选条件",
                    Some("重启后恢复上次在各视图中使用的筛选条件。".into()),
                    vec![pref_toggle(
                        self,
                        "git-keep-filters",
                        "记住各视图的筛选条件",
                        git.keep_filters,
                        cx,
                        |p, on| p.keep_filters = on,
                    )],
                ),
                self.row(
                    Some("git-notify-row"),
                    false,
                    "通知我",
                    Some("当有人请求我审查或我的拉取请求检查失败时发送通知。".into()),
                    vec![pref_toggle(
                        self,
                        "git-notify",
                        "通知我",
                        git.notify,
                        cx,
                        |p, on| p.notify = on,
                    )],
                ),
                self.row(
                    Some("git-fold-bots-row"),
                    false,
                    "折叠机器人拉取请求",
                    Some("将 dependabot 和 renovate 等机器人的 PR 归入机器人视图。".into()),
                    vec![pref_toggle(
                        self,
                        "git-fold-bots",
                        "折叠机器人拉取请求",
                        git.fold_bots,
                        cx,
                        |p, on| p.fold_bots = on,
                    )],
                ),
            ],
        );
        vec![
            pointer,
            repos,
            code_review,
            other,
            opening,
            self.project_notification_settings(cx),
        ]
    }
}
