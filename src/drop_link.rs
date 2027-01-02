//! Session-only TLS transfers. Only the Start action creates a listener.
use crate::Bar;
use gpui::Context;
use std::{
    net::Ipv4Addr,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};
mod server;
#[cfg(feature = "visual-tests")]
use server::Item;
pub use server::{Session, Snapshot, addresses};
#[derive(Default)]
pub struct Hub {
    pub session: Option<Session>,
    pub folder: Option<PathBuf>,
    pub ips: Vec<Ipv4Addr>,
    pub selected: usize,
    pub error: Option<&'static str>,
    pub view: Snapshot,
    version: u64,
    pub epoch: u64,
    pub demo: bool,
}
impl Hub {
    pub fn new(open: bool) -> Self {
        Self {
            ips: if open { addresses() } else { vec![] },
            ..Default::default()
        }
    }
    pub fn start(&mut self) {
        if self.session.is_some() || self.demo {
            return;
        }
        let Some(&ip) = self.ips.get(self.selected) else {
            self.error = Some("No private IPv4 address");
            return;
        };
        match Session::start(ip, self.folder.clone()) {
            Ok(session) => {
                self.session = Some(session);
                self.error = None;
                self.epoch += 1;
                self.version = 0;
                self.view = Snapshot::default()
            }
            Err(_) => self.error = Some("Could not start Drop"),
        }
    }
    pub fn stop(&mut self) {
        self.session = None;
        self.view = Snapshot::default();
        self.version = 0;
        self.error = None;
        self.epoch += 1;
    }
    pub fn offer(&mut self, path: &Path) {
        self.error = if self.session.as_ref().is_some_and(|s| s.offer(path)) {
            None
        } else {
            Some("Choose a regular file up to 256 MiB after pairing")
        }
    }
    pub fn running(&self) -> bool {
        self.session.is_some() || self.demo
    }
}
impl Bar {
    pub fn drop_tick(&mut self, cx: &mut Context<Self>) {
        let hub = &mut self.tools.drop_link;
        let Some(session) = &hub.session else { return };
        let ended = session.shared.expired();
        let version = session.shared.version.load(Ordering::Acquire);
        if hub.version != version {
            hub.version = version;
            let next = session.view();
            let request = hub.view.peer.is_empty() && !next.peer.is_empty();
            let files: Vec<_> = next
                .items
                .iter()
                .filter_map(|x| x.path.as_ref())
                .filter(|p| !hub.view.items.iter().any(|i| i.path.as_ref() == Some(p)))
                .cloned()
                .collect();
            hub.view = next;
            if !files.is_empty() {
                for path in files {
                    self.prefs.shelf.retain(|p| *p != path);
                    self.prefs.shelf.insert(0, path)
                }
                self.prefs.shelf.truncate(40);
                self.save()
            }
            if request && !ended {
                self.note(self.tr("Drop pairing request").into())
            }
            cx.notify()
        }
        if ended {
            self.tools.drop_link.stop();
            self.tools.drop_link.error = Some("Session ended");
            cx.notify()
        }
    }
    pub fn drop_picker(&mut self, folder: bool, cx: &mut Context<Self>) {
        let epoch = self.tools.drop_link.epoch;
        let picker = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: !folder,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picker.await {
                let _ = this.update(cx, |bar, cx| {
                    let h = &mut bar.tools.drop_link;
                    if h.epoch != epoch || bar.tab != 19 || !bar.expanded {
                        return;
                    }
                    if folder && !h.running() {
                        h.folder = paths.into_iter().find(|p| p.is_dir());
                    } else if !folder && h.view.approved {
                        for p in paths.iter().take(32) {
                            h.offer(p)
                        }
                    }
                    cx.notify()
                });
            }
        })
        .detach()
    }
}
#[cfg(feature = "visual-tests")]
pub fn sample(connected: bool) -> Hub {
    let mut hub = Hub {
        demo: true,
        ips: vec![Ipv4Addr::new(192, 0, 2, 8)],
        ..Default::default()
    };
    if connected {
        hub.view.peer = "Android · 192.0.2.12".into();
        hub.view.approved = true;
        for (name, size, done, receive, state) in [
            ("Lake at dawn.jpg", 8, 8, true, "Complete"),
            ("Studio reel.mp4", 96, 58, false, "Transferring"),
            ("Field notes.pdf", 12, 0, false, "Ready"),
        ] {
            hub.view.items.push(Item {
                name: name.into(),
                size: size * 1048576,
                done: done * 1048576,
                receive,
                state,
                path: None,
                file: None,
            })
        }
        hub.view.incoming = "The new photos are ready.".into()
    }
    hub
}
