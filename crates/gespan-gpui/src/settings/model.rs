//! The Settings pages, their rail groups and the index Settings search jumps
//! through.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Section {
    #[default]
    General,
    Diagnostics,
    /// Your machines, herdr machines and phones. Saved as `connections`
    /// before Connections came to mean services, so that still opens here.
    #[serde(alias = "connections")]
    Devices,
    /// Connected services: code hosting and issue trackers. Shown as
    /// Connections.
    Services,
    Appearance,
    Keybindings,
    Dictation,
    Chat,
    Providers,
    Mcp,
    Browser,
    Skills,
    Inbox,
    Archive,
    Worktrees,
}

pub(crate) const GROUPS: [(&str, &[Section]); 4] = [
    (
        "应用",
        &[
            Section::General,
            Section::Appearance,
            Section::Keybindings,
            Section::Dictation,
            Section::Diagnostics,
        ],
    ),
    ("连接", &[Section::Services, Section::Devices]),
    (
        "代理",
        &[
            Section::Chat,
            Section::Providers,
            Section::Mcp,
            Section::Browser,
            Section::Skills,
        ],
    ),
    (
        "工作区",
        &[Section::Inbox, Section::Archive, Section::Worktrees],
    ),
];

impl Section {
    /// In the rail's order.
    pub(crate) const ALL: [Section; 15] = [
        Section::General,
        Section::Appearance,
        Section::Keybindings,
        Section::Dictation,
        Section::Diagnostics,
        Section::Services,
        Section::Devices,
        Section::Chat,
        Section::Providers,
        Section::Mcp,
        Section::Browser,
        Section::Skills,
        Section::Inbox,
        Section::Archive,
        Section::Worktrees,
    ];
    pub(crate) fn id(self) -> &'static str {
        match self {
            Section::General => "general",
            Section::Diagnostics => "diagnostics",
            Section::Devices => "devices",
            Section::Services => "services",
            Section::Appearance => "appearance",
            Section::Keybindings => "keybindings",
            Section::Dictation => "dictation",
            Section::Chat => "chat",
            Section::Providers => "providers",
            Section::Mcp => "mcp",
            Section::Browser => "browser",
            Section::Skills => "skills",
            Section::Inbox => "inbox",
            Section::Archive => "archive",
            Section::Worktrees => "worktrees",
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Section::General => "通用",
            Section::Diagnostics => "诊断",
            Section::Devices => "设备",
            Section::Services => "连接",
            Section::Appearance => "外观",
            Section::Keybindings => "快捷键",
            Section::Dictation => "语音听写",
            Section::Chat => "对话",
            Section::Providers => "提供商",
            Section::Mcp => "MCP",
            Section::Browser => "浏览器",
            Section::Skills => "技能",
            Section::Inbox => "拉取请求",
            Section::Archive => "归档",
            Section::Worktrees => "工作树",
        }
    }
    /// Pages drawn in the glass presentation: a glass card per group,
    /// segmented tracks, accent sliders. A page joins by adding itself here.
    pub(crate) fn glass(self) -> bool {
        true
    }
    pub(crate) fn description(self) -> &'static str {
        match self {
            Section::General => "当前运行的版本、Gespan 的通知方式以及运行行为。",
            Section::Diagnostics => "报告问题、查看日志以及本机记录的故障计数。",
            Section::Devices => "通过 SSH 连接的设备、运行代理的 Herdr 主机以及配对的手机。",
            Section::Services => "已连接的服务，可从目录中添加更多。",
            Section::Appearance => "主题、配色、毛玻璃效果和布局，更改即时生效。",
            Section::Keybindings => "工作区支持的所有快捷键，涵盖应用菜单和键盘操作。",
            Section::Dictation => "通过语音输入内容，语音识别在本机完成。",
            Section::Chat => "对话记录样式、追问处理方式、文件保存及 Diff 打开方式。",
            Section::Providers => "提供商账号、Gespan 可调用的代理 CLI 以及新会话默认模型。",
            Section::Mcp => "发现各提供商的 MCP 服务器并管理其连接。",
            Section::Browser => "允许代理在 Gespan 内置浏览器中打开并使用独立标签页。",
            Section::Skills => "发现并管理来自项目、个人和代理目录的技能文件。",
            Section::Inbox => "配置拉取请求页面的显示内容、打开方式以及各项目的通知。",
            Section::Archive => "已归档的项目和对话。",
            Section::Worktrees => "管理各项目的附加工作树。",
        }
    }
    fn keywords(self) -> &'static str {
        match self {
            Section::General => "general version update sounds notifications 通用 版本 更新 提示音 通知",
            Section::Diagnostics => {
                "diagnostics crash report issue bug email github logs folder copy failures counters errors 诊断 崩溃 报告 问题 日志 文件夹 复制 故障 计数 错误"
            }
            Section::Devices => {
                "devices ssh remote host machine server environment always on herdr machines remote agents phone mobile connections 设备 远程 主机 服务器 环境 手机 移动 连接"
            }
            Section::Services => {
                "connections services github gitlab linear jira plane atlassian azure devops connect token integration 连接 服务 令牌 集成"
            }
            Section::Appearance => {
                "appearance theme dark light color accent glass blur zoom scale wallpaper sidebar tint translucency workspace style 外观 主题 深色 浅色 颜色 强调色 毛玻璃 模糊 缩放 壁纸 侧边栏 透明 工作区 样式"
            }
            Section::Keybindings => "keybindings shortcut hotkey keyboard binding 快捷键 热键 键盘 绑定",
            Section::Dictation => "dictation voice microphone speech parakeet 语音听写 语音 麦克风 听写",
            Section::Chat => {
                "chat transcript composer prompt message diff review layout format save editor 对话 聊天 记录 输入框 提示词 消息 审查 布局 格式化 保存 编辑器"
            }
            Section::Providers => {
                "providers account sign in login model harness claude codex gemini cli default hooks 提供商 账号 登录 模型 默认 钩子"
            }
            Section::Mcp => {
                "mcp tools servers connections oauth authenticate login claude codex cursor opencode 工具 服务器 连接 认证 登录"
            }
            Section::Browser => {
                "browser chrome edge brave chromium web page tabs cdp built-in in-app sign in upload 浏览器 网页 标签页 内置 登录 上传"
            }
            Section::Skills => "skills skill instructions prompt 技能 指令 提示词",
            Section::Inbox => {
                "pull requests git inbox merge requests repos repositories review bots notifications mute projects categories 拉取请求 收件箱 合并请求 仓库 审查 机器人 通知 静音 项目 分类"
            }
            Section::Archive => "archive archived restore delete hidden 归档 已归档 恢复 删除 隐藏",
            Section::Worktrees => "worktrees git branch worktree working copy project create delete 工作树 分支 工作副本 项目 创建 删除",
        }
    }
    /// The rail icon's tint as the design draws it, (dark, light); grey
    /// for the rest.
    pub(crate) fn tint(self) -> Option<(u32, u32)> {
        Some(match self {
            Section::Appearance => (0xf9a8d4, 0xdb2777),
            Section::Services => (0xa5b4fc, 0x4f46e5),
            Section::Inbox => (0x2dd4bf, 0x0d9488),
            Section::Devices => (0x5eead4, 0x0d9488),
            Section::Chat => (0xc0affc, 0x7c3aed),
            Section::Providers => (0xd97757, 0xc2410c),
            Section::Browser => (0x7dd3fc, 0x0284c7),
            Section::Skills => (0xe8c547, 0xa16207),
            Section::Worktrees => (0x6ee7b7, 0x059669),
            _ => return None,
        })
    }
    pub(crate) fn icon(self) -> &'static str {
        match self {
            Section::General => "sliders",
            Section::Diagnostics => "bug",
            Section::Devices => "smart-phone",
            Section::Services => "link-01",
            Section::Appearance => "palette",
            Section::Keybindings => "keyboard",
            Section::Dictation => "mic-01",
            Section::Chat => "message-square",
            Section::Providers => "bot",
            Section::Mcp => "globe",
            Section::Browser => "app-window",
            Section::Skills => "sparkles",
            Section::Inbox => "git-pull-request",
            Section::Archive => "archive",
            Section::Worktrees => "folder-tree",
        }
    }
}

