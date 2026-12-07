mod battery;
mod clock;
mod niri;
mod volume;

use iced::{
    Alignment, Element, Font,
    Length::{self},
    Subscription, Task, Theme, color,
    theme::Palette,
    widget::{center, container, row, space, stack},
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
    Clock(clock::Message),
    Niri(niri::Message),
    Volume(volume::Message),
    Battery(battery::Message),
}

impl From<volume::Message> for Message {
    fn from(v: volume::Message) -> Self {
        Self::Volume(v)
    }
}

struct BarState {
    clock: clock::Clock,
    workspaces: niri::Workspaces,
    volume: volume::Volume,
    battery: battery::Battery,
}

fn subscription(state: &BarState) -> Subscription<Message> {
    Subscription::batch([
        state.clock.subscription().map(Message::Clock),
        state.workspaces.subscription().map(Message::Niri),
        state.battery.subscription().map(Message::Battery),
        state.volume.subscription().map(Message::Volume),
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
    String::from("gbar")
}

fn boot() -> (BarState, Task<Message>) {
    let (_id, open) = window::open(window::Settings::default());
    (
        BarState {
            battery: battery::Battery::default(),
            clock: clock::Clock::default(),
            workspaces: niri::Workspaces::default(),
            volume: volume::Volume::default(),
        },
        open.discard(),
    )
}
fn update(state: &mut BarState, message: Message) -> Task<Message> {
    match message {
        Message::Clock(msg) => state.clock.update(msg).map(Message::Clock),
        Message::Niri(msg) => state.workspaces.update(msg).map(Message::Niri),
        Message::Volume(msg) => state.volume.update(msg).map(Message::Volume),
        Message::Battery(msg) => state.battery.update(msg).map(Message::Battery),
        _ => Task::none(),
    }
}

fn view(state: &BarState, _id: window::Id) -> Element<'_, Message> {
    let edges = row![
        state.workspaces.view().map(Message::Niri),
        space::horizontal(),
        state.volume.view().map(Message::Volume),
        " | ",
        state.battery.view().map(Message::Battery),
    ];

    let center_items = center(state.clock.view().map(Message::Clock));

    container(stack![edges, center_items].width(Length::Fill))
        .height(Length::Fill)
        .padding([0, 10])
        .align_y(Alignment::Center)
        .into()
}
