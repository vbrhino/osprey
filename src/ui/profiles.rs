//! The connection manager: profiles by folder, their edit form, save and delete.

use crate::conn::config::ConnConfig;
use crate::store::profiles::{Environment, Profile};
use crate::ui::connect;

/// Width of the text fields in the profile form.
const FIELD_WIDTH: f32 = 240.0;

/// Port a new profile starts on: the port of a default SQL Server instance.
const DEFAULT_PORT: u16 = 1433;

/// The group of profiles saved without a folder; it sorts before every folder name.
const NO_FOLDER: &str = "(no folder)";

/// What the connection manager asks the app to do.
#[derive(Clone, Debug, PartialEq)]
pub enum ProfileAction {
    /// Open a connection with this profile; its password comes from the keychain.
    Connect(Profile),
    /// Write this profile, and its password only when the form typed a new one.
    Save {
        profile: Profile,
        password: Option<String>,
    },
    /// Remove this profile and the keychain entry of its id.
    Delete(i64),
}

/// The fields of the profile being edited; an empty `password` keeps the stored one.
struct Form {
    profile: Profile,
    password: String,
    confirm_delete: bool,
    error: Option<String>,
}

impl Form {
    /// A form on `profile`, without a typed password and without a delete confirmation.
    fn new(profile: Profile, confirm_delete: bool) -> Self {
        Self {
            profile,
            password: String::new(),
            confirm_delete,
            error: None,
        }
    }
}

/// The saved profiles by folder, and the form that edits one of them.
pub struct ProfileManager {
    profiles: Vec<Profile>,
    selected: Option<i64>,
    form: Option<Form>,
    error: Option<String>,
}

impl ProfileManager {
    /// The manager over the profiles already in the store.
    pub fn new(profiles: Vec<Profile>) -> Self {
        Self {
            profiles,
            selected: None,
            form: None,
            error: None,
        }
    }

    /// Replace the list, as the app does after a save or a delete wrote to the store.
    pub fn set_profiles(&mut self, profiles: Vec<Profile>) {
        self.profiles = profiles;
    }

    /// Show why the last action failed (keychain, connect), `None` to clear that message.
    pub fn set_error(&mut self, error: Option<String>) {
        self.error = error;
    }

