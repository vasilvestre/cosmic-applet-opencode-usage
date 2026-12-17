// SPDX-License-Identifier: GPL-3.0-only
#![allow(
    clippy::cast_possible_truncation,
    reason = "Popup bounds fit in i32 and quota percent fits in f32"
)]

use cosmic::Element;
use cosmic::app::{Core, Task};
use cosmic::iced::{Rectangle, window::Id};
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::theme::ProgressBar;
use cosmic::widget::{button, divider, horizontal_space, progress_bar, text};
use serde::Deserialize;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const REFRESH_SECONDS: u64 = 60;

#[derive(Debug, Clone, Deserialize)]
struct LimitsResponse {
    data: LimitsData,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LimitsData {
    workspace: Workspace,
    go: GoUsage,
}

#[derive(Debug, Clone, Deserialize)]
struct Workspace {
    name: String,
    #[serde(rename = "usageURL", default)]
    usage_url: String,
}

#[derive(Debug, Clone, Deserialize)]
struct GoUsage {
    rolling: Window,
    weekly: Window,
    monthly: Window,
}

#[derive(Debug, Clone, Deserialize)]
struct Window {
    percent: f64,
    #[serde(default)]
    limited: bool,
    #[serde(rename = "resetsAt")]
    resets_at: Option<i64>,
}

pub struct AppModel {
    core: Core,
    popup: Option<Id>,
    data: Option<LimitsData>,
    error: Option<String>,
    updated_at: Option<SystemTime>,
}

#[derive(Clone, Debug)]
pub enum Message {
    Surface(cosmic::surface::Action),
    PopupClosed(Id),
    Refresh,
    DataReceived(Result<LimitsData, String>),
    OpenUrl(String),
}

async fn fetch_limits() -> Result<LimitsData, String> {
    let output = tokio::process::Command::new("opencode")
        .args(["api", "GET", "/api/experimental/usage/limits"])
        .output()
        .await
        .map_err(|e| format!("opencode: {e}"))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "opencode api failed".to_string()
        } else {
            err
        });
    }

    let response: LimitsResponse =
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    Ok(response.data)
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

fn format_reset(resets_at: Option<i64>) -> String {
    let Some(at) = resets_at else {
        return String::new();
    };
    let left = at - now_ms();
    if left <= 0 {
        return "resets now".to_string();
    }
    let minutes = left / 60_000;
    let days = minutes / (24 * 60);
    let hours = (minutes % (24 * 60)) / 60;
    let mins = minutes % 60;
    if days > 0 {
        format!("resets in {days}d {hours}h")
    } else if hours > 0 {
        format!("resets in {hours}h {mins}m")
    } else {
        format!("resets in {mins}m")
    }
}

fn format_clock(time: SystemTime) -> String {
    let Ok(d) = time.duration_since(UNIX_EPOCH) else {
        return String::new();
    };
    let secs = d.as_secs();
    format!("{:02}:{:02}", (secs / 3600) % 24, (secs / 60) % 60)
}

fn bar_class(window: &Window) -> ProgressBar {
    if window.limited || window.percent >= 90.0 {
        ProgressBar::Danger
    } else if window.percent >= 70.0 {
        ProgressBar::Primary
    } else {
        ProgressBar::Success
    }
}

fn window_section<'a>(
    label: &'a str,
    window: &'a Window,
    contents: cosmic::widget::Column<'a, Message>,
) -> cosmic::widget::Column<'a, Message> {
    let percent = window.percent.clamp(0.0, 100.0) as f32;
    let value = if window.limited {
        "limited".to_string()
    } else {
        format!("{:.0}%", window.percent)
    };
    contents
        .push(
            cosmic::widget::row()
                .push(text::body(label))
                .push(horizontal_space())
                .push(text::monotext(value)),
        )
        .push(progress_bar(0.0..=100.0, percent).class(bar_class(window)))
        .push(text::caption(format_reset(window.resets_at)))
}

