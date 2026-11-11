use super::*;
use crate::engine::health::{Health, HealthItem, Level};

fn health(headline: &str, level: Level) -> Health {
    Health {
        items: vec![HealthItem {
            label: "Log used".to_owned(),
            value: "96 %".to_owned(),
            level,
        }],
        headline: headline.to_owned(),
    }
}

fn asked(sent: &Receiver<Command>) -> usize {
    sent.try_iter()
        .filter(|command| matches!(command, Command::Health))
        .count()
}

// A connection that is asked again before it answered, or before the minute is over, floods its
// thread with health reads; one that is never asked again shows figures that go stale.
#[test]
fn a_connection_is_asked_on_connect_then_every_minute_and_never_while_it_has_not_answered() {
    let (mut app, sent, events) = app_on_test_channels();
    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    app.drain_events();

    app.poll_health(100.0);
    app.poll_health(100.5);
    assert_eq!(asked(&sent), 1, "once on connect, not again while pending");

    events.send(Event::Health(health("ok", Level::Ok))).unwrap();
    app.drain_events();
    app.poll_health(159.0);
    assert_eq!(asked(&sent), 0, "not within the minute");
    app.poll_health(160.0);
    assert_eq!(asked(&sent), 1, "a minute after the last ask");
    assert_eq!(
        link(&app).health.as_ref().map(|h| h.headline.as_str()),
        Some("ok")
    );
}

// A connection that is still opening has no server to ask, and a reconnect has to ask at once
// instead of waiting out the minute of the previous session.
#[test]
fn a_connection_that_has_not_reported_itself_is_not_asked_and_a_reconnect_asks_at_once() {
    let (mut app, sent, events) = app_on_test_channels();
    app.poll_health(10.0);
    assert_eq!(asked(&sent), 0, "not connected yet");

    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    app.drain_events();
    app.poll_health(10.0);
    events.send(Event::Health(health("ok", Level::Ok))).unwrap();
    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    app.drain_events();
    sent.try_iter().for_each(drop);

    app.poll_health(11.0);
    assert_eq!(asked(&sent), 1, "the new session is asked at once");
}

// A failed read that wiped the figures would blank a pill the user was watching; one that left the
// pill green would hide that the figures are stale.
#[test]
fn a_failed_read_keeps_the_figures_and_turns_the_pill_unknown_until_the_next_answer() {
    let (mut app, _sent, events) = app_on_test_channels();
    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    events
        .send(Event::Health(health("log 20 % used", Level::Ok)))
        .unwrap();
    app.drain_events();
    assert!(names(&texts(|ui| app.show_connection(ui)), "log 20 % used"));

    events
        .send(Event::HealthFailed("timed out".to_owned()))
        .unwrap();
    app.drain_events();
    let drawn = texts(|ui| app.show_connection(ui));
    assert!(names(&drawn, "?"), "the pill is unknown: {drawn:?}");
    assert_eq!(
        link(&app).health.as_ref().map(|h| h.headline.as_str()),
        Some("log 20 % used"),
        "the last figures stay"
    );

    events
        .send(Event::Health(health("log 30 % used", Level::Ok)))
        .unwrap();
    app.drain_events();
    assert!(names(&texts(|ui| app.show_connection(ui)), "log 30 % used"));
}

// The pill belongs to the connection of the tab on screen: showing the figures of the connection
// that was opened last misreports the server the user is looking at.
#[test]
fn the_bar_shows_the_figures_of_the_connection_of_the_tab_on_screen() {
    let (mut app, workers) = app_on_test_workers();
    let (_first_sent, first) = open_connection(
        &mut app,
        &workers,
        profile(Some(1), "", "one", Environment::Test, false),
    );
    let (_second_sent, second) = open_connection(
        &mut app,
        &workers,
        profile(Some(2), "", "two", Environment::Test, false),
    );
    first
        .send(Event::Health(health("first 1", Level::Ok)))
        .unwrap();
    second
        .send(Event::Health(health("second 2", Level::Warn)))
        .unwrap();
    app.drain_events();
    app.tabs.add_for(Some(2));
    app.tabs.select(0);
    app.tabs.active().profile_id = Some(1);

    let drawn = texts(|ui| app.show_connection(ui));
    assert!(names(&drawn, "first 1") && !names(&drawn, "second 2"));
    app.tabs.select(1);
    let drawn = texts(|ui| app.show_connection(ui));
    assert!(names(&drawn, "second 2") && !names(&drawn, "first 1"));
}

// With the setting off a polling app keeps asking servers the user opted out of, and a pill stays
// on a bar that was told to drop it.
#[test]
fn with_the_setting_off_nothing_is_asked_and_the_pill_is_hidden() {
    let (mut app, sent, events) = app_on_test_channels();
    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    events
        .send(Event::Health(health("log 20 % used", Level::Ok)))
        .unwrap();
    app.drain_events();
    sent.try_iter().for_each(drop);
    app.settings.server_health = false;

    app.poll_health(1_000.0);

    assert_eq!(asked(&sent), 0);
    let drawn = texts(|ui| app.show_connection(ui));
    assert!(!names(&drawn, "log 20 % used") && !names(&drawn, "?"));
}
