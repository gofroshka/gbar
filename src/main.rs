use std::time::Duration;

use chrono::Local;
use iced::{
    Element, Font, Subscription, Task, Theme, color,
    theme::Palette,
    time,
    widget::{center, text},
    window,
};
use iced_exwlshell::{
    ExWlSettings,
    reexport::Anchor,
    settings::{LayerShellSettings, LayerSize, StartMode},
    to_exwlshell_message,
};

pub fn main() -> Result<(), iced_exwlshell::Error> {
    iced_exwlshell::daemon(boot, namespace, update, view)
        .subscription(time_subscription)
        .default_font(Font::with_name("JetBrains Mono"))
        .theme(theme)
        .wl_settings(ExWlSettings {
            layer_settings: LayerShellSettings {
                size: LayerSize::fill_width(30),
                exclusive_zone: 30,
                anchor: Anchor::Top | Anchor::Left | Anchor::Right,
                start_mode: StartMode::AllScreens,
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}

#[to_exwlshell_message]
#[derive(Debug, Clone)]
enum Message {
    Tick,
}

struct BarState {
    now: chrono::DateTime<Local>,
}

fn time_subscription(_state: &BarState) -> Subscription<Message> {
    time::every(Duration::from_millis(250)).map(|_| Message::Tick)
}

fn theme(_state: &BarState, _window: window::Id) -> Theme {
    Theme::custom(
        "Noir".to_string(),
        Palette {
            background: color!(0x0d0d0f), // Deep obsidian black
            text: color!(0xe2e2e6),       // Crisp silver-white ink
            primary: color!(0x8a99ad), // Muted steel blue-gray (or use 0xb8333a for noir crimson)
            success: color!(0x5c8a72), // Desaturated sage
            warning: color!(0xc29b57), // Tarnished brass
            danger: color!(0xa83232),  // Deep blood red
        },
    )
}

fn namespace() -> String {
    String::from("my-bar")
}

fn boot() -> (BarState, Task<Message>) {
    let (_id, open) = window::open(window::Settings::default());
    (
        BarState {
            now: chrono::Local::now(),
        },
        open.discard(),
    )
}

fn update(state: &mut BarState, message: Message) -> Task<Message> {
    if let Message::Tick = message {
        state.now = chrono::Local::now()
    }
    Task::none()
}

fn view(state: &BarState, _id: window::Id) -> Element<'_, Message> {
    center(text(state.now.format("%h %d - %H:%M").to_string())).into()
}
