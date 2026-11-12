//! Polling the health of every open connection.

use std::time::Duration;

use crate::db::protocol::Event;
use crate::ui::link::HealthPoll;

use super::App;

/// Seconds between two health requests to one connection.
const HEALTH_EVERY: f64 = 60.0;

impl App {
    /// Asks every connection for its health when the window is drawn, and wakes the window up
    /// when the next ask is due.
    pub(super) fn tick_health(&mut self, ctx: &egui::Context) {
        if !self.settings.server_health {
            return;
        }
        self.poll_health(ctx.input(|input| input.time));
        ctx.request_repaint_after(Duration::from_secs_f64(HEALTH_EVERY));
    }

    /// Asks each connection that reported itself for its health, unless it was asked less than a
    /// minute before `now` or has not answered the last ask yet.
    pub(super) fn poll_health(&mut self, now: f64) {
        if !self.settings.server_health {
            return;
        }
        for link in &mut self.links {
            let poll = &mut link.health_poll;
            let due = poll.asked_at.is_none_or(|at| now - at >= HEALTH_EVERY);
            if link.session.server.is_none() || poll.pending || !due {
                continue;
            }
            if link.backend.health() {
                poll.pending = true;
                poll.asked_at = Some(now);
            }
        }
    }

    /// Files a health answer on the connection it came from; a failure keeps the last figures.
    pub(super) fn apply_health(&mut self, profile_id: i64, event: Event) {
        let Some(link) = self.link_mut(profile_id) else {
            return;
        };
        link.health_poll.pending = false;
        match event {
            Event::Health(health) => {
                link.health = Some(health);
                link.health_poll.failed = false;
            }
            _ => link.health_poll.failed = true,
        }
    }

    /// Starts the health polling of `profile_id` over: its next ask goes out at the next frame.
    pub(super) fn restart_health(&mut self, profile_id: i64) {
        if let Some(link) = self.link_mut(profile_id) {
            link.health_poll = HealthPoll::default();
        }
    }
}
