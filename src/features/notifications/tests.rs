use meow::activity::{Alerts, Kind};

use super::{BANNERS, IN_MEOW, NotificationSettings, Notifications};
use crate::app::feature::Feature;
use crate::features::testing::{FakeHost, change_setting, describe_settings};

fn notifications() -> Notifications {
    Notifications::from_settings(Ok(NotificationSettings::default()))
}

fn flip(feature: &mut Notifications, host: &mut FakeHost, section: &str, title: &str) {
    change_setting(&feature.settings(), section, title, "");
    feature.poll(host);
}

fn last(host: &FakeHost) -> &Alerts {
    host.alert_settings.last().unwrap()
}

#[test]
fn everything_shows_by_default_and_is_told_to_the_app_at_launch() {
    let mut feature = notifications();
    let mut host = FakeHost::default();
    feature.poll(&mut host);
    assert_eq!(host.alert_settings, [Alerts::default()]);
    assert_eq!(
        describe_settings(&feature.settings()),
        [
            "# Notifications in Meow",
            "[x] toggle: Slack messages",
            "[x] toggle: Calendar changes",
            "[x] toggle: New tasks",
            "[x] toggle: Scheduled tasks",
            "[x] toggle: Autopilot",
            "note: A kind turned off still goes to Activity, already read: no ! over the cat.",
            "# macOS banners",
            "[x] toggle: Show macOS banners",
            "[x] toggle: Slack messages",
            "[x] toggle: Calendar changes",
            "[x] toggle: New tasks",
            "[x] toggle: Scheduled tasks",
            "[x] toggle: Autopilot",
            "note: The banner in the top-right corner of the screen. Tasks resolved at the \
             source never show one.",
        ]
    );
}

#[test]
fn meow_and_banners_are_chosen_apart_and_saved() {
    let mut feature = notifications();
    let mut host = FakeHost::default();
    feature.poll(&mut host);
    flip(&mut feature, &mut host, IN_MEOW, "New tasks");
    flip(&mut feature, &mut host, BANNERS, "Slack messages");
    let alerts = last(&host);
    assert!(!alerts.shows_in_meow(Kind::Tasks) && alerts.banners.allows(Kind::Tasks));
    assert!(alerts.shows_in_meow(Kind::Slack) && !alerts.banners.allows(Kind::Slack));
    assert_eq!(host.settings_changes, 2);
    let saved: NotificationSettings = host.settings.get().unwrap();
    assert_eq!(saved.quiet_news, [Kind::Tasks]);
    assert_eq!(saved.banners.muted, [Kind::Slack]);

    // Turned back on, each shows again.
    flip(&mut feature, &mut host, IN_MEOW, "New tasks");
    flip(&mut feature, &mut host, BANNERS, "Slack messages");
    assert_eq!(*last(&host), Alerts::default());
}

#[test]
fn turning_banners_off_hides_their_kinds_and_stays_off_at_next_launch() {
    let mut feature = notifications();
    let mut host = FakeHost::default();
    feature.poll(&mut host);
    flip(&mut feature, &mut host, BANNERS, "Show macOS banners");
    assert!(!last(&host).banners.on);
    let shown = describe_settings(&feature.settings());
    let banners = shown
        .iter()
        .position(|line| line == "# macOS banners")
        .unwrap();
    assert_eq!(shown[banners + 1], "toggle: Show macOS banners");
    assert_eq!(shown.len(), banners + 3, "only the switch and its note");

    let mut next = Notifications::from_settings(host.settings.get());
    let mut host = FakeHost::default();
    next.poll(&mut host);
    assert!(!host.alert_settings[0].banners.on);
}

#[test]
fn banner_settings_saved_before_still_load() {
    let saved: NotificationSettings =
        serde_json::from_str(r#"{"banners":{"on":true,"muted":["slack","calendar"]}}"#).unwrap();
    let alerts = saved.alerts();
    assert!(Kind::ALL.iter().all(|&kind| alerts.shows_in_meow(kind)));
    assert!(!alerts.banners.allows(Kind::Slack) && alerts.banners.allows(Kind::Tasks));
}

#[test]
fn unreadable_settings_show_everything_and_say_why() {
    let feature = Notifications::from_settings(Err("broken".to_string()));
    assert_eq!(feature.startup_error().as_deref(), Some("broken"));
    assert_eq!(feature.settings.alerts(), Alerts::default());
}