/// SETTINGS_INDEX: (id, section, label, keywords).
pub(crate) const INDEX: &[(&str, Section, &str, &str)] = &[
    (
        "remote-machines",
        Section::Devices,
        "我的设备",
        "your machines ssh remote connect host server environment 我的设备 远程 连接 主机 服务器 环境",
    ),
    (
        "herdr-machines",
        Section::Devices,
        "Herdr 主机",
        "herdr machines remote agents ssh multiplexer upgrade 远程 代理 主机 升级",
    ),
    (
        "mobile-access",
        Section::Devices,
        "我的手机",
        "your phones phone iphone android mobile app pair qr code device revoke remove testflight 手机 移动应用 配对 二维码 设备 移除",
    ),
    (
        "mobile-remote",
        Section::Devices,
        "外出远程连接",
        "connect away from home router port upnp nat remote address public hostname vpn wifi 外出 远程连接 路由器 端口 地址 公网",
    ),
    (
        "mcp-servers",
        Section::Mcp,
        "MCP 服务器",
        "mcp servers claude tools connections oauth authenticate login add remove 服务器 工具 连接 认证 登录 添加 移除",
    ),
    (
        "browser-toggle",
        Section::Browser,
        "允许代理使用浏览器",
        "let agents use the browser chrome agents web switch on off beta 浏览器 代理 网页 开关",
    ),
    (
        "browser-access",
        Section::Browser,
        "会话访问权限",
        "thread access browser threads access always on agents 会话 访问 权限 始终开启 代理",
    ),
    (
        "browser-uploads",
        Section::Browser,
        "上传文件夹",
        "upload folders browser upload files folders hidden dotfiles 上传 文件 文件夹 隐藏文件",
    ),
    #[cfg(target_os = "macos")]
    (
        "pilot-menu-bar-icon",
        Section::General,
        "菜单栏图标",
        "menu bar icon tray pilot quick composer chat macos hide 菜单栏 图标 托盘 快速输入 隐藏",
    ),
    (
        "dictation-model",
        Section::Dictation,
        "语音模型",
        "speech model voice microphone parakeet download english multilingual delete 语音 模型 麦克风 下载 多语言 删除",
    ),
    (
        "dictation-words",
        Section::Dictation,
        "自定义词汇",
        "custom words voice vocabulary names identifiers spelling 自定义 词汇 词表 名称 拼写",
    ),
    (
        "dictation-shortcut",
        // The shortcut is set on Keybindings; Dictation no longer shows it.
        Section::Keybindings,
        "快捷键",
        "shortcut voice push to talk hold tap microphone 快捷键 语音 按住说话 麦克风",
    ),
    (
        "project-worktrees",
        Section::Worktrees,
        "项目工作树",
        "project worktrees git branch working copy create delete manage 项目 工作树 分支 工作副本 创建 删除 管理",
    ),
    (
        "update",
        Section::General,
        "版本",
        "version update upgrade release what's new build changelog 版本 更新 升级 发布 更新日志",
    ),
    (
        "sounds",
        Section::General,
        "提示音",
        "sounds audio cue chime mute volume 提示音 声音 音效 静音 音量",
    ),
    (
        "notifications",
        Section::General,
        "通知",
        "notifications notify alert toast permission reminder background 通知 提醒 弹窗 权限 后台",
    ),
    (
        "quick-composer",
        Section::General,
        "快速输入框",
        "quick composer spotlight global shortcut hotkey floating prompt anywhere 快速输入 全局 快捷键 悬浮窗",
    ),
    (
        "keep-awake",
        Section::General,
        "保持屏幕唤醒",
        "keep screen awake sleep lock idle caffeinate display power battery prevent pause 保持唤醒 防休眠 锁屏 显示 电源 电池",
    ),
    (
        "action-opens-terminal",
        Section::General,
        "运行脚本时显示终端",
        "show terminal for scripts actions commands run script dock background 终端 脚本 命令 操作 后台",
    ),
    (
        "terminal-placement",
        Section::General,
        "终端",
        "terminal placement dock bottom side right panel title bar tab shell focused layout 终端 位置 底部 侧边 面板 标签页 布局",
    ),
    (
        "file-tabs",
        Section::Chat,
        "文件标签页",
        "file tabs editor open top workspace normal session pane beside chat 文件 标签页 编辑器 工作区 会话 窗格",
    ),
    (
        "file-word-wrap",
        Section::Chat,
        "自动换行",
        "word wrap files editor long lines horizontal scroll wrapping 自动换行 文件 编辑器 长行 滚动",
    ),
    (
        "tab-animations",
        Section::Appearance,
        "标签页动画",
        "tab animations motion open close resize transition 标签页 动画 动效 过渡",
    ),
    (
        "theme",
        Section::Appearance,
        "主题",
        "theme dark light system appearance mode 主题 深色 浅色 跟随系统 外观 模式",
    ),
    (
        "wayland-window-decorations",
        Section::Appearance,
        "Wayland 窗口装饰",
        "wayland window decorations linux compositor title bar titlebar border minimize maximize close 窗口 装饰 标题栏 边框 最小化 最大化 关闭",
    ),
    (
        "workspace-theme",
        Section::Appearance,
        "工作区主题",
        "workspace theme color colour text accent syntax scheme preset harbor moss ember orchid 工作区 主题 配色 语法 预设",
    ),
    (
        "accent-color",
        Section::Appearance,
        "强调色",
        "accent color highlight bubble send button tint 强调色 高亮 气泡 发送按钮 主题色",
    ),
    (
        "diff-colors",
        Section::Appearance,
        "Diff 配色",
        "diff colors colorblind color blind accessibility added removed red green blue orange high contrast changes 差异 配色 色盲 无障碍 新增 删除 高对比度 变更",
    ),
    ("hue", Section::Appearance, "色相", "hue tint color chrome 色相 色调 颜色"),
    (
        "saturation",
        Section::Appearance,
        "饱和度",
        "saturation tint color neutral grey gray 饱和度 色调 颜色 中性 灰色",
    ),
    (
        "dark-lightness",
        Section::Appearance,
        "深色模式亮度",
        "dark-mode lightness black brightness contrast background 深色 亮度 对比度 背景",
    ),
    (
        "inset-glass",
        Section::Appearance,
        "透明窗口",
        "transparent window glass inset translucent transparency opaque desktop blur layout 透明 窗口 毛玻璃 半透明 模糊 布局",
    ),
    (
        "sidebar-opacity",
        Section::Appearance,
        "侧边栏不透明度",
        "sidebar opacity glass translucent transparency vibrancy 侧边栏 不透明度 透明度 毛玻璃",
    ),
    (
        "blur",
        Section::Appearance,
        "模糊半径",
        "blur radius glass translucent vibrancy backdrop 模糊 半径 毛玻璃 背景",
    ),
    (
        "backdrop",
        Section::Appearance,
        "背景底图",
        "backdrop gradient desktop wallpaper behind glass aurora dusk dune 背景 底图 渐变 壁纸",
    ),
    (
        "main-pane-glass",
        Section::Appearance,
        "主窗格毛玻璃",
        "main pane glass translucent transparency body window 主窗格 毛玻璃 半透明 窗口",
    ),
    (
        "new-layout-style",
        Section::Appearance,
        "工作区样式",
        "workspace style rounded boxy card frame full height layout 工作区 样式 圆角 卡片 布局",
    ),
    (
        "sidebar-notes",
        Section::Appearance,
        "笔记",
        "notes notebook markdown scratchpad sidebar show hide 笔记 笔记本 草稿 侧边栏 显示 隐藏",
    ),
    (
        "sidebar-board",
        Section::Appearance,
        "看板",
        "board kanban cards columns tasks tickets track sidebar show hide 看板 卡片 列 任务 工单 侧边栏 显示 隐藏",
    ),
    (
        "sidebar-automations",
        Section::Appearance,
        "自动化",
        "automations sidebar entries show hide 自动化 侧边栏 条目 显示 隐藏",
    ),
    (
        "sidebar-inbox",
        Section::Appearance,
        "拉取请求",
        "pull requests sidebar entries show hide 拉取请求 侧边栏 条目 显示 隐藏",
    ),
    (
        "sidebar-pilots",
        Section::Appearance,
        "Pilots",
        "pilots sidebar entries show hide 侧边栏 条目 显示 隐藏",
    ),
    (
        "sidebar-group-by",
        Section::Appearance,
        "会话分组方式",
        "group sessions by sidebar folders worktree branch group sessions rail 会话 分组 侧边栏 文件夹 工作树 分支",
    ),
    (
        "interface-scale",
        Section::Appearance,
        "界面缩放",
        "interface scale zoom font size bigger smaller ui 界面 缩放 字号 字体 大小",
    ),
    (
        "show-excluded-files",
        Section::Chat,
        "显示被忽略的文件",
        "show excluded files explorer gitignore ignored hidden files tree 忽略 排除 隐藏 文件 文件树",
    ),
    (
        "chat-background",
        Section::Appearance,
        "对话背景",
        "chat background wallpaper image picture opacity backdrop 对话 聊天 背景 壁纸 图片 不透明度",
    ),
    (
        "transcript-layout",
        Section::Chat,
        "对话记录布局",
        "transcript layout full width chat bubble message 对话 记录 布局 全宽 气泡 消息",
    ),
    (
        "anchor-prompts",
        Section::Chat,
        "将提示词固定在顶部",
        "anchor prompts to top scroll position sticky message 提示词 固定 顶部 滚动 消息",
    ),
    (
        "paced-reveal",
        Section::Chat,
        "平滑文本显示",
        "smooth text reveal streaming pacing immediate latency performance animation 平滑 文本 显示 流式 延迟 性能 动画",
    ),
    (
        "follow-up",
        Section::Chat,
        "追问行为",
        "follow-up behavior queue steer interrupt send while running 追问 排队 引导 中断 运行中发送",
    ),
    (
        "model-controls",
        Section::Chat,
        "模型控制",
        "model controls effort thinking reasoning fast service tier model picker composer 模型 控制 思考 推理 快速 选择器",
    ),
    (
        "composer-autocorrect",
        Section::Chat,
        "自动更正",
        "autocorrect spelling spell check typo macos composer 自动更正 拼写检查 错别字 输入框",
    ),
    (
        "composer-mascot",
        Section::Chat,
        "输入框吉祥物",
        "composer mascot runner animation coin fun 输入框 吉祥物 动画 趣味",
    ),
    (
        "format-on-save",
        Section::Chat,
        "保存时格式化",
        "format on save prettier quotes editor save format 保存 格式化 编辑器",
    ),
    (
        "diff-view",
        Section::Chat,
        "Diff 视图",
        "diff view unified editor review changes working tree 视图 统一 编辑器 审查 变更 工作树",
    ),
    (
        "empty-session-games",
        Section::Chat,
        "空会话小游戏",
        "empty session games pacman snake tetris arcade grid fun 空会话 小游戏 吃豆人 贪吃蛇 俄罗斯方块 趣味",
    ),
    (
        "agent-clis",
        Section::Providers,
        "代理 CLI",
        "agent clis codex opencode cursor grok pi omp fx hermes kiro antigravity devin binary path 代理 命令行 可执行文件 路径",
    ),
    (
        "provider-accounts",
        Section::Providers,
        "提供商账号",
        "provider accounts account sign in login rename remove delete credentials profile usage limit quota exhausted 提供商 账号 登录 重命名 移除 删除 凭据 配额 限额",
    ),
    (
        "show-remaining-usage",
        Section::Providers,
        "显示剩余用量",
        "show remaining usage limit meter bar left used quota percent 剩余 用量 限额 进度条 配额 百分比",
    ),
    (
        "mask-emails",
        Section::Providers,
        "隐藏账号邮箱",
        "mask account emails email privacy blur hide screenshot account 邮箱 隐私 模糊 隐藏 截图 账号",
    ),
    (
        "claude-hooks",
        Section::Providers,
        "Claude Code 钩子",
        "claude code hooks pretooluse settings.json block command notification 钩子 拦截 命令 通知",
    ),
    (
        "decision-log",
        Section::Providers,
        "决策日志",
        "decision log decisions preferences memory remember agents project choices 决策 日志 偏好 记忆 代理 项目 选择",
    ),
    (
        "decision-meaning",
        Section::Providers,
        "按语义查找相关决策",
        "find related decisions by meaning semantic embeddings vectors similar related nomic search model 语义 查找 相关 决策 向量 嵌入 搜索 模型",
    ),
    (
        "idle-agents",
        Section::Providers,
        "保持空闲代理就绪",
        "keep idle agents ready memory ram cpu performance process warm park background 空闲 代理 就绪 内存 性能 进程 后台",
    ),
    (
        "project-notifications",
        Section::Inbox,
        "项目通知",
        "project notifications mute resume sounds banners reminders categories 项目 通知 静音 恢复 提示音 横幅 提醒 分类",
    ),
    (
        "github",
        Section::Services,
        "GitHub",
        "github gh cli connect pull request sign in 连接 拉取请求 登录",
    ),
    (
        "gitlab",
        Section::Services,
        "GitLab",
        "gitlab token self-managed merge request connect 令牌 自托管 合并请求 连接",
    ),
    (
        "azuredevops",
        Section::Services,
        "ADO",
        "ado azure devops boards repos pull request pat organization connect 看板 仓库 拉取请求 组织 连接",
    ),
    (
        "jira",
        Section::Services,
        "Jira",
        "jira atlassian cloud site email api token issues projects connect 云 站点 邮箱 令牌 问题 项目 连接",
    ),
    (
        "linear",
        Section::Services,
        "Linear",
        "linear api key issues teams connect 密钥 问题 团队 连接",
    ),
    (
        "show-archived",
        Section::Archive,
        "在侧边栏中显示已归档项",
        "show archived in the sidebar hidden conversations list 侧边栏 显示 已归档 隐藏 对话 列表",
    ),
];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SearchResult {
    pub section: Section,
    pub setting: Option<&'static str>,
    pub label: &'static str,
}

