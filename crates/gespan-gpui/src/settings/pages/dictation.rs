//! The speech model, custom words and the shortcut.
use crate::{
    conversation::dictation::{model_spec, speech},
    input::{self, Input},
    settings::{
        Section, SettingsView,
        widgets::{glass_secondary, red},
    },
    theme::*,
};
use gespan_models::{DownloadError, ModelSpec, ModelStatus, Progress};
use gpui::{
    AnyElement, Context, Entity, FontWeight, Role, SharedString, Subscription, Task, div,
    prelude::*, px, relative,
};

const ATTRIBUTION: &str = "语音识别采用 NVIDIA Parakeet TDT 0.6B（CC-BY-4.0），基于 sherpa-onnx（Apache-2.0）运行。";
const ALREADY_DOWNLOADING: &str = "语音模型正在下载中。";

#[derive(Default)]
pub(in crate::settings) struct DictationState {
    words: Option<Entity<Input>>,
    error: Option<String>,
    _subscriptions: Vec<Subscription>,
    _tasks: Vec<Task<()>>,
}

fn size_label(bytes: u64) -> String {
    format!("{} MB", (bytes as f64 / 1_000_000.).round() as u64)
}

fn percent_of(downloaded: u64, total: u64) -> u64 {
    (downloaded * 100).checked_div(total).unwrap_or(0)
}

/// The status line under a model's name.
pub(in crate::settings) fn status_label(
    spec: &ModelSpec,
    status: ModelStatus,
    running: Option<Progress>,
) -> String {
    let state = match (running, status) {
        (Some(p), _) => format!("下载中… {}%", percent_of(p.downloaded, p.total)),
        (None, ModelStatus::Ready) => "已下载".into(),
        (None, ModelStatus::Partial { downloaded, .. }) => format!(
            "已部分下载（{}%）",
            percent_of(downloaded, spec.total_size())
        ),
        (None, ModelStatus::Missing) => "未下载".into(),
    };
    format!("{} · {state}", size_label(spec.total_size()))
}

impl SettingsView {
    /// Reads the models' status and keeps the page current while it shows.
    pub(in crate::settings) fn watch_dictation(&mut self, cx: &mut Context<Self>) {
        if self.section != Section::Dictation {
            self.dictation = DictationState::default();
            return;
        }
        let hub = speech(cx);
        hub.update(cx, |hub, cx| hub.refresh_models(cx));
        let words = cx.new(|cx| {
            let mut input = Input::multiline_field("自定义词汇", "useInboxUnseen\nrusqlite", cx);
            input.set_text(self.prefs.dictation_words.clone(), cx);
            input
        });
        self.dictation = DictationState {
            _subscriptions: vec![
                cx.observe(&hub, |_, _, cx| cx.notify()),
                cx.subscribe(&words, |this, input, _: &input::Changed, cx| {
                    let text = input.read(cx).content.to_string();
                    if this.prefs.dictation_words != text {
                        this.update(cx, |p| p.dictation_words = text);
                    }
                }),
            ],
            words: Some(words),
            ..Default::default()
        };
    }

    fn download_model(&mut self, spec: &'static ModelSpec, cx: &mut Context<Self>) {
        self.dictation.error = None;
        let Some(task) = speech(cx).update(cx, |hub, cx| hub.download(spec, cx)) else {
            self.dictation.error = Some(ALREADY_DOWNLOADING.into());
            cx.notify();
            return;
        };
        self.dictation._tasks.push(cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) | Err(DownloadError::Cancelled) => {}
                    Err(error) => this.dictation.error = Some(error.to_string()),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn delete_model(
        &mut self,
        spec: &'static ModelSpec,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            "删除语音模型",
            Some(&format!(
                "确定删除 {} 语音模型吗？之后可随时重新下载。",
                spec.label
            )),
            &["删除", "取消"],
            cx,
        );
        self.dictation._tasks.push(cx.spawn(async move |this, cx| {
            if !matches!(answer.await, Ok(0)) {
                return;
            }
            let Ok(deleted) = this.update(cx, |this, cx| {
                this.dictation.error = None;
                speech(cx).update(cx, |hub, cx| hub.delete(spec, cx))
            }) else {
                return;
            };
            let result = deleted.await;
            let _ = this.update(cx, |this, cx| {
                this.dictation.error = result.err();
                cx.notify();
            });
        }));
    }