    /// Show the list and the form side by side; `Some(action)` for what the user asked for.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<ProfileAction> {
        ui.columns(2, |columns| {
            let from_list = self.show_list(&mut columns[0]);
            let from_form = self.show_form(&mut columns[1]);
            from_list.or(from_form)
        })
    }

    /// The grouped list, the buttons under it, and the failure of the last action.
    fn show_list(&mut self, ui: &mut egui::Ui) -> Option<ProfileAction> {
        let mut connect: Option<Profile> = None;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let selected = &mut self.selected;
                for (folder, profiles) in grouped(&self.profiles) {
                    egui::CollapsingHeader::new(folder)
                        .default_open(true)
                        .show(ui, |ui| {
                            for profile in profiles {
                                let row = ui
                                    .horizontal(|ui| {
                                        let name = ui.selectable_label(
                                            *selected == profile.id,
                                            &profile.name,
                                        );
                                        let color = environment_color(profile.environment);
                                        ui.colored_label(color, profile.environment.label());
                                        if profile.cfg.read_only {
                                            ui.weak("RO");
                                        }
                                        name
                                    })
                                    .inner;

                                if row.clicked() {
                                    *selected = profile.id;
                                }
                                if row.double_clicked() {
                                    connect = Some(profile.clone());
                                }
                            }
                        });
                }
            });

        ui.separator();
        let selected = self.selected;
        let selected_exists =
            selected.is_some() && self.profiles.iter().any(|profile| profile.id == selected);
        let form_open = self.form.is_some();

        ui.horizontal(|ui| {
            if ui
                .add_enabled(!form_open, egui::Button::new("New"))
                .clicked()
            {
                self.form = Some(Form::new(new_profile(), false));
            }
            if ui
                .add_enabled(selected_exists && !form_open, egui::Button::new("Edit"))
                .clicked()
            {
                self.open_form(false);
            }
            if ui
                .add_enabled(selected_exists, egui::Button::new("Delete"))
                .clicked()
            {
                self.open_form(true);
            }
            if ui
                .add_enabled(selected_exists, egui::Button::new("Connect"))
                .clicked()
            {
                connect = self
                    .profiles
                    .iter()
                    .find(|profile| profile.id == selected)
                    .cloned();
            }
        });

        if let Some(error) = &self.error {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, error);
        }

        connect.map(ProfileAction::Connect)
    }

    /// Open the form on the selected profile, asking that profile's name be confirmed for a delete.
    fn open_form(&mut self, confirm_delete: bool) {
        let Some(selected) = self.selected else {
            return;
        };
        let Some(profile) = self
            .profiles
            .iter()
            .find(|profile| profile.id == Some(selected))
            .cloned()
        else {
            return;
        };
        self.form = Some(Form::new(profile, confirm_delete));
    }

    /// The form of the profile being edited; `Some(action)` for a Save or a Delete.
    fn show_form(&mut self, ui: &mut egui::Ui) -> Option<ProfileAction> {
        let Some(form) = self.form.as_mut() else {
            ui.weak("Select a profile, or press New.");
            return None;
        };

        let mut database = form.profile.cfg.database.clone().unwrap_or_default();
        let editing = form.profile.id.is_some();
        let environment = form.profile.environment;

        egui::Grid::new("profile")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                ui.label("Name");
                ui.add(
                    egui::TextEdit::singleline(&mut form.profile.name).desired_width(FIELD_WIDTH),
                );
                ui.end_row();

                ui.label("Folder");
                ui.add(
                    egui::TextEdit::singleline(&mut form.profile.folder)
                        .desired_width(FIELD_WIDTH)
                        .hint_text(NO_FOLDER),
                );
                ui.end_row();

                ui.label("Environment");
                egui::ComboBox::from_id_salt("profile-environment")
                    .selected_text(
                        egui::RichText::new(environment.label())
                            .color(environment_color(environment)),
                    )
                    .show_ui(ui, |ui| {
                        for candidate in Environment::ALL {
                            ui.selectable_value(
                                &mut form.profile.environment,
                                candidate,
                                egui::RichText::new(candidate.label())
                                    .color(environment_color(candidate)),
                            );
                        }
                    });
                ui.end_row();

                ui.label("Host");
                ui.add(
                    egui::TextEdit::singleline(&mut form.profile.cfg.host)
                        .desired_width(FIELD_WIDTH),
                );
                ui.end_row();

                ui.label("Port");
                ui.add(egui::DragValue::new(&mut form.profile.cfg.port).range(1..=65535));
                ui.end_row();

                ui.label("Database");
                ui.add(
                    egui::TextEdit::singleline(&mut database)
                        .desired_width(FIELD_WIDTH)
                        .hint_text("the login's default"),
                );
                ui.end_row();

                ui.label("User");
                ui.add(
                    egui::TextEdit::singleline(&mut form.profile.cfg.user)
                        .desired_width(FIELD_WIDTH),
                );
                ui.end_row();

                ui.label("Password");
                let mut password = egui::TextEdit::singleline(&mut form.password)
                    .password(true)
                    .desired_width(FIELD_WIDTH);
                if editing {
                    password = password.hint_text("keeps the stored password");
                }
                ui.add(password);
                ui.end_row();

                ui.checkbox(&mut form.profile.cfg.read_only, "Read only");
                ui.end_row();

                ui.checkbox(&mut form.profile.cfg.trust_cert, "Trust server certificate");
                ui.end_row();

                ui.checkbox(&mut form.profile.cfg.encrypt, "Encrypt connection");
                ui.end_row();
            });

        form.profile.cfg.database = (!database.trim().is_empty()).then_some(database);

        let mut action = None;
        let mut close = false;

        if form.confirm_delete {
            ui.horizontal(|ui| {
                ui.label(format!("Delete {}?", form.profile.name));
                if ui.button("Yes").clicked() {
                    action = form.profile.id.map(ProfileAction::Delete);
                    close = true;
                }
                if ui.button("No").clicked() {
                    form.confirm_delete = false;
                }
            });
        }

        ui.horizontal(|ui| {
            if ui.button("Save").clicked() {
                form.error = validate(&form.profile).err();
                if form.error.is_none() {
                    let password = (!form.password.is_empty()).then(|| form.password.clone());
                    action = Some(ProfileAction::Save {
                        profile: form.profile.clone(),
                        password,
                    });
                    close = true;
                }
            }
            if ui.button("Cancel").clicked() {
                close = true;
            }
        });

        if let Some(error) = &form.error {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, error);
        }

        if close {
            self.form = None;
        }
        action
    }
}

/// Profiles by folder (sorted), each folder's profiles by environment, then name.
pub fn grouped(profiles: &[Profile]) -> Vec<(&str, Vec<&Profile>)> {
    let mut sorted: Vec<&Profile> = profiles.iter().collect();
    sorted.sort_by(|a, b| {
        (&a.folder, a.environment, &a.name).cmp(&(&b.folder, b.environment, &b.name))
    });

    let mut folders: Vec<(&str, Vec<&Profile>)> = Vec::new();
    for profile in sorted {
        let folder = if profile.folder.is_empty() {
            NO_FOLDER
        } else {
            &profile.folder
        };
        match folders.last_mut() {
            Some((last, members)) if *last == folder => members.push(profile),
            _ => folders.push((folder, vec![profile])),
        }
    }
    folders
}

