//! The native menu bar. Items dispatch GPUI actions, so their shortcuts follow
//! the live keymap and items the focused view cannot handle are disabled.
use crate::{
    Quit,
    file_editor::{Find, Format, ReloadFile, Replace, Save, ToggleAutosave, ToggleWordWrap},
    input,
    shell::*,
};
use gpui::{App, KeyBinding, Menu, MenuItem, actions};

actions!(application, [Hide, HideOthers, ShowAll]);

/// Opens a Help menu link in the browser.
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = application, no_json)]
pub(crate) struct OpenUrl(pub &'static str);

const REPO: &str = "https://github.com/0xvasanth/gespan";
const WEBSITE: &str = "https://gespan.dev";

pub(crate) fn bind(cx: &mut App) {
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|action: &OpenUrl, cx| cx.open_url(action.0));
    // App-level, so it works with no window in front. Deferred, because the
    // window it was pressed in cannot be read until its dispatch ends.
    cx.on_action(|_: &NewWindow, cx| cx.defer(crate::windows::open_new_window));
    if cfg!(target_os = "macos") {
        cx.bind_keys([
            KeyBinding::new("cmd-h", Hide, None),
            KeyBinding::new("cmd-alt-h", HideOthers, None),
            KeyBinding::new("cmd-m", MinimizeWindow, None),
        ]);
    }
}

pub(crate) fn install(prefs: &crate::settings::Preferences, cx: &mut App) {
    cx.set_menus(menus(prefs, cfg!(target_os = "macos")));
    // Windows would turn this into a jump list, which Gespan does not have.
    if cfg!(target_os = "macos") {
        cx.set_dock_menu(dock_menu());
    }
}

/// What the Dock icon's menu adds on macOS.
pub(crate) fn dock_menu() -> Vec<MenuItem> {
    vec![MenuItem::action("新建窗口", NewWindow)]
}

