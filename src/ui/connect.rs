//! The connection form: fields, validation, submit.

use crate::conn::config::ConnConfig;

/// Width of the text fields in the form.
const FIELD_WIDTH: f32 = 240.0;

/// The database to connect to: a blank text box asks for the login's default, the rest is used as typed.
fn database_from(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// The first thing that stops this configuration from connecting, `Ok` when it can be tried.
pub fn validate(cfg: &ConnConfig) -> Result<(), String> {
    if cfg.host.trim().is_empty() {
        return Err("Enter a host name or address.".into());
    }
    if cfg.port == 0 {
        return Err("Enter a port between 1 and 65535.".into());
    }
    if cfg.user.trim().is_empty() {
        return Err("Enter a user name.".into());
    }
    Ok(())
}

/// The fields of one connection, with the error of the last rejected submit.
#[derive(Clone, Debug, PartialEq)]
pub struct ConnectForm {
    /// What the fields hold, the database box included; complete and valid only in the value `show` returns.
    pub cfg: ConnConfig,
    /// Why the last submit was rejected, shown under the fields until a submit passes.
    pub error: Option<String>,
}

impl ConnectForm {
    /// A form filled for a developer instance on this machine.
    pub fn new() -> Self {
        Self {
            cfg: ConnConfig {
                host: "localhost".into(),
                port: 1433,
                database: None,
                user: "sa".into(),
                password: String::new(),
                trust_cert: true,
                encrypt: true,
                read_only: false,
            },
            error: None,
        }
    }

    /// Show the form; on a Connect press `Some(cfg)` when `validate` passes, otherwise `None` with the
    /// reason in red.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<ConnConfig> {
        let mut database = self.cfg.database.clone().unwrap_or_default();
        let mut pressed = false;

        egui::Grid::new("connect")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                ui.label("Host");
                ui.add(egui::TextEdit::singleline(&mut self.cfg.host).desired_width(FIELD_WIDTH));
                ui.end_row();

                ui.label("Port");
                ui.add(egui::DragValue::new(&mut self.cfg.port).range(1..=65535));
                ui.end_row();

                ui.label("Database");
                ui.add(
                    egui::TextEdit::singleline(&mut database)
                        .desired_width(FIELD_WIDTH)
                        .hint_text("the login's default"),
                );
                ui.end_row();

                ui.label("User");
                ui.add(egui::TextEdit::singleline(&mut self.cfg.user).desired_width(FIELD_WIDTH));
                ui.end_row();

                ui.label("Password");
                ui.add(
                    egui::TextEdit::singleline(&mut self.cfg.password)
                        .password(true)
                        .desired_width(FIELD_WIDTH),
                );
                ui.end_row();

                ui.checkbox(&mut self.cfg.trust_cert, "Trust server certificate");
                ui.end_row();

                ui.checkbox(&mut self.cfg.encrypt, "Encrypt connection");
                ui.end_row();

                pressed = ui.button("Connect").clicked();
            });

        if pressed {
            self.cfg.database = database_from(&database);
            self.error = validate(&self.cfg).err();
        } else {
            self.cfg.database = Some(database);
        }

        match &self.error {
            Some(error) => {
                let color = ui.visuals().error_fg_color;
                ui.colored_label(color, error);
                None
            }
            None => pressed.then(|| self.cfg.clone()),
        }
    }
}

impl Default for ConnectForm {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> ConnConfig {
        ConnectForm::new().cfg
    }

    // A blank host leaves nothing to resolve: the address would reach the driver as an empty name.
    #[test]
    fn a_blank_host_is_rejected() {
        for host in ["", " ", "\t\n"] {
            let cfg = ConnConfig {
                host: host.into(),
                ..fixture()
            };
            assert_eq!(
                validate(&cfg).err().as_deref(),
                Some("Enter a host name or address."),
                "host {host:?}"
            );
        }
    }

    // Port 0 is not a port; the other three fields being fine must not excuse it.
    #[test]
    fn port_zero_is_rejected() {
        let cfg = ConnConfig {
            port: 0,
            ..fixture()
        };
        assert_eq!(
            validate(&cfg).err().as_deref(),
            Some("Enter a port between 1 and 65535.")
        );
    }

    // An empty user names no SQL Server login.
    #[test]
    fn a_blank_user_is_rejected() {
        for user in ["", "  "] {
            let cfg = ConnConfig {
                user: user.into(),
                ..fixture()
            };
            assert_eq!(
                validate(&cfg).err().as_deref(),
                Some("Enter a user name."),
                "user {user:?}"
            );
        }
    }

    // A server may accept an empty password; rejecting it would lock out that login.
    #[test]
    fn an_empty_password_is_accepted() {
        let cfg = ConnConfig {
            password: String::new(),
            ..fixture()
        };
        assert_eq!(validate(&cfg), Ok(()));
    }

    // A blank database box must ask for nothing: Some("") would open a database with no name.
    #[test]
    fn a_blank_database_field_asks_for_the_login_default() {
        assert_eq!(database_from(""), None);
        assert_eq!(database_from("   "), None);
    }

    // The name is kept as typed around the padding; an untrimmed name would fail to resolve.
    #[test]
    fn a_database_name_keeps_its_inner_spacing() {
        assert_eq!(
            database_from(" Wide World Importers "),
            Some("Wide World Importers".into())
        );
    }

    // The defaults must be the usual local instance: ConnConfig::default() would give port 0 and no user.
    #[test]
    fn new_starts_from_the_local_defaults() {
        let form = ConnectForm::new();
        assert_eq!(
            form.cfg,
            ConnConfig {
                host: "localhost".into(),
                port: 1433,
                database: None,
                user: "sa".into(),
                password: String::new(),
                trust_cert: true,
                encrypt: true,
                read_only: false,
            }
        );
        assert_eq!(form.error, None);
    }

    // Default must build the same form as new, not the all-zero ConnConfig.
    #[test]
    fn default_builds_the_same_form_as_new() {
        assert_eq!(ConnectForm::default(), ConnectForm::new());
    }

    // A frame without a Connect press must hand out nothing: a config every frame would reconnect constantly.
    #[test]
    fn no_press_submits_nothing() {
        let mut form = ConnectForm::new();
        let mut submitted = Some(fixture());
        let output = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
            submitted = form.show(ui);
        });
        output.drop_without_applying_deltas();
        assert_eq!(submitted, None);
        assert_eq!(form.error, None);
    }
}
