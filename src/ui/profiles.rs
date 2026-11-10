//! The connection manager: profiles by folder, their edit form, save and delete.

use crate::conn::config::ConnConfig;
use crate::store::profiles::{Environment, Kind, Profile};
use crate::ui::connect;

/// Width of the text fields in the profile form.
const FIELD_WIDTH: f32 = 240.0;

/// Port a new profile starts on: the port of a default SQL Server instance.
const DEFAULT_PORT: u16 = 1433;

/// The group of profiles saved without a folder; it sorts before every folder name.
const NO_FOLDER: &str = "(no folder)";

/// What the connection manager asks the app to do.
#[derive(Clone, PartialEq)]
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

/// Hand-written: a derived one would print the password the form typed.
impl std::fmt::Debug for ProfileAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Connect(profile) => f.debug_tuple("Connect").field(profile).finish(),
            Self::Save { profile, password } => f
                .debug_struct("Save")
                .field("profile", profile)
                .field("password", &password.as_ref().map_or("kept", |_| "***"))
                .finish(),
            Self::Delete(id) => f.debug_tuple("Delete").field(id).finish(),
        }
    }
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
            .auto_shrink([false, true])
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
        let selected_exists = self.selected_profile().is_some();
        let form_open = self.form.is_some();
        let form_on_selection = self
            .form
            .as_ref()
            .is_some_and(|form| form.profile.id == selected);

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
                .add_enabled(
                    selected_exists && (!form_open || form_on_selection),
                    egui::Button::new("Delete"),
                )
                .clicked()
            {
                self.ask_delete();
            }
            if ui
                .add_enabled(selected_exists, egui::Button::new("Connect"))
                .clicked()
            {
                connect = self.selected_profile().cloned();
            }
        });

        if let Some(error) = &self.error {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, error);
        }

        connect.map(ProfileAction::Connect)
    }

    /// The selected profile, `None` when nothing is selected or it left the list.
    fn selected_profile(&self) -> Option<&Profile> {
        let selected = self.selected?;
        self.profiles
            .iter()
            .find(|profile| profile.id == Some(selected))
    }

    /// Open the form on the selected profile, asking that name be confirmed when told to.
    fn open_form(&mut self, confirm_delete: bool) {
        let Some(profile) = self.selected_profile().cloned() else {
            return;
        };
        self.form = Some(Form::new(profile, confirm_delete));
    }

    /// Ask for a delete: on the open form when it already shows the selected profile.
    fn ask_delete(&mut self) {
        if let Some(form) = self.form.as_mut() {
            form.confirm_delete = true;
            return;
        }
        self.open_form(true);
    }

    /// The form of the profile being edited; `Some(action)` for a Save or a Delete.
    fn show_form(&mut self, ui: &mut egui::Ui) -> Option<ProfileAction> {
        let Some(form) = self.form.as_mut() else {
            ui.weak("Select a profile, or press New.");
            return None;
        };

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
                let database = form.profile.cfg.database.get_or_insert_default();
                ui.add(
                    egui::TextEdit::singleline(database)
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

                ui.checkbox(&mut form.profile.ai_local_only, "AI: local providers only");
                ui.end_row();
            });

        form.profile.cfg.database = form
            .profile
            .cfg
            .database
            .take()
            .filter(|database| !database.trim().is_empty());

        let mut saved = false;
        let mut confirmed = false;
        let mut close = false;

        if form.confirm_delete {
            ui.horizontal(|ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label("Delete");
                    ui.label(&form.profile.name);
                    ui.label("?");
                });
                if ui.button("Yes").clicked() {
                    confirmed = true;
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
                saved = form.error.is_none();
                close = saved;
            }
            if ui.button("Cancel").clicked() {
                close = true;
            }
        });

        if let Some(error) = &form.error {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, error);
        }

        if !close {
            return None;
        }
        let form = self.form.take()?;
        if confirmed {
            return form.profile.id.map(ProfileAction::Delete);
        }
        saved.then(|| ProfileAction::Save {
            profile: form.profile,
            password: (!form.password.is_empty()).then_some(form.password),
        })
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
        ai_local_only: false,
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
        kind: Kind::Mssql,
        color: None,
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
            ai_local_only: false,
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
            kind: Kind::Mssql,
            color: None,
        }
    }

    /// One frame of the manager: the action it asks for and the shapes it drew.
    fn frame(
        manager: &mut ProfileManager,
        ctx: &egui::Context,
        events: impl IntoIterator<Item = egui::Event>,
    ) -> (Option<ProfileAction>, Vec<egui::epaint::ClippedShape>) {
        let input = egui::RawInput {
            events: events.into_iter().collect(),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 800.0),
            )),
            ..Default::default()
        };
        let mut action = None;
        let mut output = ctx.run_ui(input, |ui| action = manager.show(ui));
        output.textures_delta.clear();
        (action, output.shapes)
    }

    /// Press and release at `pos`: one click on whatever is drawn there.
    fn click(pos: egui::Pos2) -> [egui::Event; 3] {
        [
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    /// The middle of the button, or row, whose text is `label`.
    fn center(shapes: &[egui::epaint::ClippedShape], label: &str) -> egui::Pos2 {
        shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == label => {
                    Some(text.pos + text.galley.rect.center().to_vec2())
                }
                _ => None,
            })
            .expect("label is drawn")
    }

    /// Press the button, or select the row, whose text is `label`.
    fn press(
        manager: &mut ProfileManager,
        ctx: &egui::Context,
        label: &str,
    ) -> Option<ProfileAction> {
        let (_, shapes) = frame(manager, ctx, []);
        frame(manager, ctx, click(center(&shapes, label))).0
    }

    /// A profile as it comes back from the store, with its id.
    fn saved(id: i64, name: &str) -> Profile {
        Profile {
            id: Some(id),
            ..profile("", name, Environment::Acceptance)
        }
    }

    // Grouping the unsorted list, or putting the folderless profiles last, splits a folder in two pieces.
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

    // Inside a folder the environments go local to prod: by name alone "2 prod" opens the list.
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

    // The colour is the only warning before a connection opens: a shared or swapped colour hides a live server.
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

    // a derived Debug would print the typed password into a log, a panic or an assert_eq! failure.
    #[test]
    fn a_debug_of_a_save_never_prints_the_password() {
        let action = ProfileAction::Save {
            profile: profile("", "acerta", Environment::Acceptance),
            password: Some("secret".into()),
        };
        let debug = format!("{action:?}");
        assert!(!debug.contains("secret"), "{debug}");
        assert!(debug.contains("***"), "{debug}");
    }

    // an action leaking every frame, e.g. a click guard dropped, reconnects or resaves continuously.
    #[test]
    fn a_frame_without_a_press_asks_for_nothing() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(vec![profile("", "acerta", Environment::Acceptance)]);
        assert_eq!(frame(&mut manager, &ctx, []).0, None);

        press(&mut manager, &ctx, "acerta");
        press(&mut manager, &ctx, "Edit");
        assert_eq!(frame(&mut manager, &ctx, []).0, None);
    }

    // read_only defaulting to off, or the defaults coming from ConnConfig::default(), opens a live server writable;
    // an AI flag on from the start sends a half-filled profile's schema to a local model nobody asked for.
    #[test]
    fn new_starts_read_only_on_the_local_port() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(Vec::new());

        assert_eq!(press(&mut manager, &ctx, "New"), None);
        let form = manager.form.as_ref().expect("New opens a form");
        assert_eq!(
            form.profile,
            Profile {
                id: None,
                folder: String::new(),
                name: String::new(),
                environment: Environment::Local,
                ai_local_only: false,
                cfg: ConnConfig {
                    host: String::new(),
                    port: 1433,
                    database: None,
                    user: String::new(),
                    password: String::new(),
                    trust_cert: true,
                    encrypt: true,
                    read_only: true,
                },
                kind: Kind::Mssql,
                color: None,
            }
        );
        assert!(form.password.is_empty());
    }

    // a Save that carries Some("") for an untouched password field overwrites the keychain entry with nothing.
    #[test]
    fn an_edit_keeps_the_stored_password_and_a_typed_one_replaces_it() {
        let ctx = egui::Context::default();
        let stored = profile("clients", "acerta", Environment::Acceptance);
        let mut manager = ProfileManager::new(vec![stored.clone()]);

        press(&mut manager, &ctx, "acerta");
        press(&mut manager, &ctx, "Edit");
        assert_eq!(
            manager.form.as_ref().expect("Edit opens the form").password,
            ""
        );
        assert_eq!(
            press(&mut manager, &ctx, "Save"),
            Some(ProfileAction::Save {
                profile: stored,
                password: None,
            })
        );
        assert!(
            manager.form.is_none(),
            "the form closes with its password field"
        );

        press(&mut manager, &ctx, "acerta");
        press(&mut manager, &ctx, "Edit");
        manager.form.as_mut().expect("Edit opens the form").password = "secret".into();
        let action = press(&mut manager, &ctx, "Save");
        let Some(ProfileAction::Save { password, .. }) = action else {
            panic!("Save asks for a save");
        };
        assert_eq!(password.as_deref(), Some("secret"));
    }

    // a checkbox bound to a copy the save never reads, or one left out of the form, keeps sending a
    // sensitive profile's schema to a cloud model whatever the user ticked.
    #[test]
    fn the_form_toggles_the_local_only_flag_into_the_saved_profile() {
        let ctx = egui::Context::default();
        let stored = profile("clients", "acerta", Environment::Acceptance);
        let mut manager = ProfileManager::new(vec![stored.clone()]);

        press(&mut manager, &ctx, "acerta");
        press(&mut manager, &ctx, "Edit");
        let (_, shapes) = frame(&mut manager, &ctx, []);
        let flag = center(&shapes, "AI: local providers only");
        assert_eq!(
            frame(&mut manager, &ctx, click(flag)).0,
            None,
            "ticking the box saves nothing by itself"
        );
        assert!(
            manager
                .form
                .as_ref()
                .expect("the form stays open")
                .profile
                .ai_local_only
        );
        assert_eq!(
            press(&mut manager, &ctx, "Save"),
            Some(ProfileAction::Save {
                profile: Profile {
                    ai_local_only: true,
                    ..stored
                },
                password: None,
            })
        );
    }

    // is_empty() without trim lets a profile named only with spaces into the store.
    #[test]
    fn a_blank_name_is_not_saved() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(vec![profile("", "   ", Environment::Dev)]);
        manager.selected = Some(1);

        press(&mut manager, &ctx, "Edit");
        assert_eq!(press(&mut manager, &ctx, "Save"), None);
        assert_eq!(
            manager
                .form
                .as_ref()
                .expect("the form stays open")
                .error
                .as_deref(),
            Some("Enter a name for this connection.")
        );
    }

    // dropping the connect::validate call saves a profile that cannot connect.
    #[test]
    fn a_named_profile_without_a_host_is_not_saved() {
        let ctx = egui::Context::default();
        let mut unusable = profile("", "acerta", Environment::Dev);
        unusable.cfg.host = String::new();
        let mut manager = ProfileManager::new(vec![unusable]);
        manager.selected = Some(1);

        press(&mut manager, &ctx, "Edit");
        assert_eq!(press(&mut manager, &ctx, "Save"), None);
        assert_eq!(
            manager
                .form
                .as_ref()
                .expect("the form stays open")
                .error
                .as_deref(),
            Some("Enter a host name or address.")
        );
    }

    // Connect must take the selected profile: the first in the list opens another server.
    #[test]
    fn connect_asks_for_the_selected_profile() {
        let ctx = egui::Context::default();
        let first = saved(1, "alpha");
        let second = saved(2, "beta");
        let mut manager = ProfileManager::new(vec![first, second.clone()]);

        assert_eq!(
            press(&mut manager, &ctx, "Connect"),
            None,
            "nothing selected"
        );
        press(&mut manager, &ctx, "beta");
        assert_eq!(
            press(&mut manager, &ctx, "Connect"),
            Some(ProfileAction::Connect(second))
        );
    }

    // the row is the one-click way in: a dropped double_clicked branch leaves it dead.
    #[test]
    fn a_double_click_on_a_row_connects_it() {
        let ctx = egui::Context::default();
        let stored = saved(1, "acerta");
        let mut manager = ProfileManager::new(vec![stored.clone()]);

        let (_, shapes) = frame(&mut manager, &ctx, []);
        let row = center(&shapes, "acerta");
        assert_eq!(
            frame(&mut manager, &ctx, click(row)).0,
            None,
            "the first click only selects"
        );
        assert_eq!(
            frame(&mut manager, &ctx, click(row)).0,
            Some(ProfileAction::Connect(stored))
        );
    }

    // ask_delete confirms on the open form: rebuilding it throws away what was typed there.
    #[test]
    fn delete_confirms_on_the_open_form_and_keeps_its_fields() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(vec![saved(1, "acerta")]);

        press(&mut manager, &ctx, "acerta");
        press(&mut manager, &ctx, "Edit");
        manager
            .form
            .as_mut()
            .expect("Edit opens the form")
            .profile
            .name = "renamed".into();

        assert_eq!(press(&mut manager, &ctx, "Delete"), None);
        let form = manager.form.as_ref().expect("the form stays open");
        assert_eq!(form.profile.name, "renamed");
        assert!(form.confirm_delete);
    }

    // Delete stays off while a form shows another profile: it would ask to delete the selected one.
    #[test]
    fn delete_stays_off_while_another_profiles_form_is_open() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(vec![saved(1, "acerta")]);

        press(&mut manager, &ctx, "acerta");
        press(&mut manager, &ctx, "New");
        assert_eq!(press(&mut manager, &ctx, "Delete"), None);
        assert!(
            !manager
                .form
                .as_ref()
                .expect("the New form stays open")
                .confirm_delete
        );
    }

    // a Delete that acts on the button press removes a profile, and its keychain entry, without asking.
    #[test]
    fn delete_asks_before_it_removes_the_profile() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(vec![profile("", "acerta", Environment::Acceptance)]);

        press(&mut manager, &ctx, "acerta");
        assert_eq!(
            press(&mut manager, &ctx, "Delete"),
            None,
            "the button only asks"
        );
        assert!(
            manager
                .form
                .as_ref()
                .expect("the form opens on the selected profile")
                .confirm_delete
        );
        assert_eq!(
            press(&mut manager, &ctx, "Yes"),
            Some(ProfileAction::Delete(1))
        );
    }

    // a No that still returns Delete, or that closes the form without clearing the flag, deletes on the next Yes.
    #[test]
    fn no_in_the_confirmation_removes_nothing() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(vec![profile("", "acerta", Environment::Acceptance)]);

        press(&mut manager, &ctx, "acerta");
        press(&mut manager, &ctx, "Delete");
        assert_eq!(press(&mut manager, &ctx, "No"), None);
        assert!(
            !manager
                .form
                .as_ref()
                .expect("the form stays open")
                .confirm_delete
        );
    }
}
