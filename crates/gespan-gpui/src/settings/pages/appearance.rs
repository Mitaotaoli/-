//! AppearancePage: a live preview, then Theme, Color, Glass, Layout, Chat
//! background and Diff colors cards.
use crate::glass::{self, Button};
use crate::popover::{Align, Anchor, Side, popover};
use crate::settings::{
    Preferences, SettingsEvent, SettingsView, SliderKind, widgets::picture_option,
};
use crate::theme::*;
use crate::window_blur::BLUR_ADJUSTABLE;
use gpui::{
    AnyElement, Context, Div, Focusable, FontWeight, Hsla, Role, SharedString, Window, div,
    linear_color_stop, linear_gradient, prelude::*, px, rgb,
};

/// ACCENT_COLOR_PRESETS, after the Default swatch.
pub(crate) const ACCENTS: [(u32, &str); 6] = [
    (0x4da3f5, "蓝色"),
    (0x8b5cf6, "紫色"),
    (0xec4899, "粉色"),
    (0xef4444, "红色"),
    (0xf59e0b, "橙色"),
    (0x10b981, "绿色"),
];

const EFFECTS: [(&str, &str); 6] = [
    ("none", "无"),
    ("dither", "抖动"),
    ("ascii", "ASCII"),
    ("halftone", "半色调"),
    ("scanlines", "扫描线"),
    ("gradient-blur", "雾化"),
];
fn effect_description(effect: &str) -> &'static str {
    match effect {
        "dither" => "使用抖动调色板重建图像。",
        "ascii" => "在黑色背景上用彩色字符重建图像。",
        "halftone" => "在黑色背景上用彩色印刷网点重建图像。",
        "scanlines" => "添加明显的水平扫描线纹理。",
        "gradient-blur" => "将图像模糊并渐隐融入下方背景。",
        _ => "显示原始图像。",
    }
}

/// A preset swatch's accent dot: the mock's 34% radial stop inside a 26px
/// swatch, about 10px across.
const SWATCH_DOT: f32 = 10.;

/// The sidebar entries Layout offers as chips, in the sidebar's own order:
/// (id for Shell::change_sidebar_option, label).
const SIDEBAR_CHIPS: [(&str, &str); 5] = [
    ("sidebar-inbox", "拉取请求"),
    ("sidebar-automations", "自动化"),
    ("sidebar-pilots", "Pilots"),
    ("sidebar-board", "看板"),
    ("sidebar-notes", "笔记"),
];

pub(crate) fn parse_hex(text: &str) -> Option<u32> {
    let hex = text.strip_prefix('#')?;
    (hex.len() == 6)
        .then(|| u32::from_str_radix(hex, 16).ok())
        .flatten()
}

/// Preview the palette's neutral tones and accent at a menu icon's 16px.
pub(crate) fn swatch(surface: u32, panel: u32, solid: u32, accent: u32) -> AnyElement {
    div()
        .relative()
        .size_4()
        .overflow_hidden()
        .rounded(px(4.))
        .border_1()
        .border_color(content(0.15))
        .bg(rgb(surface))
        .child(
            div()
                .absolute()
                .top(px(2.))
                .bottom(px(2.))
                .left(px(4.))
                .right(px(-1.))
                .rounded_l(px(2.))
                .border_1()
                .border_color(rgb(solid))
                .bg(rgb(panel)),
        )
        .child(
            div()
                .absolute()
                .top(px(5.))
                .left(px(7.))
                .size(px(5.))
                .rounded_full()
                .bg(rgb(accent)),
        )
        .into_any_element()
}

fn transparent_window_description(platform: bool, light: bool) -> &'static str {
    if !platform {
        "Linux 平台窗口保持不透明。"
    } else if light {
        "浅色模式下窗口保持不透明，深色模式的设置会被保留。"
    } else {
        "透过窗口显示桌面，关闭则保持窗口不透明。"
    }
}

/// The accent's name as the picker labels it.
fn accent_name(accent: Option<&str>) -> &'static str {
    match accent {
        None => "默认",
        Some(hex) => ACCENTS
            .iter()
            .find(|(c, _)| Some(*c) == parse_hex(hex))
            .map_or("自定义", |(_, label)| label),
    }
}