/// The menus, for the macOS menu bar or (`mac` false) the in-window menu bar
/// on Windows and Linux. There the app menu's items move to File and Help,
/// Hide and the Window menu are dropped, and the window's own buttons
/// minimize and maximize.
pub(crate) fn menus(prefs: &crate::settings::Preferences, mac: bool) -> Vec<Menu> {
    let mut menus = vec![
        Menu::new("Gespan").items([
            MenuItem::action("关于 Gespan", About),
            MenuItem::separator(),
            MenuItem::action("设置…", OpenSettings),
            MenuItem::action("检查更新…", CheckForUpdates),
            MenuItem::separator(),
            MenuItem::action("全部暂停", ToggleHold),
            MenuItem::separator(),
            MenuItem::action("隐藏 Gespan", Hide),
            MenuItem::action("隐藏其他", HideOthers),
            MenuItem::action("全部显示", ShowAll),
            MenuItem::separator(),
            MenuItem::action("退出 Gespan", Quit),
        ]),
        Menu::new("文件").items([
            MenuItem::action("新建窗口", NewWindow),
            MenuItem::action("打开项目…", OpenProject),
            MenuItem::action("搜索…", FocusSearch),
            MenuItem::action("转到文件…", GoToFile),
            MenuItem::action("命令面板…", OpenCommandPalette),
            MenuItem::action("在文件中查找…", SearchFiles),
            MenuItem::separator(),
            MenuItem::action("保存", Save),
            MenuItem::action("重新加载文件", ReloadFile),
            MenuItem::action("自动保存", ToggleAutosave).checked(prefs.autosave),
            MenuItem::separator(),
            MenuItem::action("新建标签页", NewCodex),
            MenuItem::action("新建 Claude 标签页", NewClaude),
            MenuItem::action("新建终端", NewTerminal),
            MenuItem::action("向右拆分终端", SplitTerminal),
            MenuItem::action("向右拆分窗格", SplitRight),
            MenuItem::action("向下拆分窗格", SplitDown),
            MenuItem::action("关闭窗格", CloseTab),
            MenuItem::action("关闭其他标签页", CloseOtherTabs),
            MenuItem::action("关闭所有标签页", CloseAllTabs),
            MenuItem::separator(),
            MenuItem::action("上一个标签页", PreviousTab),
            MenuItem::action("下一个标签页", NextTab),
            MenuItem::action("后退", VisitBack),
            MenuItem::action("前进", VisitForward),
        ]),
        Menu::new("编辑").items([
            MenuItem::action("撤销", input::Undo),
            MenuItem::action("重做", input::Redo),
            MenuItem::separator(),
            MenuItem::action("剪切", input::Cut),
            MenuItem::action("复制", input::Copy),
            MenuItem::action("粘贴", input::Paste),
            MenuItem::action("全选", input::SelectAll),
            MenuItem::separator(),
            MenuItem::action("查找", Find),
            MenuItem::action("替换", Replace),
            MenuItem::action("格式化文档", Format),
            MenuItem::action("自动换行", ToggleWordWrap).checked(prefs.file_word_wrap),
            MenuItem::separator(),
            MenuItem::action("折叠", input::FoldCode),
            MenuItem::action("展开", input::UnfoldCode),
            MenuItem::action("全部折叠", input::FoldAll),
            MenuItem::action("全部展开", input::UnfoldAll),
        ]),
        Menu::new("视图").items([
            MenuItem::action("切换侧边栏", ToggleSidebar),
            MenuItem::action("切换会话侧边栏", ToggleRightPanel),
            MenuItem::action("切换工作区样式", ToggleWorkspaceStyle),
            MenuItem::action("拉取请求", OpenInbox),
            MenuItem::action("笔记", OpenNotes),
            MenuItem::action("切换终端", ToggleTerminal),
            MenuItem::action("切换模型…", SwitchModel),
            MenuItem::separator(),
            MenuItem::action("上一个会话", PreviousSession),
            MenuItem::action("下一个会话", NextSession),
            MenuItem::action("上一个项目", PreviousProject),
            MenuItem::action("下一个项目", NextProject),
            MenuItem::separator(),
            MenuItem::action("聚焦左侧", FocusPaneLeft),
            MenuItem::action("聚焦右侧", FocusPaneRight),
            MenuItem::action("聚焦上方", FocusPaneUp),
            MenuItem::action("聚焦下方", FocusPaneDown),
            MenuItem::separator(),
            MenuItem::action("放大", ZoomIn),
            MenuItem::action("缩小", ZoomOut),
            MenuItem::action("重置缩放", ResetZoom),
            MenuItem::action("重新加载", Reload),
            MenuItem::separator(),
            MenuItem::action("侧边栏外观…", SidebarAppearance),
        ]),
        // AppKit adds its window list here once the menu is named "Window".
        Menu::new("窗口").items([
            MenuItem::action("最小化", MinimizeWindow),
            MenuItem::action("缩放", ZoomWindow),
        ]),
        Menu::new("帮助").items([
            MenuItem::action("报告问题…", crate::report::ReportIssue),
            MenuItem::separator(),
            MenuItem::action("Gespan 官网", OpenUrl(WEBSITE)),
            MenuItem::action("在 GitHub 上查看", OpenUrl(REPO)),
            MenuItem::separator(),
            MenuItem::action(
                "报告 Bug…",
                OpenUrl(concat!(
                    "https://github.com/0xvasanth/gespan",
                    "/issues/new?template=bug_report.yml"
                )),
            ),
            MenuItem::action(
                "请求功能…",
                OpenUrl(concat!(
                    "https://github.com/0xvasanth/gespan",
                    "/issues/new?template=feature_request.yml"
                )),
            ),
        ]),
    ];
    if !mac {
        menus.remove(0);
        menus.retain(|menu| menu.name != "窗口");
        let file = &mut menus[0].items;
        file.extend([
            MenuItem::separator(),
            MenuItem::action("设置…", OpenSettings),
            MenuItem::action("全部暂停", ToggleHold),
            MenuItem::separator(),
            MenuItem::action("退出", Quit),
        ]);
        if let Some(help) = menus.iter_mut().find(|menu| menu.name == "帮助") {
            help.items.splice(
                0..0,
                [
                    MenuItem::action("关于 Gespan", About),
                    MenuItem::action("检查更新…", CheckForUpdates),
                    MenuItem::separator(),
                ],
            );
        }
    }
    menus
}