    #[expect(clippy::too_many_lines, reason = "older than the limit")]
    pub(super) fn dictation_page(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let hub = speech(cx);
        let chosen = model_spec(&self.prefs.dictation_model).id;
        let hub_state = hub.read(cx);
        let models: Option<Vec<(&'static ModelSpec, ModelStatus, Option<Progress>)>> =
            hub_state.models().map(|models| {
                models
                    .iter()
                    .map(|&(spec, status)| (spec, status, hub_state.progress(spec.id)))
                    .collect()
            });
        let mut rows = Vec::new();
        match models {
            None => rows.push(super::super::widgets::note("加载中…")),
            Some(models) => {
                for (ix, (spec, status, running)) in models.into_iter().enumerate() {
                    let selected = chosen == spec.id;
                    let label = div()
                        .id(SharedString::from(format!("dictation-model-{}", spec.id)))
                        .debug_selector(move || format!("dictation-model-{}", spec.id))
                        .role(Role::RadioButton)
                        .aria_label(spec.label)
                        .aria_selected(selected)
                        .flex()
                        .items_center()
                        .gap_3()
                        .cursor_pointer()
                        .child(
                            div()
                                .size(px(14.))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .border_1()
                                .border_color(if selected {
                                    accent_color()
                                } else {
                                    content(0.25)
                                })
                                .when(selected, |d| {
                                    d.child(div().size(px(6.)).rounded_full().bg(accent_color()))
                                }),
                        )
                        // The name, its pill and its state stacked beside the
                        // radio, which centres on them.
                        .child({
                            let line = div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().min_w_0().child(spec.label));
                            let line = with_pill(line, spec.id, status, running.is_some());
                            div()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(line)
                                .child(self.description(status_label(spec, status, running)))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.prefs.dictation_model != spec.id {
                                this.update(cx, |p| p.dictation_model = spec.id.into());
                            }
                        }));
                    let controls = match (running, status) {
                        (Some(progress), _) => vec![
                            div()
                                .h_1()
                                .w_20()
                                .overflow_hidden()
                                .rounded_full()
                                .bg(content(0.1))
                                .child(div().h_full().rounded_full().bg(accent_color()).w(
                                    relative(
                                        percent_of(progress.downloaded, progress.total) as f32
                                            / 100.,
                                    ),
                                ))
                                .into_any_element(),
                            glass_secondary(
                                SharedString::from(format!("dictation-cancel-{}", spec.id)),
                                "取消",
                                false,
                                false,
                            )
                            .child("取消")
                            .on_click(cx.listener(move |_, _, _, cx| {
                                speech(cx).read(cx).cancel_download(spec.id)
                            }))
                            .into_any_element(),
                        ],
                        (None, ModelStatus::Ready) => vec![
                            glass_secondary(
                                SharedString::from(format!("dictation-delete-{}", spec.id)),
                                "删除",
                                false,
                                false,
                            )
                            .child("删除")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.delete_model(spec, window, cx)
                            }))
                            .into_any_element(),
                        ],
                        (None, status) => {
                            let text = if matches!(status, ModelStatus::Partial { .. }) {
                                "继续下载"
                            } else {
                                "下载"
                            };
                            vec![
                                crate::glass::button(
                                    SharedString::from(format!("dictation-download-{}", spec.id)),
                                    text,
                                    crate::glass::Button::Glass,
                                )
                                .debug_selector(move || format!("dictation-download-{}", spec.id))
                                .role(Role::Button)
                                .aria_label(text)
                                .h(px(28.))
                                .on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.download_model(spec, cx)
                                    }),
                                )
                                .into_any_element(),
                            ]
                        }
                    };
                    rows.push(self.row_parts(None, ix == 0, label, None, controls, false));
                }
            }
        }
        let error = self.dictation.error.clone();
        let model_group = div()
            .debug_selector(|| "dictation-model-group".into())
            .flex()
            .flex_col()
            .child(self.group(
                Some("dictation-model"),
                true,
                "语音模型",
                Some("仅需下载一次到本机，语音识别完全在本地运行。".into()),
                None,
                rows,
            ))
            .when_some(error, |d, error| {
                d.child(
                    div()
                        .id("dictation-settings-error")
                        .role(Role::Alert)
                        .mt_2()
                        .text_size(px(12.))
                        .text_color(red(1.))
                        .child(error),
                )
            })
            .into_any_element();
        let words = self.dictation.words.clone().map(|words| {
            div()
                .p(px(12.))
                .child(
                    div()
                        .debug_selector(|| "dictation-words-field".into())
                        .px(px(10.))
                        .py(px(8.))
                        .rounded(px(10.))
                        .bg(if is_light() { white(0.7) } else { black(0.35) })
                        .border_1()
                        .border_color(crate::glass::edge())
                        .font_family(crate::fonts::monospace())
                        .text_size(px(12.))
                        .child(words),
                )
                .into_any_element()
        });
        // Keybindings owns the shortcut; this page starts with the model.
        vec![
            model_group,
            self.group(
                Some("dictation-words"),
                false,
                "自定义词汇",
                Some("每行一个。填写希望按指定拼写识别的名称和标识符，将与 Gespan 从项目中自动识别的词汇一起生效。".into()),
                None,
                words.into_iter().collect(),
            ),
            div()
                .px(px(4.))
                .text_size(px(11.))
                .line_height(px(17.875))
                .text_color(content(0.45))
                .font_weight(FontWeight::NORMAL)
                .child(ATTRIBUTION)
                .into_any_element(),
        ]
    }
}

/// A model's pill: only for what is true now, on this device or coming down.
fn with_pill(line: gpui::Div, id: &'static str, status: ModelStatus, running: bool) -> gpui::Div {
    if running {
        line.child(crate::glass::status(
            "下载中",
            crate::glass::Tone::Running,
        ))
    } else if matches!(status, ModelStatus::Ready) {
        line.child(
            crate::glass::status("就绪", crate::glass::Tone::Ok)
                .debug_selector(move || format!("dictation-ready-{id}")),
        )
    } else {
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gespan_speech::catalog::{PARAKEET_V2_EN, PARAKEET_V3_MULTI};

    #[test]
    fn model_rows_read_like_the_desktop_app() {
        assert_eq!(
            status_label(&PARAKEET_V2_EN, ModelStatus::Ready, None),
            "661 MB · Downloaded"
        );
        assert_eq!(
            status_label(&PARAKEET_V3_MULTI, ModelStatus::Missing, None),
            "670 MB · Not downloaded"
        );
        let half = PARAKEET_V2_EN.total_size() / 2;
        assert_eq!(
            status_label(
                &PARAKEET_V2_EN,
                ModelStatus::Partial {
                    downloaded: half,
                    total: PARAKEET_V2_EN.total_size()
                },
                None
            ),
            "661 MB · Partly downloaded (49%)"
        );
        // A running download wins over the stored status, and an unknown
        // total reads 0% rather than dividing by zero.
        let running = Progress {
            downloaded: 5,
            total: 0,
        };
        assert_eq!(
            status_label(&PARAKEET_V2_EN, ModelStatus::Missing, Some(running)),
            "661 MB · Downloading… 0%"
        );
    }
}
