use iced::futures::SinkExt;
use iced::widget::{button, row, text};
use iced::{Element, Subscription, Task, stream};
use niri_ipc::socket::SOCKET_PATH_ENV;
use niri_ipc::{Action, Event, Request, Workspace, WorkspaceReferenceArg};

use smol::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use smol::net::unix::UnixStream;
use smol::stream::StreamExt;

#[derive(Default)]
pub struct Workspaces {
    items: Vec<Workspace>,
}

#[derive(Debug, Clone)]
pub enum Message {
    WorkspacesChanged(Vec<Workspace>),
    WorkspaceActivated { id: u64, focused: bool },
    FocusWorkspace(u8),
}

impl Workspaces {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WorkspacesChanged(mut workspaces) => {
                workspaces.sort_by_key(|ws| ws.idx);
                self.items = workspaces;
                Task::none()
            }
            Message::WorkspaceActivated { id, focused } => {
                let target_output = self
                    .items
                    .iter()
                    .find(|ws| ws.id == id)
                    .and_then(|ws| ws.output.clone());

                for ws in &mut self.items {
                    if ws.id == id {
                        ws.is_active = true;
                        ws.is_focused = focused;
                    } else {
                        if ws.output == target_output {
                            ws.is_active = false;
                        }
                        if focused {
                            ws.is_focused = false;
                        }
                    }
                }
                Task::none()
            }
            Message::FocusWorkspace(idx) => Task::perform(focus_workspace(idx), |_| ()).discard(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let buttons = self.items.iter().map(|ws| {
            let name = ws.name.clone().unwrap_or_else(|| ws.idx.to_string());
            let label = if ws.is_focused {
                format!("[{name}]")
            } else {
                name
            };

            button(text(label))
                .on_press(Message::FocusWorkspace(ws.idx))
                .padding(0)
                .style(button::text)
                .into()
        });

        row(buttons).spacing(8).into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::run(niri_event_stream)
    }
}

fn niri_event_stream() -> impl iced::futures::Stream<Item = Message> {
    stream::channel(
        32,
        |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
            let Ok(socket_path) = std::env::var(SOCKET_PATH_ENV) else {
                return;
            };
            let Ok(stream) = UnixStream::connect(socket_path).await else {
                return;
            };

            let mut writer = stream.clone();

            let mut req = serde_json::to_string(&Request::EventStream).unwrap();
            req.push('\n');
            if writer.write_all(req.as_bytes()).await.is_err() {
                return;
            }

            let mut lines = BufReader::new(stream).lines();
            let _ = lines.next().await;

            while let Some(Ok(line)) = lines.next().await {
                let Ok(event) = serde_json::from_str::<Event>(&line) else {
                    continue;
                };

                match event {
                    Event::WorkspacesChanged { workspaces } => {
                        let _ = output.send(Message::WorkspacesChanged(workspaces)).await;
                    }
                    Event::WorkspaceActivated { id, focused } => {
                        let _ = output
                            .send(Message::WorkspaceActivated { id, focused })
                            .await;
                    }
                    _ => {}
                }
            }
        },
    )
}

async fn focus_workspace(idx: u8) {
    let Ok(socket_path) = std::env::var(SOCKET_PATH_ENV) else {
        return;
    };
    let Ok(mut stream) = UnixStream::connect(socket_path).await else {
        return;
    };

    let action = Request::Action(Action::FocusWorkspace {
        reference: WorkspaceReferenceArg::Index(idx),
    });

    if let Ok(mut payload) = serde_json::to_string(&action) {
        payload.push('\n');
        let _ = stream.write_all(payload.as_bytes()).await;
    }
}