fn score(needle: &str, label: &str, keywords: &str) -> Option<f32> {
    let lower = label.to_lowercase();
    if lower.starts_with(needle) {
        Some(0.)
    } else if lower.contains(needle) {
        Some(1.)
    } else if keywords.to_lowercase().contains(needle) {
        Some(2.)
    } else {
        None
    }
}

/// searchSettings: individual settings first, then whole sections.
pub(crate) fn search(query: &str, compositor: &str) -> Vec<SearchResult> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(f32, SearchResult)> = Vec::new();
    for &(id, section, label, keywords) in INDEX {
        if id == "wayland-window-decorations" && compositor != "Wayland" {
            continue;
        }
        if id == "blur" && !crate::window_blur::BLUR_ADJUSTABLE {
            continue;
        }
        if id == "herdr-machines" && !crate::machines::MACHINES_VISIBLE {
            continue;
        }
        if let Some(s) = score(&needle, label, keywords) {
            scored.push((
                s,
                SearchResult {
                    section,
                    setting: Some(id),
                    label,
                },
            ));
        }
    }
    for section in Section::ALL {
        let keywords = format!("{} {}", section.description(), section.keywords());
        if let Some(s) = score(&needle, section.label(), &keywords) {
            scored.push((
                s + 0.5,
                SearchResult {
                    section,
                    setting: None,
                    label: section.label(),
                },
            ));
        }
    }
    scored.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| a.1.label.to_lowercase().cmp(&b.1.label.to_lowercase()))
    });
    scored.into_iter().take(8).map(|(_, r)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keep_awake_is_found_by_the_words_people_use_for_a_locking_laptop() {
        for query in ["keep awake", "sleep", "lock", "caffeinate"] {
            let results = search(query, "");
            let hit = results.iter().find(|r| r.setting == Some("keep-awake"));
            assert_eq!(hit.map(|r| r.section), Some(Section::General), "{query}");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn menu_bar_icon_is_in_general() {
        let results = search("menu bar", "");
        let hit = results
            .iter()
            .find(|r| r.setting == Some("pilot-menu-bar-icon"));
        assert_eq!(hit.map(|r| r.section), Some(Section::General));
    }

    #[test]
    fn the_rail_groups_every_section_as_designed() {
        assert_eq!(Section::ALL.len(), 15);
        let grouped: Vec<Section> = GROUPS.iter().flat_map(|(_, s)| s.iter().copied()).collect();
        assert_eq!(grouped, Section::ALL, "ALL follows the rail, each once");
        let names: Vec<&str> = GROUPS.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, ["App", "Connect", "Agents", "Workspace"]);
        assert_eq!(
            GROUPS[0].1,
            [
                Section::General,
                Section::Appearance,
                Section::Keybindings,
                Section::Dictation,
                Section::Diagnostics
            ]
        );
        assert_eq!(GROUPS[1].1, [Section::Services, Section::Devices]);
        assert_eq!(
            GROUPS[2].1,
            [
                Section::Chat,
                Section::Providers,
                Section::Mcp,
                Section::Browser,
                Section::Skills
            ]
        );
        assert_eq!(
            GROUPS[3].1,
            [Section::Inbox, Section::Archive, Section::Worktrees]
        );
        // Services are called Connections; machines and phones are Devices.
        assert_eq!(Section::Services.label(), "Connections");
        assert_eq!(Section::Devices.label(), "Devices");
        for query in ["dictation", "microphone", "parakeet", "microphone speech"] {
            assert!(
                search(query, "")
                    .iter()
                    .any(|r| r.section == Section::Dictation),
                "{query}"
            );
        }
        assert_eq!(
            serde_json::to_string(&Section::Dictation).unwrap(),
            "\"dictation\""
        );
    }

    #[test]
    fn kanban_finds_the_board_setting_in_the_sidebar_group() {
        assert!(
            search("kanban", "")
                .iter()
                .any(|r| r.setting == Some("sidebar-board") && r.section == Section::Appearance)
        );
    }

    #[test]
    fn color_and_translucency_default_to_neutral_black_glass() {
        use crate::settings::preferences::Preferences;
        let defaults = Preferences::default();
        assert_eq!(
            (
                defaults.theme_hue,
                defaults.theme_saturation,
                defaults.theme_dark_lightness,
                defaults.sidebar_opacity,
                defaults.sidebar_blur,
            ),
            (0, 0, 0, 90, 7)
        );
        assert!(defaults.inset_glass && defaults.body_glass);
        // Restore defaults on Appearance lands on the same values.
        let mut changed = Preferences {
            theme_hue: 240,
            theme_saturation: 40,
            theme_dark_lightness: 9,
            sidebar_opacity: 85,
            sidebar_blur: 24,
            inset_glass: false,
            body_glass: false,
            ..Preferences::default()
        };
        changed.restore_appearance();
        assert_eq!(changed, defaults);
    }

    #[test]
    fn board_is_on_until_turned_off() {
        assert!(crate::settings::preferences::Preferences::default().board);
    }

    #[test]
    fn moved_rows_are_found_on_their_new_pages() {
        for (query, id, section) in [
            ("file tabs", "file-tabs", Section::Chat),
            ("word wrap", "file-word-wrap", Section::Chat),
            ("show excluded files", "show-excluded-files", Section::Chat),
            ("tab animations", "tab-animations", Section::Appearance),
        ] {
            let hit = search(query, "")
                .into_iter()
                .find(|r| r.setting == Some(id));
            assert_eq!(hit.map(|r| r.section), Some(section), "{query}");
        }
        for id in ["file-tabs", "file-word-wrap", "show-excluded-files"] {
            let entries: Vec<_> = INDEX.iter().filter(|e| e.0 == id).collect();
            assert_eq!(entries.len(), 1, "{id} is indexed once");
            assert_eq!(entries[0].1, Section::Chat, "{id}");
        }
    }

    #[test]
    fn the_top_bar_tabs_choice_is_gone_from_search() {
        // The strip is always ungrouped now; nothing to find or jump to.
        assert!(INDEX.iter().all(|e| e.0 != "title-tabs"));
        for query in ["top bar tabs", "grouping projects"] {
            assert!(
                search(query, "")
                    .iter()
                    .all(|r| r.setting != Some("title-tabs")),
                "{query}"
            );
        }
    }

    #[test]
    fn the_workspace_style_row_is_searchable() {
        for query in ["boxy", "workspace style"] {
            let hit = search(query, "")
                .into_iter()
                .find(|r| r.setting == Some("new-layout-style"));
            assert_eq!(hit.map(|r| r.section), Some(Section::Appearance), "{query}");
        }
    }

    #[test]
    fn retired_rows_are_not_searchable() {
        for id in [
            "inset-layout",
            "rail-pilots-pinned",
            "pilots-enabled",
            "notes",
            "board",
            "working-agents",
            "sidebar-activity",
            "search-panel",
        ] {
            assert!(INDEX.iter().all(|e| e.0 != id), "{id} is still indexed");
        }
    }

    #[test]
    fn a_remembered_connections_section_opens_devices() {
        let old: Section = serde_json::from_str("\"connections\"").unwrap();
        assert_eq!(old, Section::Devices);
        assert_eq!(
            serde_json::to_string(&Section::Devices).unwrap(),
            "\"devices\""
        );
        let services: Section = serde_json::from_str("\"services\"").unwrap();
        assert_eq!(services, Section::Services);
        // Machines and phones are found under Devices, services under
        // Connections.
        let section = |id| INDEX.iter().find(|e| e.0 == id).map(|e| e.1);
        assert_eq!(section("remote-machines"), Some(Section::Devices));
        assert_eq!(section("mobile-access"), Some(Section::Devices));
        for id in ["github", "gitlab", "azuredevops", "jira", "linear"] {
            assert_eq!(section(id), Some(Section::Services), "{id}");
        }
        assert!(Section::Devices.description().contains("herdr"));
        assert!(Section::Devices.description().contains("phones"));
    }

    #[test]
    fn section_copy_names_what_each_page_now_holds() {
        assert_eq!(
            Section::General.description(),
            "The build you are running, how Gespan reaches you, and how it runs."
        );
        assert_eq!(
            Section::Appearance.description(),
            "Theme, colour, glass and layout. Changes apply as you make them."
        );
        assert!(!Section::General.keywords().contains("rail"));
        assert!(!Section::Appearance.keywords().contains("rail"));
    }

    #[test]
    fn wayland_decorations_are_searchable_only_on_wayland() {
        for query in ["Wayland", "window decorations", "compositor", "title bar"] {
            let results = search(query, "Wayland");
            let result = results
                .iter()
                .find(|r| r.setting == Some("wayland-window-decorations"))
                .unwrap();
            assert_eq!(result.section, Section::Appearance);
            for compositor in ["X11", "Headless", ""] {
                assert!(
                    search(query, compositor)
                        .iter()
                        .all(|r| r.setting != Some("wayland-window-decorations"))
                );
            }
        }
    }

    #[test]
    fn rows_win_their_own_name_and_shared_appearance_rows_are_searchable() {
        let results = search("theme", "Wayland");
        assert_eq!(results[0].setting, Some("theme"));
        assert_eq!(results[1].setting, Some("workspace-theme"));
        assert!(
            search("hue", "Wayland")
                .iter()
                .any(|r| r.setting == Some("hue"))
        );
        assert!(
            search("workspace theme", "Wayland")
                .iter()
                .any(|r| r.setting == Some("workspace-theme"))
        );
        let pages = search("archive", "Wayland");
        assert!(
            pages
                .iter()
                .any(|r| r.section == Section::Archive && r.setting.is_none())
        );
    }
}
