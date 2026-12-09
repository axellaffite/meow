//! Which news interrupts, chosen per kind of news (Slack messages, calendar
//! changes, new tasks, scheduled tasks, Autopilot), in two places: in Meow
//! (the cat's `!`, the icons over it, the Activity count) and as a macOS
//! banner. Everything still goes to the Activity page.

#[cfg(test)]
mod tests;

use meow::activity::{Alerts, Banners, Kind};
use serde::{Deserialize, Serialize};

use crate::app::feature::{Feature, Host};
use crate::app::mailbox::Mailbox;
use crate::ui::settings_page::{SettingEntry, SettingsSection};

const IN_MEOW: &str = "Notifications in Meow";
const BANNERS: &str = "macOS banners";

/// Saved with the other settings, under `quiet_news` and `banners`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct NotificationSettings {
    /// Kinds of news that show no `!` over the cat and arrive read.
    quiet_news: Vec<Kind>,
    banners: Banners,
}

impl NotificationSettings {
    fn alerts(&self) -> Alerts {
        Alerts {
            quiet: self.quiet_news.clone(),
            banners: self.banners.clone(),
        }
    }
}

#[derive(Clone, Copy)]
enum Msg {
    /// One kind of news shown in Meow, or kept quiet.
    InMeow(Kind, bool),
    /// Banners on or off altogether.
    Banners(bool),
    /// Banners for one kind of news on or off.
    Banner(Kind, bool),
}

pub(crate) struct Notifications {
    settings: NotificationSettings,
    /// Why the saved settings could not be read.
    load_error: Option<String>,
    /// The app has not been told the settings yet: done at the first poll.
    first: bool,
    inbox: Mailbox<Msg>,
}

impl Notifications {
    /// The saved settings, or the defaults (everything shows) when they
    /// cannot be read.
    pub(crate) fn from_settings(saved: Result<NotificationSettings, String>) -> Self {
        let (settings, load_error) = match saved {
            Ok(settings) => (settings, None),
            Err(error) => (NotificationSettings::default(), Some(error)),
        };
        Self {
            settings,
            load_error,
            first: true,
            inbox: Mailbox::new(),
        }
    }

    fn handle(&mut self, message: Msg, host: &mut dyn Host) {
        let settings = &mut self.settings;
        match message {
            Msg::InMeow(kind, on) => set_kind(&mut settings.quiet_news, kind, !on),
            Msg::Banners(on) => settings.banners.on = on,
            Msg::Banner(kind, on) => set_kind(&mut settings.banners.muted, kind, !on),
        }
        host.set_alerts(self.settings.alerts());
        host.settings_changed();
        if let Err(error) = host.settings().set(&self.settings) {
            eprintln!("meow: {error}");
        }
    }

    fn toggle(&self, title: &str, on: bool, message: Msg) -> SettingEntry {
        let inbox = self.inbox.sender();
        SettingEntry::Toggle {
            title: title.to_string(),
            on,
            run: Box::new(move || inbox.send(message)),
        }
    }
}

/// Puts `kind` in `kinds` when `listed`, else takes it out.
fn set_kind(kinds: &mut Vec<Kind>, kind: Kind, listed: bool) {
    kinds.retain(|k| *k != kind);
    if listed {
        kinds.push(kind);
    }
}

/// How Settings names each kind of news.
fn kind_title(kind: Kind) -> &'static str {
    match kind {
        Kind::Slack => "Slack messages",
        Kind::Calendar => "Calendar changes",
        Kind::Tasks => "New tasks",
        Kind::Scheduled => "Scheduled tasks",
        Kind::Autopilot => "Autopilot",
    }
}

impl Feature for Notifications {
    fn poll(&mut self, host: &mut dyn Host) {
        if std::mem::take(&mut self.first) {
            host.set_alerts(self.settings.alerts());
        }
        for message in self.inbox.drain() {
            self.handle(message, host);
        }
    }

    fn startup_error(&self) -> Option<String> {
        self.load_error.clone()
    }

    fn settings(&self) -> Vec<SettingsSection> {
        let alerts = self.settings.alerts();
        let mut in_meow: Vec<SettingEntry> = Kind::ALL
            .into_iter()
            .map(|kind| {
                let on = alerts.shows_in_meow(kind);
                self.toggle(kind_title(kind), on, Msg::InMeow(kind, !on))
            })
            .collect();
        in_meow.push(SettingEntry::Note(
            "A kind turned off still goes to Activity, already read: no ! over the cat."
                .to_string(),
        ));

        let banners = &alerts.banners;
        let mut macos =
            vec![self.toggle("Show macOS banners", banners.on, Msg::Banners(!banners.on))];
        if banners.on {
            for kind in Kind::ALL {
                let on = banners.allows(kind);
                macos.push(self.toggle(kind_title(kind), on, Msg::Banner(kind, !on)));
            }
        }
        macos.push(SettingEntry::Note(
            "The banner in the top-right corner of the screen. Tasks resolved at the source \
             never show one."
                .to_string(),
        ));
        vec![
            SettingsSection {
                title: IN_MEOW,
                entries: in_meow,
            },
            SettingsSection {
                title: BANNERS,
                entries: macos,
            },
        ]
    }
}