/// The preview's one line: every choice the little window reflects.
#[expect(clippy::fn_params_excessive_bools, reason = "older than the limit")]
pub(in crate::settings) fn appearance_summary(
    p: &Preferences,
    light: bool,
    boxy: bool,
    platform: bool,
    blur: bool,
) -> String {
    let theme = match p.theme.as_str() {
        "light" => "浅色",
        "dark" => "深色",
        _ => "跟随系统",
    };
    let preset = crate::settings::palettes::PALETTES
        .iter()
        .find(|(id, ..)| *id == p.workspace_theme)
        .map_or("自定义", |(_, label, ..)| label);
    let glass = if !platform {
        "不透明窗口".to_owned()
    } else if light {
        "浅色模式下不透明".to_owned()
    } else if !p.inset_glass {
        "毛玻璃关闭".to_owned()
    } else if blur {
        format!(
            "毛玻璃开启，{}% 不透明度，{}px 模糊",
            p.sidebar_opacity, p.sidebar_blur
        )
    } else {
        format!("毛玻璃开启，{}% 不透明度", p.sidebar_opacity)
    };
    format!(
        "{theme} · {preset} 预设 · {} 强调色 · {glass} · {}工作区",
        accent_name(p.accent_color.as_deref()),
        if boxy { "方正" } else { "圆角" },
    )
}

/// A bar of placeholder text in the preview.
fn bar(width: f32, alpha: f32) -> Div {
    div()
        .h(px(7.))
        .w(gpui::relative(width))
        .rounded(px(3.))
        .bg(content(alpha))
}

/// The ring a selected round swatch wears.
fn ringed(d: gpui::Stateful<Div>, selected: bool) -> gpui::Stateful<Div> {
    d.border_2().map(|d| {
        if selected {
            d.border_color(content(1.)).shadow(vec![
                gpui::BoxShadow::new(px(0.), px(0.), content(0.2)).spread_radius(px(2.)),
            ])
        } else {
            d.border_color(gpui::transparent_black())
        }
    })
}

/// A stand-in for each background effect, drawn over the chosen image's
/// colours so the six read apart at a glance.
fn effect_tile(effect: &str, image: Option<&str>) -> Div {
    let deep: Hsla = rgb(0x3b2a5e).into();
    let sea: Hsla = rgb(0x1f3a5c).into();
    let ink = accent_color();
    let tile = div().w(px(84.)).h(px(52.)).rounded(px(10.));
    match effect {
        "none" => match image {
            Some(path) => tile.child(
                crate::image_memory::preview(std::path::PathBuf::from(path))
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover),
            ),
            None => tile.bg(linear_gradient(
                135.,
                linear_color_stop(deep, 0.),
                linear_color_stop(sea, 1.),
            )),
        },
        "dither" => tile
            .bg(sea)
            .flex()
            .flex_wrap()
            .children((0..84).map(move |ix| {
                div()
                    .size(px(4.))
                    .when((ix / 21 + ix) % 2 == 0, |d| d.bg(deep))
            })),
        "ascii" => tile
            .bg(black(1.))
            .p(px(3.))
            .font_family(crate::fonts::monospace())
            .text_size(px(8.))
            .line_height(px(9.))
            .text_color(ink)
            .child("#%*+=-:.#%*+=-:.#%*+=-:.#%*+=-:.#%*+=-:.#%*+="),
        "halftone" => tile
            .bg(black(1.))
            .p(px(2.))
            .flex()
            .flex_wrap()
            .gap(px(2.))
            .children((0..96).map(move |_| div().size(px(3.)).rounded_full().bg(ink))),
        "scanlines" => tile
            .bg(rgb(0x10101a))
            .flex()
            .flex_col()
            .gap(px(2.))
            .children((0..13).map(move |_| div().h(px(2.)).w_full().bg(deep))),
        _ => tile.bg(linear_gradient(
            135.,
            linear_color_stop(deep.opacity(0.6), 0.),
            linear_color_stop(sea.opacity(0.4), 1.),
        )),
    }
}

impl SettingsView {
    #[expect(clippy::too_many_lines, reason = "older than the limit")]
    pub(super) fn appearance_page(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let p = self.prefs.clone();
        let light = p.theme == "light"
            || (p.theme == "system"
                && matches!(
                    cx.window_appearance(),
                    gpui::WindowAppearance::Light | gpui::WindowAppearance::VibrantLight
                ));
        let mut page = vec![self.preview_card(light, cx)];

        let mut theme = vec![self.row(
            Some("theme"),
            true,
            "主题",
            Some("跟随系统外观自动切换。".into()),
            vec![self.segmented(
                "theme",
                "主题",
                &p.theme,
                &[("system", "跟随系统"), ("dark", "深色"), ("light", "浅色")],
                cx,
                |this, v, cx| this.update(cx, |p| p.theme = v.into()),
            )],
        )];
        theme.push(self.row(
            Some("workspace-theme"),
            false,
            "工作区主题",
            Some("选择一个配色预设。".into()),
            vec![self.preset_swatches(light, cx)],
        ));
        #[cfg(target_os = "linux")]
        if cx.compositor_name() == "Wayland" {
            theme.push(self.row(
                Some("wayland-window-decorations"),
                false,
                "Wayland 窗口装饰",
                Some("显示合成器窗口装饰，Gespan 标题栏仍保持可见。".into()),
                vec![self.toggle(
                    "wayland-window-decorations",
                    "Wayland 窗口装饰",
                    p.wayland_window_decorations,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.wayland_window_decorations = on),
                )],
            ));
        }
        let accent_picker = self.accent_picker(cx);
        theme.push(self.row(
            Some("accent-color"),
            false,
            "强调色",
            Some("用于输入框发送按钮和你的消息气泡。".into()),
            vec![accent_picker],
        ));
        page.push(self.group(None, true, "主题", None, None, theme));

