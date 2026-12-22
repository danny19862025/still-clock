//! The notification-area icon (StatusNotifierItem), shown by Plasma and most other desktops.
use crate::app::{Command, Sender};
use ksni::{blocking::{Handle, TrayMethods}, menu::StandardItem, Icon, MenuItem, ToolTip, Tray};

struct Item { sender: Sender, visible: bool, locked: bool }

impl Tray for Item {
    fn id(&self) -> String { "still".into() }
    fn title(&self) -> String { "Still".into() }
    fn tool_tip(&self) -> ToolTip { ToolTip { title: "Still".into(), ..Default::default() } }
    fn icon_pixmap(&self) -> Vec<Icon> { icon().into_iter().collect() }
    fn activate(&mut self, _: i32, _: i32) { self.sender.send(Command::Settings); }
    fn menu(&self) -> Vec<MenuItem<Self>> {
        let item = |label: &str, command: Command| StandardItem {
            label: label.into(),
            activate: Box::new(move |t: &mut Self| t.sender.send(command.clone())),
            ..Default::default()
        }.into();
        vec![
            item("Settings…", Command::Settings),
            item(if self.visible { "Hide clock" } else { "Show clock" }, Command::ToggleVisible),
            item(if self.locked { "Unlock position" } else { "Lock position" }, if self.locked { Command::Unlock } else { Command::Lock }),
            item("Unlock and restore interaction", Command::Unlock),
            MenuItem::Separator,
            item("About Still…", Command::About { check: false }),
            item("Check for updates…", Command::About { check: true }),
            item("Buy Me a Coffee…", Command::Coffee),
            MenuItem::Separator,
            item("Exit Still", Command::Exit),
        ]
    }
}

/// The app icon at tray size, in the byte order the tray protocol uses.
fn icon() -> Option<Icon> {
    let image = still_face::app_icon(64)?;
    let data = image.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.alpha(), c.red(), c.green(), c.blue()] }).collect();
    Some(Icon { width: image.width() as i32, height: image.height() as i32, data })
}

pub struct TrayIcon { handle: Option<Handle<Item>>, shown: (bool, bool) }

impl TrayIcon {
    /// Works without a tray too: the icon appears if one starts later.
    pub fn start(sender: Sender, visible: bool, locked: bool) -> Self {
        TrayIcon { handle: Item { sender, visible, locked }.assume_sni_available(true).spawn().ok(), shown: (visible, locked) }
    }
    pub fn update(&mut self, visible: bool, locked: bool) {
        if self.shown == (visible, locked) { return; }
        self.shown = (visible, locked);
        if let Some(h) = &self.handle { h.update(|t| (t.visible, t.locked) = (visible, locked)); }
    }
}
