# Notifications

Everything that happens in the background goes to the Activity page. **Settings
› Notifications** decides, for each kind of news (**Slack messages**, **Calendar
changes**, **New tasks**, **Scheduled tasks** and **Autopilot**), how it gets
your attention, in two places chosen apart:

- **Notifications in Meow**: the cat's `!`, the icons over it and the Activity
  count. A kind turned off still goes to Activity, already read, so the cat
  stays quiet; for Slack, new messages no longer show the `!` either.
- **macOS banners**: the banner in the top-right corner of the screen. **Show
  macOS banners** off, Meow never shows one (updates included); otherwise one
  switch per kind.

One Slack message can give several pieces of news: the message itself, the task
the background check makes of it, and Autopilot's work on it. Turn off the
kinds you do not want twice.

Tasks the background check finds resolved at the source never show a banner:
they need nothing from you.

The settings are saved in `settings.json` under `quiet_news` (`["tasks"]`) and
`banners` (`{"on": true, "muted": ["slack"]}`). No environment variable.
