use std::time::Duration;

use chrono::{Local, Timelike};
use iced::{Element, Subscription, Task, futures::SinkExt, stream, widget::text};

pub struct Clock {
    now: chrono::DateTime<Local>,
}

impl Default for Clock {
    fn default() -> Self {
        Self { now: Local::now() }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
}

impl Clock {
    pub fn update(&mut self, _message: Message) -> Task<Message> {
        self.now = Local::now();
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        text(self.now.format("%b %d - %H:%M").to_string()).into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::run(minute_clock_stream)
    }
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
