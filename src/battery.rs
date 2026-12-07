use iced::futures::{SinkExt, Stream, StreamExt};
use iced::widget::text;
use iced::{Element, Subscription, Task, stream};
use zbus::{Connection, fdo::PropertiesProxy};

const DEVICE_INTERFACE: &str = "org.freedesktop.UPower.Device";

#[derive(Debug, Clone)]
pub enum Message {
    Updated { percentage: u8, charging: bool },
}

#[derive(Default)]
pub struct Battery {
    percentage: u8,
    charging: bool,
}

impl Battery {
    pub fn update(&mut self, msg: Message) -> Task<Message> {
        let Message::Updated {
            percentage,
            charging,
        } = msg;
        self.percentage = percentage;
        self.charging = charging;
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let prefix = if self.charging { "CHR" } else { "BAT" };
        text(format!("{prefix} {}%", self.percentage)).into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::run(upower_worker)
    }
}

fn upower_worker() -> impl Stream<Item = Message> {
    stream::channel(
        16,
        |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
            let Ok(conn) = Connection::system().await else {
                return;
            };

            // DisplayDevice aggregates all batteries automatically
            let Ok(properties) = PropertiesProxy::builder(&conn)
                .destination("org.freedesktop.UPower")
                .path("/org/freedesktop/UPower/devices/DisplayDevice")
                .build()
                .await
            else {
                return;
            };

            // Subscribe before reading the initial values so updates aren't missed.
            let Ok(mut changes) = properties
                .receive_properties_changed_with_args(&[(0, DEVICE_INTERFACE)])
                .await
            else {
                return;
            };
            let interface = DEVICE_INTERFACE.try_into().expect("valid UPower interface");
            let initial = properties.get_all(interface).await.unwrap_or_default();
            let mut percentage = initial
                .get("Percentage")
                .and_then(|value| f64::try_from(value).ok())
                .unwrap_or_default()
                .round() as u8;
            // UPower State: 1 = Charging, 4 = Fully charged
            let mut charging = matches!(
                initial
                    .get("State")
                    .and_then(|value| u32::try_from(value).ok()),
                Some(1 | 4)
            );

            if output
                .send(Message::Updated {
                    percentage,
                    charging,
                })
                .await
                .is_err()
            {
                return;
            }

            while let Some(signal) = changes.next().await {
                let Ok(args) = signal.args() else { continue };
                let mut changed = false;

                if let Some(val) = args.changed_properties.get("Percentage")
                    && let Ok(pct) = f64::try_from(val)
                {
                    percentage = pct.round() as u8;
                    changed = true;
                }

                if let Some(val) = args.changed_properties.get("State")
                    && let Ok(state) = u32::try_from(val)
                {
                    charging = matches!(state, 1 | 4);
                    changed = true;
                }

                if changed
                    && output
                        .send(Message::Updated {
                            percentage,
                            charging,
                        })
                        .await
                        .is_err()
                {
                    break;
                }
            }
        },
    )
}
