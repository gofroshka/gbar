use std::thread;

use iced::Element;
use iced::futures::{SinkExt, StreamExt};
use iced::{Subscription, Task, futures::Stream, stream, widget::text};

#[derive(Default)]
pub struct Volume {
    level: f32,
    muted: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    VolumeChanged { volume: f32, muted: bool },
}

impl Volume {
    pub fn update(&mut self, msg: Message) -> Task<Message> {
        let Message::VolumeChanged { volume, muted } = msg;
        self.level = volume;
        self.muted = muted;
        Task::none()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::run(pipewire_worker)
    }

    pub fn view(&self) -> Element<'_, Message> {
        let label = if self.muted {
            format!("MUTED VOL {:.0}%", self.level * 100.0)
        } else {
            format!("VOL {:.0}%", self.level * 100.0)
        };

        text(label).into()
    }
}

fn pipewire_worker() -> impl Stream<Item = Message> {
    stream::channel(
        32,
        |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
            let (tx, mut rx) = iced::futures::channel::mpsc::unbounded();

            thread::Builder::new()
                .name("pw-vol".into())
                .stack_size(256 * 1024)
                .spawn(move || {
                    pipewire::init();
                    let mainloop = pipewire::main_loop::MainLoopRc::new(None)
                        .expect("Failed to create MainLoop");
                    let context = pipewire::context::ContextRc::new(&mainloop, None)
                        .expect("Failed to create Context");
                    let core = context
                        .connect_rc(None)
                        .expect("Failed to connect to PipeWire");
                    let registry = core.get_registry_rc().expect("Failed to get Registry");

                    let nodes: std::rc::Rc<
                        std::cell::RefCell<
                            std::collections::HashMap<
                                u32,
                                (pipewire::node::Node, pipewire::node::NodeListener),
                            >,
                        >,
                    > = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
                    let nodes_clone = nodes.clone();
                    let registry = std::rc::Rc::new(registry);
                    let registry_weak = std::rc::Rc::downgrade(&registry);

                    let _registry_listener = registry
                        .add_listener_local()
                        .global(move |global| {
                            if global.type_ != pipewire::types::ObjectType::Node {
                                return;
                            }
                            let Some(props) = global.props else { return };
                            if props.get("media.class") != Some("Audio/Sink") {
                                return;
                            }
                            let Some(reg) = registry_weak.upgrade() else {
                                return;
                            };

                            if let Ok(node) = reg.bind::<pipewire::node::Node, _>(global) {
                                let tx = tx.clone();
                                let listener = node
                                    .add_listener_local()
                                    .param(move |_seq, id, _index, _next, param| {
                                        if id != pipewire::spa::param::ParamType::Props {
                                            return;
                                        }
                                        let Some(pod) = param else { return };
                                        if let Ok((_, pipewire::spa::pod::Value::Object(obj))) =
                        pipewire::spa::pod::deserialize::PodDeserializer::deserialize_any_from(
                            pod.as_bytes(),
                        )
                    {
                        let mut volume = None;
                        let mut muted = false;
                        for prop in obj.properties {
                            match prop.key {
                                pipewire::spa::sys::SPA_PROP_channelVolumes => {
                                    if let pipewire::spa::pod::Value::ValueArray(
                                        pipewire::spa::pod::ValueArray::Float(vols),
                                    ) = prop.value
                                    {
                                        if !vols.is_empty() {
                                            let avg = vols.iter().sum::<f32>() / vols.len() as f32;
                                            volume = Some(avg.cbrt());
                                        }
                                    }
                                }
                                pipewire::spa::sys::SPA_PROP_mute => {
                                    if let pipewire::spa::pod::Value::Bool(m) = prop.value {
                                        muted = m;
                                    }
                                }
                                _ => {}
                            }
                        }
                        if let Some(volume) = volume {
                            let _ = tx.unbounded_send(Message::VolumeChanged { volume, muted });
                        }
                    }
                                    })
                                    .register();

                                node.subscribe_params(&[pipewire::spa::param::ParamType::Props]);
                                nodes_clone.borrow_mut().insert(global.id, (node, listener));
                            }
                        })
                        .global_remove(move |id| {
                            nodes.borrow_mut().remove(&id);
                        })
                        .register();

                    mainloop.run();
                })
                .expect("Failed to spawn pipewire thread");

            while let Some(event) = rx.next().await {
                if output.send(event).await.is_err() {
                    break;
                }
            }
        },
    )
}