/// The colour the environment is drawn in: the warning a live server carries.
pub fn environment_color(env: Environment) -> egui::Color32 {
    match env {
        Environment::Local => egui::Color32::from_gray(140),
        Environment::Dev => egui::Color32::from_rgb(0, 140, 0),
        Environment::Test => egui::Color32::from_rgb(230, 210, 0),
        Environment::Acceptance => egui::Color32::from_rgb(240, 130, 0),
        Environment::Production => egui::Color32::from_rgb(210, 0, 0),
    }
}

/// A profile as the `New` form starts it: nothing filled in, the safe settings on.
fn new_profile() -> Profile {
    Profile {
        id: None,
        folder: String::new(),
        name: String::new(),
        environment: Environment::Local,
        cfg: ConnConfig {
            host: String::new(),
            port: DEFAULT_PORT,
            database: None,
            user: String::new(),
            password: String::new(),
            trust_cert: true,
            encrypt: true,
            read_only: true,
        },
    }
}

/// The first thing that stops this profile from being saved, `Ok` when nothing does.
fn validate(profile: &Profile) -> Result<(), String> {
    if profile.name.trim().is_empty() {
        return Err("Enter a name for this connection.".into());
    }
    connect::validate(&profile.cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(folder: &str, name: &str, environment: Environment) -> Profile {
        Profile {
            id: Some(1),
            folder: folder.into(),
            name: name.into(),
            environment,
            cfg: ConnConfig {
                host: "example.test".into(),
                port: 1433,
                database: None,
                user: "sa".into(),
                password: String::new(),
                trust_cert: true,
                encrypt: true,
                read_only: true,
            },
        }
    }

    // Grouping on the unsorted list, or putting the folderless profiles last, splits a folder in two
    // pieces and hides where a profile sits.
    #[test]
    fn folders_come_out_sorted_with_the_folderless_profiles_first() {
        let profiles = [
            profile("clients/beta", "b", Environment::Dev),
            profile("", "loose", Environment::Local),
            profile("clients/alpha", "a", Environment::Dev),
            profile("", "spare", Environment::Local),
        ];

        let folders = grouped(&profiles)
            .iter()
            .map(|(folder, members)| (*folder, members.len()))
            .collect::<Vec<_>>();
        assert_eq!(
            folders,
            [
                ("(no folder)", 2),
                ("clients/alpha", 1),
                ("clients/beta", 1)
            ]
        );
    }

    // Inside a folder the environments go local to prod and names sort within them: by name alone,
    // "2 prod" would open the list before "0 tst".
    #[test]
    fn profiles_in_a_folder_follow_environment_then_name() {
        let profiles = [
            profile("acerta", "2 prod", Environment::Production),
            profile("acerta", "0 tst", Environment::Test),
            profile("acerta", "4 dev", Environment::Dev),
            profile("acerta", "1 local", Environment::Local),
            profile("acerta", "3 dev", Environment::Dev),
        ];

        let names = grouped(&profiles)[0]
            .1
            .iter()
            .map(|profile| profile.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, ["1 local", "3 dev", "4 dev", "0 tst", "2 prod"]);
    }

    // The colour is the only warning before a connection opens: two environments sharing one, or a
    // swapped match arm, paints a live server in the colour of a test box.
    #[test]
    fn every_environment_is_drawn_in_its_own_colour() {
        let [local, dev, test, acceptance, production] = Environment::ALL.map(environment_color);

        assert_eq!(local.r(), local.g());
        assert_eq!(local.g(), local.b());
        assert!(local.r() > 0 && local.r() < 255, "{local:?}");
        assert!(dev.g() > dev.r() && dev.g() > dev.b(), "{dev:?}");
        assert!(
            test.r() > 200 && test.g() > 200 && test.b() < 100,
            "{test:?}"
        );
        assert!(
            acceptance.r() > 200 && acceptance.g() > 100 && acceptance.b() < 100,
            "{acceptance:?}"
        );
        assert!(
            production.r() > 200 && production.g() < 100 && production.b() < 100,
            "{production:?}"
        );

        for (index, environment) in Environment::ALL.iter().enumerate() {
            for other in &Environment::ALL[index + 1..] {
                assert_ne!(
                    environment_color(*environment),
                    environment_color(*other),
                    "{environment:?} and {other:?}"
                );
            }
        }
    }
}
