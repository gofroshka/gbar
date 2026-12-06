use std::time::Duration;

mod niri;

use chrono::{Local, Timelike};
use iced::{
    Alignment, Element, Font,
    Length::{self},
    Subscription, Task, Theme, color,
    futures::SinkExt,
    stream,
    theme::Palette,
    widget::{center, container, row, space, stack, text},
    window,
};
use iced_exwlshell::{
    ExWlSettings,
    reexport::Anchor,
    settings::{LayerShellSettings, LayerSize, StartMode},
    to_exwlshell_message,
};

pub fn main() -> Result<(), iced_exwlshell::Error> {
    unsafe {
        std::env::set_var("SMOL_THREADS", "1");
    }

    iced_exwlshell::daemon(boot, namespace, update, view)
        .subscription(subscription)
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
    Niri(niri::Message),
}

struct BarState {
    now: chrono::DateTime<Local>,
    workspaces: niri::Workspaces,
}

fn minute_clock_stream() -> impl iced::futures::Stream<Item = Message> {
    stream::channel(
        1,
        |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
            loop {
                let now = Local::now();
                let secs_left = 59 - now.second() as u64;
                let nanos_left = 1_000_000_000 - now.nanosecond() as u64;
                let sleep_duration =
                    Duration::from_secs(secs_left) + Duration::from_nanos(nanos_left);

                smol::Timer::after(sleep_duration).await;

                let _ = output.send(Message::Tick).await;
            }
        },
    )
}

fn subscription(state: &BarState) -> Subscription<Message> {
    Subscription::batch([
        Subscription::run(minute_clock_stream),
        state.workspaces.subscription().map(Message::Niri),
    ])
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
            workspaces: niri::Workspaces::default(),
        },
        open.discard(),
    )
}
fn update(state: &mut BarState, message: Message) -> Task<Message> {
    match message {
        Message::Tick => {
            state.now = chrono::Local::now();
            Task::none()
        }
        Message::Niri(msg) => state.workspaces.update(msg).map(Message::Niri),
        _ => Task::none(),
    }
}

fn view(state: &BarState, _id: window::Id) -> Element<'_, Message> {
    let edges = row![
        state.workspaces.view().map(Message::Niri),
        space::horizontal(),
        text("VOL".to_string())
    ];

    let center_items = center(text(state.now.format("%b %d - %H:%M").to_string()));

    container(stack![edges, center_items].width(Length::Fill))
        .height(Length::Fill)
        .padding([0, 10])
        .align_y(Alignment::Center)
        .into()
}