        let color = vec![
                self.row(
                    Some("hue"),
                    true,
                    "色相",
                    Some("窗口和主窗格表面的基础色相。".into()),
                    vec![self.slider(SliderKind::Hue, format!("{}°", p.theme_hue), false, cx)],
                ),
                self.row(
                    Some("saturation"),
                    false,
                    "饱和度",
                    Some("色相对界面的着色强度，设为 0 保持中性灰。".into()),
                    vec![self.slider(
                        SliderKind::Saturation,
                        format!("{}%", p.theme_saturation),
                        false,
                        cx,
                    )],
                ),
                self.row(
                    Some("dark-lightness"),
                    false,
                    "深色模式亮度",
                    Some(if light {
                        "仅影响深色模式，你在深色模式下的设置会被保留。".into()
                    } else {
                        "深色主题的基础亮度，数值越低越暗，0 为纯黑。".into()
                    }),
                    vec![self.slider(
                        SliderKind::DarkLightness,
                        format!("{}%", p.theme_dark_lightness),
                        light,
                        cx,
                    )],
                ),
            ];
        page.push(self.group(
            None,
            false,
            "色彩",
            Some("调整窗口和主窗格表面的色调。".into()),
            None,
            color,
        ));

        let opaque = light || !p.inset_glass || !GLASS_PLATFORM;
        let mut translucency = vec![self.row(
            Some("inset-glass"),
            true,
            "透明窗口",
            Some(transparent_window_description(GLASS_PLATFORM, light).into()),
            vec![self.toggle(
                "inset-glass",
                "透明窗口",
                p.inset_glass,
                light || !GLASS_PLATFORM,
                cx,
                |this, on, cx| this.update(cx, |p| p.inset_glass = on),
            )],
        )];
        translucency.push(self.row(
            Some("sidebar-opacity"),
            false,
            "侧边栏不透明度",
            Some("应用于侧边栏及其他毛玻璃窗格。".into()),
            vec![self.slider(
                SliderKind::SidebarOpacity,
                format!("{}%", p.sidebar_opacity),
                opaque,
                cx,
            )],
        ));
        if BLUR_ADJUSTABLE {
            translucency.push(self.row(
                Some("blur"),
                false,
                "模糊半径",
                Some("窗口背后的背景模糊程度。".into()),
                vec![self.slider(
                    SliderKind::Blur,
                    format!("{} px", p.sidebar_blur),
                    opaque,
                    cx,
                )],
            ));
        }
        translucency.push(
                self.row(
                    Some("main-pane-glass"),
                    false,
                    "主窗格毛玻璃",
                    Some("将半透明毛玻璃效果延伸至会话和编辑器背后的主窗格。".into()),
                    vec![self.toggle(
                        "main-pane-glass",
                        "主窗格毛玻璃",
                        p.body_glass,
                        opaque,
                        cx,
                        |this, on, cx| this.update(cx, |p| p.body_glass = on),
                    )],
                ),
        );
        translucency.push(self.backdrop_row(opaque, cx));
        page.push(self.group(
            None,
            false,
            "毛玻璃",
            Some(if light {
                "半透明效果仅在深色模式下可用。".into()
            } else if cfg!(target_os = "linux") && cx.compositor_name() == "Wayland" {
                "控制透过 Gespan 显示桌面的程度，背景模糊取决于你的 Wayland 合成器。".into()
            } else if cfg!(target_os = "linux") && cx.compositor_name() == "X11" {
                "控制透过 Gespan 显示桌面的程度，需要开启窗口合成并在合成器中配置背景模糊。".into()
            } else {
                "控制透过 Gespan 显示桌面的程度，半透明效果仅在深色模式下可用。".into()
            }),
            None,
            translucency,
        ));
        page.push(self.layout_group(cx));
        page.push(self.chat_background_card(cx));
        page.push(self.diff_group(cx));
        page
    }

    /// Backdrop: the desktop behind the glass, or a soft gradient that
    /// looks the same on every desktop. Only a see-through window has one.
    fn backdrop_row(&mut self, opaque: bool, cx: &mut Context<Self>) -> AnyElement {
        let p = self.prefs.clone();
        let gradient = p.backdrop == "gradient";
        let swatches = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .when(opaque, |d| d.opacity(0.4))
            .child(self.segmented(
                "backdrop",
                "背景底图",
                &p.backdrop,
                &[("desktop", "桌面"), ("gradient", "渐变")],
                cx,
                |this, v, cx| this.update(cx, |p| p.backdrop = v.into()),
            ))
            .children(crate::settings::BACKDROPS.map(|(id, name, a, b)| {
                let on = gradient && p.backdrop_gradient == id;
                ringed(
                    div()
                        .id(SharedString::from(format!("backdrop-{id}")))
                        .debug_selector(move || format!("settings-backdrop-{id}"))
                        .role(Role::RadioButton)
                        .aria_label(format!("渐变：{name}"))
                        .aria_selected(on)
                        .tooltip(move |_, cx| {
                            cx.new(|_| crate::conversation::HintTooltip(name)).into()
                        }),
                    on,
                )
                .size(px(22.))
                .rounded_full()
                .cursor_pointer()
                .child(
                    div()
                        .size_full()
                        .rounded_full()
                        .border_1()
                        .border_color(content(0.15))
                        .bg(linear_gradient(
                            135.,
                            linear_color_stop(rgb(a), 0.),
                            linear_color_stop(rgb(b), 1.),
                        )),
                )
                .when(!opaque, |d| {
                    d.on_click(cx.listener(move |this, _, _, cx| {
                        this.update(cx, |p| {
                            p.backdrop = "gradient".into();
                            p.backdrop_gradient = id.into();
                        })
                    }))
                })
            }))
            .into_any_element();
        self.row(
            Some("backdrop"),
            false,
            div()
                .flex()
                .items_center()
                .gap_2()
                .child("背景底图")
                .child(crate::glass::beta("新")),
            Some(if opaque {
                "在深色模式且开启透明窗口时，背景底图会显示在透明窗口后方。".into()
            } else {
                "在毛玻璃后方显示桌面，或使用在所有桌面上保持一致的柔和渐变。".into()
            }),
            vec![swatches],
        )
    }

    /// A small window drawn from the current choices, with the line that
    /// names them and Restore defaults.
    fn preview_card(&mut self, light: bool, cx: &mut Context<Self>) -> AnyElement {
        let p = &self.prefs;
        let boxy = self.ctx.new_layout_boxy;
        let glass_on = GLASS_PLATFORM && !light && p.inset_glass;
        let palette = crate::settings::palettes::palette(&p.workspace_theme, light);
        let mut shell: Hsla = rgb(palette.surface).into();
        shell.a = if glass_on {
            (p.sidebar_opacity as f32 / 100.).clamp(0.2, 1.)
        } else {
            1.
        };
        let mut pane: Hsla = rgb(palette.panel).into();
        pane.a = if glass_on && p.body_glass { 0.55 } else { 1. };
        let picked = p
            .accent_color
            .as_deref()
            .and_then(parse_hex)
            .map(|c| Hsla::from(rgb(c)));
        let summary = appearance_summary(p, light, boxy, GLASS_PLATFORM, BLUR_ADJUSTABLE);
        let desk = div()
            .debug_selector(|| "appearance-preview".into())
            .relative()
            .w(px(340.))
            .h(px(190.))
            .flex_none()
            .overflow_hidden()
            .rounded(px(12.))
            .bg(rgb(0x17151c))
            // The desktop behind the window: a soft violet-to-blue wash.
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(12.))
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(Hsla::from(rgb(0x8f64f6)).opacity(0.55), 0.),
                        linear_color_stop(Hsla::from(rgb(0x459bf7)).opacity(0.4), 1.),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .inset(px(14.))
                    .rounded(px(10.))
                    .bg(shell)
                    .border_1()
                    .border_color(content(0.12))
                    .flex()
                    .when(!boxy, |d| d.p(px(6.)).gap(px(6.)))
                    .child(
                        div()
                            .w(px(70.))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .p(px(4.))
                            .when(boxy, |d| d.pt(px(10.)))
                            .child(bar(0.7, 0.18))
                            .child(bar(1., 0.08))
                            .child(bar(1., 0.08))
                            .child(bar(0.8, 0.08)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .bg(pane)
                            .map(|d| {
                                if boxy {
                                    d.border_l_1().border_color(content(0.1)).rounded_r(px(9.))
                                } else {
                                    d.rounded(px(8.))
                                }
                            })
                            .p(px(10.))
                            .flex()
                            .flex_col()
                            .justify_end()
                            .gap(px(6.))
                            .child(
                                div().flex().justify_end().child(
                                    div()
                                        .w(px(110.))
                                        .h(px(18.))
                                        .rounded(px(9.))
                                        .bg(picked.map_or(content(0.1), |c| c.opacity(0.35))),
                                ),
                            )
                            .child(bar(0.75, 0.14))
                            .child(bar(0.55, 0.1))
                            .child(
                                div()
                                    .h(px(22.))
                                    .rounded(px(7.))
                                    .border_1()
                                    .border_color(content(0.12))
                                    .bg(content(0.04))
                                    .flex()
                                    .justify_end()
                                    .p(px(3.))
                                    .child(
                                        div()
                                            .w(px(16.))
                                            .rounded(px(5.))
                                            .bg(picked.unwrap_or_else(|| content(0.9))),
                                    ),
                            ),
                    ),
            );
        glass::card()
            .p(px(18.))
            .flex()
            .items_center()
            .gap(px(20.))
            .child(desk)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(content(1.))
                            .child("预览"),
                    )
                    .child(
                        div()
                            .debug_selector(|| "appearance-summary".into())
                            .text_size(px(12.))
                            .line_height(px(17.))
                            .text_color(content(0.62))
                            .child(summary),
                    )
                    .child(
                        div().mt(px(4.)).flex().child(
                            glass::button("restore-defaults", "恢复默认", Button::Ghost)
                                .debug_selector(|| "settings-restore-defaults".into())
                                .role(Role::Button)
                                .aria_label("恢复默认")
                                .h(px(30.))
                                .on_click(cx.listener(|this, _, _, cx| this.restore_defaults(cx))),
                        ),
                    ),
            )
            .into_any_element()
    }

    /// Every workspace preset as a split swatch, its surface with its
    /// accent dot, and the chosen preset named beneath.
    fn preset_swatches(&self, light: bool, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.prefs.workspace_theme.clone();
        let name = crate::settings::palettes::PALETTES
            .iter()
            .find(|(id, ..)| *id == selected)
            .map_or("自定义", |(_, label, ..)| label);
        // The chosen preset's name sits left of the swatches, on their line.
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .debug_selector(|| "settings-workspace-theme-name".into())
                    .min_w(px(64.))
                    .text_right()
                    .text_size(px(13.))
                    .text_color(content(1.))
                    .child(name),
            )
            .child(
                div()
                    .id("workspace-theme-presets")
                    .debug_selector(|| "settings-workspace-theme-presets".into())
                    .role(Role::RadioGroup)
                    .aria_label("工作区主题")
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .children(crate::settings::palettes::PALETTES.iter().map(
                        |&(id, label, dark, pale)| {
                            let palette = if light { pale } else { dark };
                            let on = id == selected;
                            ringed(
                                div()
                                    .id(SharedString::from(format!("workspace-theme-{id}")))
                                    .debug_selector(move || {
                                        format!("settings-workspace-theme-{id}")
                                    })
                                    .role(Role::RadioButton)
                                    .aria_label(label)
                                    .aria_selected(on)
                                    .tooltip(move |_, cx| {
                                        cx.new(|_| crate::conversation::HintTooltip(label)).into()
                                    }),
                                on,
                            )
                            .size(px(26.))
                            .rounded_full()
                            .cursor_pointer()
                            .child(
                                // The preset's surface, its accent a
                                // centred dot.
                                div()
                                    .size_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .bg(rgb(palette.surface))
                                    .border_1()
                                    .border_color(content(0.15))
                                    .child(
                                        div()
                                            .debug_selector(move || {
                                                format!("settings-workspace-theme-dot-{id}")
                                            })
                                            .size(px(SWATCH_DOT))
                                            .rounded_full()
                                            .bg(rgb(palette.accent)),
                                    ),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.update(cx, |p| p.apply_workspace_theme(id.to_owned()))
                                },
                            ))
                        },
                    )),
            )
            .into_any_element()
    }

    /// Workspace style as pictures, Interface scale, Tab animations, the
    /// sidebar's entries as chips and Compact view.
    #[expect(clippy::too_many_lines, reason = "older than the limit")]
    fn layout_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.prefs.clone();
        let boxy = self.ctx.new_layout_boxy;
        let styles = div()
            .id("segmented-new-layout-style")
            .debug_selector(|| "settings-segmented-new-layout-style".into())
            .role(Role::RadioGroup)
            .aria_label("工作区样式")
            .flex()
            .gap(px(14.))
            .children(
                [("rounded", "圆角"), ("boxy", "方正")].map(|(value, label)| {
                    let on = (value == "boxy") == boxy;
                    let frame: Hsla = content(0.06);
                    let preview = div()
                        .w(px(112.))
                        .h(px(72.))
                        .rounded(px(10.))
                        .bg(black(if is_light() { 0.08 } else { 0.4 }))
                        .map(|d| {
                            if value == "boxy" {
                                d.pl(px(20.)).child(
                                    div()
                                        .size_full()
                                        .bg(frame)
                                        .border_l_1()
                                        .border_color(content(0.1)),
                                )
                            } else {
                                d.p(px(6.)).pl(px(26.)).child(
                                    div()
                                        .size_full()
                                        .rounded(px(6.))
                                        .bg(frame)
                                        .border_1()
                                        .border_color(content(0.1)),
                                )
                            }
                        });
                    picture_option(
                        SharedString::from(format!("segmented-new-layout-style-{value}")),
                        preview,
                        label,
                        on,
                    )
                    .debug_selector(move || format!("settings-new-layout-style-{value}"))
                    .role(Role::RadioButton)
                    .aria_label(label)
                    .aria_selected(on)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.emit(SettingsEvent::NewLayoutBoxy(value == "boxy"))
                    }))
                }),
            )
            .into_any_element();
        let v = self.ctx.sidebar;
        let chip_on = |id: &str| match id {
            "sidebar-inbox" => v.inbox,
            "sidebar-automations" => v.automations,
            "sidebar-pilots" => p.pilots,
            "sidebar-board" => p.board,
            _ => p.notes,
        };
        let chips = div()
            .flex()
            .flex_wrap()
            .justify_end()
            .gap(px(6.))
            .max_w(px(360.))
            .children(SIDEBAR_CHIPS.map(|(id, label)| {
                let on = chip_on(id);
                let flash = self.flashing(Some(id));
                div().relative().child(self.reveal_probe(id)).child(
                    glass::chip(SharedString::from(format!("toggle-{id}")), label, on)
                        .debug_selector(move || format!("settings-toggle-{id}"))
                        .role(Role::Switch)
                        .aria_label(label)
                        .aria_toggled(if on {
                            gpui::Toggled::True
                        } else {
                            gpui::Toggled::False
                        })
                        .when(flash, |d| d.border_color(accent_color()))
                        .on_click(cx.listener(move |_, _, _, cx| {
                            cx.emit(SettingsEvent::SidebarOption(id))
                        })),
                )
            }))
            .into_any_element();
        let rows = vec![
            self.row_parts(
                Some("new-layout-style"),
                true,
                "工作区样式",
                Some(self.description(if cfg!(target_os = "macos") {
                    "选择圆角卡片或全高方正工作区样式，按 ⌘⌥L 可快速切换。"
                } else {
                    "选择圆角卡片或全高方正工作区样式，按 Ctrl+Alt+L 可快速切换。"
                })),
                vec![styles],
                true,
            ),
            self.row(
                Some("interface-scale"),
                false,
                "界面缩放",
                Some("缩放整个应用界面，也可使用 Ctrl+=、Ctrl+- 和 Ctrl+0（macOS 上为 Cmd）。".into()),
                vec![self.slider(
                    SliderKind::InterfaceScale,
                    format!("{}%", self.shown_ui_scale()),
                    false,
                    cx,
                )],
            ),
            self.row(
                Some("tab-animations"),
                false,
                "标签页动画",
                Some("在打开和关闭标签页时播放过渡动画。".into()),
                vec![self.toggle(
                    "tab-animations",
                    "标签页动画",
                    p.tab_animations,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.tab_animations = on),
                )],
            ),
            self.row_parts(
                None,
                false,
                "侧边栏",
                Some(self.description("选择侧边栏中显示的入口。")),
                vec![chips],
                true,
            ),
            self.row(
                Some("sidebar-group-by"),
                false,
                "会话分组方式",
                Some("按运行所在的工作树或自定义文件夹对侧边栏会话进行分组。".into()),
                vec![self.segmented(
                    "sidebar-group-by",
                    "会话分组方式",
                    &p.sidebar_group_by,
                    &[("worktree", "工作树"), ("folders", "我的文件夹")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.sidebar_group_by = v.into()),
                )],
            ),
        ];
        self.group(None, false, "布局", None, None, rows)
    }

    /// Diff colors, with a two-line diff in the chosen palette.
    fn diff_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let line = |add: bool, text: &'static str| {
            div()
                .px(px(8.))
                .bg(diff_background(add, false))
                .text_color(diff_foreground(add))
                .whitespace_nowrap()
                .child(text)
        };
        let preview = div()
            .debug_selector(|| "settings-diff-preview".into())
            .w(px(220.))
            .overflow_hidden()
            .rounded(px(8.))
            .border_1()
            .border_color(glass::edge())
            .font_family(crate::fonts::monospace())
            .text_size(px(11.))
            .line_height(px(17.))
            .child(line(false, "− const pinned = run.version"))
            .child(line(true, "+ const pinned = run.pinnedVersion"))
            .into_any_element();
        let row = self.row(
            Some("diff-colors"),
            true,
            "Diff 配色",
            Some("色盲友好和高对比度模式使用蓝色和橙色标识变更。".into()),
            vec![
                preview,
                self.segmented(
                    "diff-colors",
                    "Diff 配色",
                    &self.prefs.diff_palette.clone(),
                    &[
                        ("default", "默认"),
                        ("colorblind", "色盲友好"),
                        ("high-contrast", "高对比度"),
                    ],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.diff_palette = v.into()),
                ),
            ],
        );
        self.group(None, false, "Diff 配色", None, None, vec![row])
    }

    /// AccentColorPicker: Default plus six presets and a custom color.
    #[expect(clippy::too_many_lines, reason = "older than the limit")]
    fn accent_picker(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let value = self.prefs.accent_color.clone();
        let preset = match &value {
            None => Some(0),
            Some(hex) => ACCENTS
                .iter()
                .position(|(c, _)| Some(*c) == parse_hex(hex))
                .map(|ix| ix + 1),
        };
        let custom = preset
            .is_none()
            .then(|| value.as_deref().and_then(parse_hex))
            .flatten();
        let weak = cx.weak_entity();
        // Default keeps the theme's neutral ink: half ink, half page.
        let default_fill = linear_gradient(
            135.,
            linear_color_stop(content(1.), 0.5),
            linear_color_stop(background_base(), 0.5),
        );
        let colors: Vec<(gpui::Background, &'static str, Option<String>)> =
            std::iter::once((default_fill, "默认", None))
                .chain(ACCENTS.iter().map(|&(c, label)| {
                    (
                        gpui::Background::from(Hsla::from(rgb(c))),
                        label,
                        Some(format!("#{c:06x}")),
                    )
                }))
                .collect();
        div()
            .relative()
            .child(self.accent_anchor.probe())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .children(
                        colors
                            .into_iter()
                            .enumerate()
                            .map(|(ix, (fill, label, hex))| {
                                let on = preset == Some(ix);
                                ringed(
                                    div()
                                        .id(("accent-color", ix))
                                        .debug_selector(move || format!("accent-color-{ix}"))
                                        .role(Role::Button)
                                        .aria_label(label)
                                        .aria_selected(on),
                                    on,
                                )
                                .size(px(26.))
                                .rounded_full()
                                .cursor_pointer()
                                .child(
                                    div()
                                        .size_full()
                                        .rounded_full()
                                        .border_1()
                                        .border_color(content(0.15))
                                        .bg(fill),
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.accent_custom_open = false;
                                        let hex = hex.clone();
                                        this.update(cx, |p| p.accent_color = hex);
                                    },
                                ))
                            }),
                    )
                    .child(
                        ringed(
                            div()
                                .id("accent-custom")
                                .role(Role::Button)
                                .aria_label("自定义颜色")
                                .aria_expanded(self.accent_custom_open),
                            custom.is_some() || self.accent_custom_open,
                        )
                        .size(px(26.))
                        .rounded_full()
                        .cursor_pointer()
                        .child(
                            div()
                                .size_full()
                                .rounded_full()
                                .overflow_hidden()
                                .border_1()
                                .border_color(content(0.15))
                                .map(|d| match custom {
                                    Some(c) => d.bg(rgb(c)),
                                    None => d.bg(linear_gradient(
                                        135.,
                                        linear_color_stop(rgb(0xff4d4d), 0.),
                                        linear_color_stop(rgb(0x4d6bff), 1.),
                                    )),
                                }),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.accent_custom_open = !this.accent_custom_open;
                            if this.accent_custom_open {
                                let text = this
                                    .prefs
                                    .accent_color
                                    .clone()
                                    .unwrap_or_else(|| "#4da3f5".into());
                                this.accent_custom.update(cx, |i, cx| {
                                    i.set_text(text, cx);
                                    i.select_range(0..i.content.len(), cx);
                                });
                                window.focus(&this.accent_custom.focus_handle(cx), cx);
                            }
                            cx.notify();
                        })),
                    ),
            )
            .when(self.accent_custom_open, |d| {
                d.child(
                    popover(
                        "accent-custom-popover",
                        Anchor::Slot(self.accent_anchor.clone()),
                    )
                    .side(Side::Bottom)
                    .align(Align::End)
                    .width(248.)
                    .padding(8.)
                    .on_dismiss(move |_, cx| {
                        let _ = weak.update(cx, |this, cx| {
                            this.accent_custom_open = false;
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .h(px(30.))
                            .px_2()
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded_md()
                            .border_1()
                            .border_color(content(0.1))
                            .child(
                                div()
                                    .size(px(14.))
                                    .flex_shrink_0()
                                    .rounded_full()
                                    .bg(rgb(custom.unwrap_or(0x4da3f5))),
                            )
                            .child(div().flex_1().min_w_0().child(self.accent_custom.clone())),
                    ),
                )
            })
            .into_any_element()
    }

    /// ChatBackgroundCard: the global image behind every chat pane.
    #[expect(clippy::too_many_lines, reason = "older than the limit")]
    fn chat_background_card(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.prefs.clone();
        let image = p
            .chat_background
            .clone()
            .filter(|path| std::path::Path::new(path).is_file());
        let empty = p.chat_background_empty;
        let session = p.chat_background_session;
        let thumb = div()
            .debug_selector(|| "settings-chat-background-thumb".into())
            .w(px(56.))
            .h(px(36.))
            .flex_none()
            .overflow_hidden()
            .rounded(px(7.))
            .border_1()
            .border_color(content(0.12))
            .map(|d| match &image {
                Some(path) => d.child(
                    crate::image_memory::preview(std::path::PathBuf::from(path))
                        .size_full()
                        .object_fit(gpui::ObjectFit::Cover)
                        .opacity(empty.max(20) as f32 / 100.),
                ),
                None => d
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(content(0.04))
                    .child(icon("image-add", 16.).text_color(content(0.4))),
            });
        let actions: Vec<AnyElement> = match image {
            Some(_) => vec![
                glass::button("change-chat-background", "更换", Button::Glass)
                    .role(Role::Button)
                    .aria_label("更换")
                    .h(px(30.))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsEvent::ChooseBackground)))
                    .into_any_element(),
                glass::button("remove-chat-background", "移除", Button::Ghost)
                    .debug_selector(|| "settings-remove-chat-background".into())
                    .role(Role::Button)
                    .aria_label("移除")
                    .h(px(30.))
                    .on_click(
                        cx.listener(|this, _, _, cx| this.update(cx, |p| p.chat_background = None)),
                    )
                    .into_any_element(),
            ],
            None => vec![
                glass::button("choose-chat-background", "选择图片", Button::Glass)
                    .role(Role::Button)
                    .aria_label("选择图片")
                    .h(px(30.))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsEvent::ChooseBackground)))
                    .into_any_element(),
            ],
        };
        let mut rows =
            vec![
                self.row(
                    None,
                    true,
                    "图片",
                    Some(match &image {
                        Some(_) => format!(
                            "淡显在对话背景后方。空对话预览不透明度为 {empty}%。"
                        )
                        .into(),
                        None => "淡显在对话背景后方。".into(),
                    }),
                    vec![
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(thumb)
                            .children(actions)
                            .into_any_element(),
                    ],
                ),
            ];
        // Every control shows, image or not: they set how a background
        // looks once there is one.
        {
            let path = image.as_deref();
            let tiles = div()
                .id("segmented-background-effect")
                .debug_selector(|| "settings-segmented-background-effect".into())
                .role(Role::RadioGroup)
                .aria_label("背景效果")
                .grid()
                .grid_cols(3)
                .gap(px(10.))
                .children(EFFECTS.iter().map(|&(option, label)| {
                    let on = p.chat_background_effect == option;
                    picture_option(
                        SharedString::from(format!("segmented-background-effect-{option}")),
                        effect_tile(option, path),
                        label,
                        on,
                    )
                    .debug_selector(move || format!("settings-background-effect-{option}"))
                    .role(Role::RadioButton)
                    .aria_label(label)
                    .aria_selected(on)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.update(cx, |p| p.chat_background_effect = option.into())
                    }))
                }))
                .into_any_element();
            rows.push(self.row_parts(
                None,
                false,
                "背景效果",
                Some(self.description(effect_description(&p.chat_background_effect))),
                vec![tiles],
                true,
            ));
            rows.push(self.row(
                None,
                false,
                "显示范围",
                Some("仅在空白会话中显示，或在所有对话中显示。".into()),
                vec![self.segmented(
                    "background-scope",
                    "背景显示范围",
                    &p.chat_background_scope,
                    &[("empty", "仅空白会话"), ("all", "所有会话")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.chat_background_scope = v.into()),
                )],
            ));
            rows.push(self.row(
                None,
                false,
                "空白对话可见度",
                Some("对话尚无消息时的背景显示强度。".into()),
                vec![self.slider(SliderKind::BackgroundEmpty, format!("{empty}%"), false, cx)],
            ));
            rows.push(self.row(
                None,
                false,
                "会话可见度",
                Some("对话已有消息时的背景显示强度。".into()),
                vec![self.slider(
                    SliderKind::BackgroundSession,
                    format!("{session}%"),
                    false,
                    cx,
                )],
            ));
        }
        self.group(
            Some("chat-background"),
            false,
            "对话背景",
            Some("显示在对话窗格背后的图片，仅保存在本机。".into()),
            None,
            rows,
        )
    }
}
