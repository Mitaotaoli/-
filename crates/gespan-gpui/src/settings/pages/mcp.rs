use crate::{
    settings::{
        SettingsView,
        management::Target,
        widgets::{glass_secondary, note},
    },
    theme::*,
};
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
impl SettingsView {
    /// The page header's project, Refresh and Add MCP server.
    pub(in crate::settings) fn mcp_header_action(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.section != crate::settings::Section::Mcp {
            return None;
        }
        let busy = self.mcp_busy || self.management.as_ref().is_some_and(|e| e.busy);
        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(self.project_picker(cx))
                .child(self.refresh_button("refresh-mcp", "刷新", cx))
                .child(
                    crate::settings::widgets::icon_button_labelled(
                        "add-mcp",
                        "plus",
                        "添加 MCP 服务器",
                        crate::glass::Button::Primary,
                    )
                    .debug_selector(|| "settings-add-mcp".into())
                    .role(gpui::Role::Button)
                    .aria_label("添加 MCP 服务器")
                    .when(busy, |d| d.opacity(0.5))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if !busy {
                            this.open_management(Target::Mcp, window, cx);
                        }
                    })),
                )
                .into_any_element(),
        )
    }

    #[expect(clippy::too_many_lines, reason = "older than the limit")]
    pub(super) fn mcp_page(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let busy = self.mcp_busy || self.management.as_ref().is_some_and(|e| e.busy);
        let header = vec![
            div()
                .relative()
                .child(self.reveal_probe("mcp-servers"))
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .child(
                            div().flex().flex_wrap().items_center().gap_3().child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child("MCP 连接"),
                            ),
                        )
                        .child(
                            div()
                                .mt_1()
                                .text_size(px(12.))
                                .text_color(content(0.55))
                                .child("当前项目及你账号下的服务器。"),
                        ),
                )
                .child(div().flex().items_center().gap_2().child({
                    let label = if self.mcp_show_all {
                        "仅显示可用提供商"
                    } else {
                        "显示所有提供商"
                    };
                    crate::glass::button("mcp-show-all", label, crate::glass::Button::Ghost)
                        .debug_selector(|| "settings-mcp-show-all".into())
                        .role(gpui::Role::Button)
                        .aria_label(label)
                        .h(px(28.))
                        .text_size(px(12.5))
                        .child(icon("filter", 14.).text_color(content(0.62)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.mcp_show_all = !this.mcp_show_all;
                            cx.notify();
                        }))
                }))
                .into_any_element(),
        ];
        // Gespan's own servers and what runs now come first, then each
        // provider's connections, and the registry last.
        let mut page = self.catalog_section(cx);
        page.extend(header);
        let filter = self.mcp_filter.clone();
        let counts = std::iter::once(("all", "全部"))
            .chain(
                [
                    ("claude", "Claude Code"),
                    ("claude_desktop", "Claude Desktop"),
                    ("codex", "Codex"),
                    ("cursor", "Cursor"),
                    ("opencode", "OpenCode"),
                ]
                .into_iter()
                .filter(|(p, _)| {
                    self.mcp_show_all || self.discovery.mcp.iter().any(|s| s.provider == *p)
                }),
            )
            .map(|(id, label)| {
                let count = self
                    .discovery
                    .mcp
                    .iter()
                    .filter(|s| id == "all" || s.provider == id)
                    .count();
                (id, format!("{label} {count}"))
            })
            .collect::<Vec<_>>();
        let options = counts
            .iter()
            .map(|(id, label)| (*id, label.as_str()))
            .collect::<Vec<_>>();
        page.push(
            div()
                .flex()
                .child(self.segmented(
                    "mcp-filter",
                    "按提供商筛选 MCP 服务器",
                    &filter,
                    &options,
                    cx,
                    |this, v, cx| {
                        this.mcp_filter = v.into();
                        cx.notify();
                    },
                ))
                .into_any_element(),
        );
        if let Some(error) = &self.discovery.mcp_error {
            page.push(
                div()
                    .id("settings-page-error")
                    .role(gpui::Role::Alert)
                    .mt_3()
                    .text_size(px(12.))
                    .text_color(gpui::rgb(0xf87171))
                    .child(error.clone())
                    .into_any_element(),
            );
        }
        // While providers are still being read, say so, and still offer
        // the registry below.
        if self.discovery_loading {
            page.push(note("正在检测服务器…"));
            page.extend(self.registry_section(cx));
            return page;
        }
        let servers = self
            .discovery
            .mcp
            .iter()
            .filter(|s| filter == "all" || filter == s.provider)
            .cloned()
            .collect::<Vec<_>>();
        if servers.is_empty() {
            page.push(
                div()
                    .mt_6()
                    .child(crate::settings::widgets::empty_card(
                        "settings-mcp-empty",
                        "package",
                        "暂无 MCP 服务器",
                        if filter == "all" {
                            "你的代理尚未配置任何 MCP 服务器。"
                        } else {
                            "该代理尚未配置任何 MCP 服务器。"
                        },
                    ))
                    .into_any_element(),
            );
        } else {
            page.push(
                div()
                    .mt_6()
                    .overflow_hidden()
                    .rounded(px(14.))
                    .border_1()
                    .border_color(crate::glass::edge())
                    .bg(crate::glass::fill())
                    .bg(content(0.03))
                    .children(servers.into_iter().enumerate().map(|(ix, server)| {
                        let mut row = div()
                            .id(SharedString::from(format!("mcp-server-{ix}")))
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_3()
                            .px_4()
                            .py(px(14.))
                            .border_b_1()
                            .border_color(content(0.05))
                            .child(provider_icon(
                                if server.provider == "claude_desktop" {
                                    "claude"
                                } else {
                                    &server.provider
                                },
                                16.,
                            ))
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .child(server.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .mt_1()
                                            .text_size(px(12.))
                                            .text_color(content(0.45))
                                            .child(format!(
                                                "{} · {} · {} · {}",
                                                if server.provider == "claude_desktop" {
                                                    "Claude Desktop"
                                                } else {
                                                    gespan_core::provider::Kind::from_id(
                                                        &server.provider,
                                                    )
                                                    .label()
                                                },
                                                server.scope,
                                                server.transport,
                                                match server.status.as_str() {
                                                    "Connected" => "已连接",
                                                    "Needs authentication" => "需要认证",
                                                    "Failed" => "连接失败",
                                                    "Disabled" => "已禁用",
                                                    "Configured" => "已配置",
                                                    other => other,
                                                }
                                            )),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(11.))
                                            .text_color(content(0.35))
                                            .child(server.path.display().to_string()),
                                    ),
                            );
                        if server.provider != "claude_desktop"
                            && !server.transport.is_empty()
                            && !matches!(server.transport.as_str(), "stdio" | "local" | "ws")
                        {
                            let login = server.clone();
                            row = row.child(
                                glass_secondary(
                                    SharedString::from(format!("mcp-login-{ix}")),
                                    "登录",
                                    false,
                                    busy,
                                )
                                .child("登录")
                                .on_click(cx.listener(
                                    move |this, _, _, cx| this.mcp_action(login.clone(), false, cx),
                                )),
                            );
                        }
                        if server.provider == "claude" {
                            let mut remove = server.clone();
                            if server.path.as_os_str().is_empty() {
                                let name = server.name.clone();
                                let scope = self
                                    .mcp_remove_scopes
                                    .get(&name)
                                    .cloned()
                                    .unwrap_or_else(|| "local".into());
                                remove.scope = scope.clone();
                                row = row.child(self.segmented(
                                    "mcp-remove-scope",
                                    "选择移除该服务器的范围",
                                    &scope,
                                    &[("local", "本地"), ("project", "项目"), ("user", "用户")],
                                    cx,
                                    move |this, value, cx| {
                                        this.mcp_remove_scopes.insert(name.clone(), value.into());
                                        cx.notify();
                                    },
                                ));
                            }
                            row = row.child(
                                glass_secondary(
                                    SharedString::from(format!("mcp-remove-{ix}")),
                                    "移除",
                                    false,
                                    busy,
                                )
                                .child("移除")
                                .on_click(cx.listener(
                                    move |_, _, window, cx| {
                                        let prompt = window.prompt(
                                            gpui::PromptLevel::Warning,
                                            "移除 MCP 服务器",
                                            Some(&format!(
                                                "确定从 {} 范围中移除 {} 吗？",
                                                remove.scope, remove.name
                                            )),
                                            &["移除", "取消"],
                                            cx,
                                        );
                                        let server = remove.clone();
                                        cx.spawn(async move |this, cx| {
                                            if prompt.await == Ok(0) {
                                                let _ = this.update(cx, |this, cx| {
                                                    this.mcp_action(server, true, cx)
                                                });
                                            }
                                        })
                                        .detach();
                                    },
                                )),
                            );
                        } else {
                            let path = server.path;
                            row = row.child(
                                glass_secondary(
                                    SharedString::from(format!("mcp-show-{ix}")),
                                    "查看配置",
                                    false,
                                    false,
                                )
                                .child("查看配置")
                                .on_click(move |_, _, cx| cx.reveal_path(&path)),
                            );
                        }
                        row
                    }))
                    .into_any_element(),
            );
        }
        page.push(note("实时连接状态适用于 Claude Code。"));
        page.extend(self.registry_section(cx));
        page
    }
    pub(crate) fn refresh_mcp_health(&mut self, cx: &mut Context<Self>) {
        let cwd = self.selected_project.clone();
        let expected = cwd.clone();
        let work = cx
            .background_executor()
            .spawn(async move { gespan_core::mcp::claude_health(&cwd) });
        self.mcp_health = Some(cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                if this.selected_project != expected {
                    return;
                }
                match result {
                    Ok(output) => {
                        for line in output.lines() {
                            let Some((name, detail)) = line.split_once(": ") else {
                                continue;
                            };
                            let name = name.trim();
                            if name.is_empty()
                                || !name
                                    .bytes()
                                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                            {
                                continue;
                            }
                            let lower = detail.to_lowercase();
                            let status = if lower.contains("connected") {
                                "Connected"
                            } else if lower.contains("authentication")
                                || lower.contains("needs auth")
                            {
                                "Needs authentication"
                            } else if lower.contains("failed") {
                                "Failed"
                            } else if lower.contains("disabled") {
                                "Disabled"
                            } else {
                                "Configured"
                            };
                            let mut found = false;
                            for server in &mut this.discovery.mcp {
                                if server.provider == "claude" && server.name == name {
                                    if server.status != "Disabled" {
                                        server.status = status.into();
                                    }
                                    found = true;
                                }
                            }
                            if !found {
                                this.discovery.mcp.push(super::super::data::McpServer {
                                    name: name.into(),
                                    provider: "claude".into(),
                                    scope: "local".into(),
                                    path: Default::default(),
                                    transport: if lower.contains("http") { "http" } else { "" }
                                        .into(),
                                    status: status.into(),
                                });
                            }
                        }
                    }
                    Err(e) => {
                        this.discovery.mcp_error =
                            Some(format!("无法获取 Claude 连接状态：{e}"))
                    }
                }
                cx.notify();
            });
        }));
    }
    fn mcp_action(
        &mut self,
        server: super::super::data::McpServer,
        remove: bool,
        cx: &mut Context<Self>,
    ) {
        if self.mcp_busy {
            return;
        }
        self.mcp_busy = true;
        let cwd = self.selected_project.clone();
        let expected = cwd.clone();
        let work = cx.background_executor().spawn(async move {
            if remove {
                gespan_core::mcp::remove(&cwd, &server.name, &server.scope)
            } else {
                gespan_core::mcp::login(&cwd, &server.provider, &server.name)
            }
        });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                this.mcp_busy = false;
                if this.selected_project != expected {
                    cx.notify();
                    return;
                }
                match result {
                    Ok(()) => this.refresh(cx),
                    Err(e) => this.discovery.mcp_error = Some(e),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