fn popup_view(state: &AppModel) -> Element<'_, cosmic::Action<Message>> {
    let content = match (&state.data, &state.error) {
        (Some(data), _) => {
            let header = cosmic::widget::row()
                .spacing(8)
                .align_y(cosmic::iced::Alignment::Center)
                .push(
                    cosmic::widget::icon::from_svg_bytes(include_bytes!(
                        "../res/opencode-go-badge.svg"
                    ))
                    .icon()
                    .size(24),
                )
                .push(
                    cosmic::widget::column()
                        .push(text::caption_heading("OPENCODE GO"))
                        .push(text::title2(&data.workspace.name)),
                );
            let mut col = cosmic::widget::column()
                .padding([8, 12])
                .spacing(8)
                .push(header);

            col = window_section("5 hours", &data.go.rolling, col);
            col = window_section("Week", &data.go.weekly, col);
            col = window_section("Month", &data.go.monthly, col);

            col = col.push(divider::horizontal::default()).push(text::caption(
                match state.updated_at {
                    Some(t) => format!("Updated {}", format_clock(t)),
                    None => "Updated".to_string(),
                },
            ));

            if !data.workspace.usage_url.is_empty() {
                col = col.push(
                    button::standard("Open usage page")
                        .on_press(Message::OpenUrl(data.workspace.usage_url.clone())),
                );
            }
            col
        }
        (None, Some(err)) => cosmic::widget::column()
            .padding([8, 12])
            .spacing(8)
            .push(text::caption_heading("OPENCODE GO"))
            .push(text::body("Usage unavailable"))
            .push(text::caption(err.clone())),
        (None, None) => cosmic::widget::column()
            .padding([8, 12])
            .push(text::body("Loading usage...")),
    };

    Element::from(state.core.applet.popup_container(content)).map(cosmic::Action::App)
}

fn panel_label(data: Option<&LimitsData>) -> String {
    let Some(data) = data else {
        return "Go ?".to_string();
    };
    let windows = [
        ("5h", &data.go.rolling),
        ("7d", &data.go.weekly),
        ("30d", &data.go.monthly),
    ];
    let parts: Vec<String> = windows
        .iter()
        .map(|(name, window)| {
            if window.limited {
                format!("{name} limit")
            } else {
                format!("{name} {:.0}%", window.percent)
            }
        })
        .collect();
    parts.join(" · ")
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "com.vasilvestre.CosmicAppletOpencodeUsage";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: ()) -> (Self, Task<Message>) {
        let app = AppModel {
            core,
            popup: None,
            data: None,
            error: None,
            updated_at: None,
        };
        let task = cosmic::task::future(async { Message::DataReceived(fetch_limits().await) });
        (app, task)
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn subscription(&self) -> cosmic::iced::Subscription<Message> {
        cosmic::iced::time::every(Duration::from_secs(REFRESH_SECONDS)).map(|_| Message::Refresh)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Surface(action) => {
                if let cosmic::surface::Action::DestroyPopup(id) = &action
                    && self.popup.as_ref() == Some(id)
                {
                    self.popup = None;
                }
                return cosmic::task::message(cosmic::Action::Cosmic(
                    cosmic::app::Action::Surface(action),
                ));
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
            Message::Refresh => {
                return cosmic::task::future(async { Message::DataReceived(fetch_limits().await) });
            }
            Message::DataReceived(result) => match result {
                Ok(data) => {
                    self.data = Some(data);
                    self.error = None;
                    self.updated_at = Some(SystemTime::now());
                }
                Err(err) => {
                    self.error = Some(err);
                }
            },
            Message::OpenUrl(url) => {
                let _ = tokio::process::Command::new("xdg-open").arg(url).spawn();
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let have_popup = self.popup;
        let label = panel_label(self.data.as_ref());
        let (major, minor) = self.core.applet.suggested_padding(true);
        let (hpad, vpad) = if self.core.applet.is_horizontal() {
            (major, minor)
        } else {
            (minor, major)
        };
        let content = cosmic::widget::row()
            .spacing(6)
            .align_y(cosmic::iced::Alignment::Center)
            .push(
                cosmic::widget::icon::from_svg_bytes(include_bytes!(
                    "../res/opencode-go-badge.svg"
                ))
                .icon()
                .size(self.core.applet.suggested_size(true).1),
            )
            .push(self.core.applet.text(label));

        self.core
            .applet
            .autosize_window(
                button::custom(content)
                    .padding([vpad, hpad])
                    .class(cosmic::theme::Button::AppletIcon)
                    .on_press_down_with_rectange(move |offset, bounds| {
                        if let Some(id) = have_popup {
                            Message::Surface(destroy_popup(id))
                        } else {
                            Message::Surface(app_popup::<AppModel>(
                                move |state: &mut AppModel| {
                                    let new_id = Id::unique();
                                    state.popup = Some(new_id);
                                    let mut popup_settings = state.core.applet.get_popup_settings(
                                        state.core.main_window_id().unwrap(),
                                        new_id,
                                        None,
                                        None,
                                        None,
                                    );
                                    popup_settings.positioner.anchor_rect = Rectangle {
                                        x: (bounds.x - offset.x) as i32,
                                        y: (bounds.y - offset.y) as i32,
                                        width: bounds.width as i32,
                                        height: bounds.height as i32,
                                    };
                                    popup_settings
                                },
                                Some(Box::new(popup_view)),
                            ))
                        }
                    }),
            )
            .into()
    }

    fn style(&self) -> Option<cosmic::iced_runtime::Appearance> {
        Some(cosmic::applet::style())
    }
}
