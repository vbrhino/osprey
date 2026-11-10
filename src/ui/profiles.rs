//! The connection manager: profiles by folder, their edit form, save and delete.

use crate::conn::config::ConnConfig;
use crate::store::profiles::{Environment, Kind, Profile};
use crate::ui::connect;
use crate::ui::theme;

/// Width of the text fields in the profile form.
const FIELD_WIDTH: f32 = 240.0;

/// The group of profiles saved without a folder; it sorts before every folder name.
const NO_FOLDER: &str = "(no folder)";

/// The form of a profile that is not in the store yet.
const NEW_CONNECTION: &str = "New connection";

/// The form of a profile that is already in the store.
const EDIT_CONNECTION: &str = "Edit connection";

/// The kind a SQL Server profile is shown as.
const MSSQL: &str = "SQL Server";

/// The kind a Redis profile is shown as.
const REDIS: &str = "Redis";

/// The button that hands the pill colour back to the environment.
const DEFAULT_COLOUR: &str = "Default";

/// The modal holding the form: one for the app, so its fields survive the frames it stays open.
const FORM: &str = "profile-form";

/// The highest database index a Redis server numbers its databases up to.
const LAST_DATABASE_INDEX: u8 = 15;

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

/// What the profile form answered.
#[derive(Clone, PartialEq)]
pub enum FormAction {
    /// Write this profile, and its password only when the form typed a new one.
    Save {
        profile: Profile,
        password: Option<String>,
    },
    /// Leave the profile as it is and close the form.
    Cancel,
}

/// Hand-written: a derived one would print the password the form typed.
impl std::fmt::Debug for FormAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Save { profile, password } => f
                .debug_struct("Save")
                .field("profile", profile)
                .field("password", &password.as_ref().map_or("kept", |_| "***"))
                .finish(),
            Self::Cancel => f.write_str("Cancel"),
        }
    }
}

/// The form of one profile: its fields, its pill colour, and Save or Cancel.
pub struct ProfileForm {
    profile: Profile,
    /// The password typed in this form; empty keeps the stored one.
    password: String,
    /// The database field as it is typed; empty saves no database, the server's default.
    database: String,
    /// Why the last Save was refused.
    error: Option<String>,
}

impl ProfileForm {
    /// A form on `profile`, without a typed password and without an error.
    pub fn new(profile: Profile) -> Self {
        let database = profile.cfg.database.clone().unwrap_or_default();
        Self {
            profile,
            password: String::new(),
            database,
            error: None,
        }
    }

    /// Show the form as a modal window; `Some(action)` for Save or Cancel, `None` while it stays open.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<FormAction> {
        let modal = egui::Modal::new(egui::Id::unique(FORM)).show(ctx, |ui| self.draw(ui));
        match modal.inner {
            Some(action) => Some(action),
            None if modal.should_close() => Some(FormAction::Cancel),
            None => None,
        }
    }

    /// The fields, the colour and its preview, and the two buttons.
    fn draw(&mut self, ui: &mut egui::Ui) -> Option<FormAction> {
        let editing = self.profile.id.is_some();
        let redis = self.profile.kind == Kind::Redis;
        ui.heading(if editing {
            EDIT_CONNECTION
        } else {
            NEW_CONNECTION
        });

        egui::Grid::new("profile")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                ui.label("Name");
                ui.add(
                    egui::TextEdit::singleline(&mut self.profile.name).desired_width(FIELD_WIDTH),
                );
                ui.end_row();

                ui.label("Folder");
                ui.add(
                    egui::TextEdit::singleline(&mut self.profile.folder)
                        .desired_width(FIELD_WIDTH)
                        .hint_text(NO_FOLDER),
                );
                ui.end_row();

                ui.label("Kind");
                let previous = self.profile.kind;
                egui::ComboBox::from_id_salt("profile-kind")
                    .selected_text(kind_label(self.profile.kind))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.profile.kind, Kind::Mssql, MSSQL);
                        ui.selectable_value(&mut self.profile.kind, Kind::Redis, REDIS);
                    });
                if self.profile.kind != previous {
                    self.profile.cfg.port =
                        switched_port(self.profile.cfg.port, previous, self.profile.kind);
                }
                ui.end_row();

                ui.label("Environment");
                egui::ComboBox::from_id_salt("profile-environment")
                    .selected_text(
                        egui::RichText::new(self.profile.environment.label())
                            .color(environment_color(self.profile.environment)),
                    )
                    .show_ui(ui, |ui| {
                        for candidate in Environment::ALL {
                            ui.selectable_value(
                                &mut self.profile.environment,
                                candidate,
                                egui::RichText::new(candidate.label())
                                    .color(environment_color(candidate)),
                            );
                        }
                    });
                ui.end_row();

                ui.label("Host");
                ui.add(
                    egui::TextEdit::singleline(&mut self.profile.cfg.host)
                        .desired_width(FIELD_WIDTH),
                );
                ui.end_row();

                ui.label("Port");
                ui.add(egui::DragValue::new(&mut self.profile.cfg.port).range(1..=65535));
                ui.end_row();

                ui.label(if redis { "Database index" } else { "Database" });
                ui.add(
                    egui::TextEdit::singleline(&mut self.database)
                        .desired_width(FIELD_WIDTH)
                        .hint_text(if redis { "0" } else { "the login's default" }),
                );
                ui.end_row();
                ui.label(if redis {
                    "User (ACL, optional)"
                } else {
                    "User"
                });
                ui.add(
                    egui::TextEdit::singleline(&mut self.profile.cfg.user)
                        .desired_width(FIELD_WIDTH),
                );
                ui.end_row();

                ui.label("Password");
                let mut password = egui::TextEdit::singleline(&mut self.password)
                    .password(true)
                    .desired_width(FIELD_WIDTH);
                if editing {
                    password = password.hint_text("keeps the stored password");
                }
                ui.add(password);
                ui.end_row();

                ui.checkbox(&mut self.profile.cfg.read_only, "Read only");
                ui.end_row();

                ui.checkbox(&mut self.profile.cfg.trust_cert, "Trust server certificate");
                ui.end_row();

                ui.checkbox(&mut self.profile.cfg.encrypt, "Encrypt connection");
                ui.end_row();

                ui.checkbox(&mut self.profile.ai_local_only, "AI: local providers only");
                ui.end_row();

                ui.label("Colour");
                ui.horizontal(|ui| {
                    let mut swatch = self
                        .profile
                        .color
                        .unwrap_or_else(|| environment_rgb(self.profile.environment));
                    if egui::color_picker::color_edit_button_srgb(ui, &mut swatch).changed() {
                        self.profile.color = Some(swatch);
                    }
                    if ui.button(DEFAULT_COLOUR).clicked() {
                        self.profile.color = None;
                    }
                    theme::pill(
                        ui,
                        self.profile.environment.label(),
                        profile_color(&self.profile),
                    );
                });
                ui.end_row();
            });

        let mut answer = None;
        ui.horizontal(|ui| {
            if ui.button("Save").clicked() {
                let typed = self.database.trim().to_owned();
                self.profile.cfg.database = (!typed.is_empty()).then_some(typed);
                self.error = validate(&self.profile).err();
                if self.error.is_none() {
                    answer = Some(FormAction::Save {
                        profile: self.profile.clone(),
                        password: (!self.password.is_empty()).then(|| self.password.clone()),
                    });
                }
            }
            if ui.button("Cancel").clicked() {
                answer = Some(FormAction::Cancel);
            }
        });

        if let Some(error) = &self.error {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, error);
        }
        answer
    }
}

/// The port a profile of this kind starts on.
fn default_port(kind: Kind) -> u16 {
    match kind {
        Kind::Mssql => 1433,
        Kind::Redis => 6379,
    }
}

/// The port after a switch to `to`: the new kind's default while the port still was the old kind's,
/// the typed port once the user put a number there themselves.
fn switched_port(port: u16, from: Kind, to: Kind) -> u16 {
    if port == default_port(from) {
        default_port(to)
    } else {
        port
    }
}

/// The kind as the form names it.
fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Mssql => MSSQL,
        Kind::Redis => REDIS,
    }
}

/// The saved profiles by folder, and the form that edits one of them.
pub struct ProfileManager {
    profiles: Vec<Profile>,
    selected: Option<i64>,
    form: Option<ProfileForm>,
    error: Option<String>,
    /// The profile whose delete is being asked about.
    confirm_delete: Option<i64>,
}

impl ProfileManager {
    /// The manager over the profiles already in the store.
    pub fn new(profiles: Vec<Profile>) -> Self {
        Self {
            profiles,
            selected: None,
            form: None,
            error: None,
            confirm_delete: None,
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

    /// Show the list and, while a profile is being edited, its form; `Some(action)` for what was asked.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<ProfileAction> {
        let from_list = self.show_list(ui);
        let answered = self.form.as_mut().and_then(|form| form.show(ui.ctx()));
        let from_form = match answered {
            Some(FormAction::Save { profile, password }) => {
                self.form = None;
                Some(ProfileAction::Save { profile, password })
            }
            Some(FormAction::Cancel) => {
                self.form = None;
                None
            }
            None => None,
        };
        from_list.or(from_form)
    }

    /// The grouped list and the buttons under it; the form is a modal of its own.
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
                                        ui.colored_label(
                                            profile_color(profile),
                                            profile.environment.label(),
                                        );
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

        ui.horizontal(|ui| {
            if ui
                .add_enabled(!form_open, egui::Button::new("New"))
                .clicked()
            {
                self.form = Some(ProfileForm::new(new_profile()));
            }
            if ui
                .add_enabled(selected_exists && !form_open, egui::Button::new("Edit"))
                .clicked()
            {
                self.open_form();
            }
            if ui
                .add_enabled(selected_exists && !form_open, egui::Button::new("Delete"))
                .clicked()
            {
                self.confirm_delete = selected;
            }
            if ui
                .add_enabled(selected_exists, egui::Button::new("Connect"))
                .clicked()
            {
                connect = self.selected_profile().cloned();
            }
        });

        let asked = self.show_delete_question(ui);

        if let Some(error) = &self.error {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, error);
        }

        asked.or(connect.map(ProfileAction::Connect))
    }

    /// The delete question under the buttons, and the delete a `Yes` confirms.
    fn show_delete_question(&mut self, ui: &mut egui::Ui) -> Option<ProfileAction> {
        let asked = self.confirm_delete?;
        let Some(name) = self
            .profiles
            .iter()
            .find(|profile| profile.id == Some(asked))
            .map(|profile| profile.name.clone())
        else {
            self.confirm_delete = None;
            return None;
        };

        let mut answer: Option<Option<i64>> = None;
        ui.horizontal(|ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label("Delete");
                ui.label(&name);
                ui.label("?");
            });
            if ui.button("Yes").clicked() {
                answer = Some(Some(asked));
            }
            if ui.button("No").clicked() {
                answer = Some(None);
            }
        });

        let answer = answer?;
        self.confirm_delete = None;
        answer.map(ProfileAction::Delete)
    }

    /// The selected profile, `None` when nothing is selected or it left the list.
    fn selected_profile(&self) -> Option<&Profile> {
        let selected = self.selected?;
        self.profiles
            .iter()
            .find(|profile| profile.id == Some(selected))
    }

    /// Open the form on the selected profile.
    fn open_form(&mut self) {
        if let Some(profile) = self.selected_profile().cloned() {
            self.form = Some(ProfileForm::new(profile));
        }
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
    let [red, green, blue] = environment_rgb(env);
    egui::Color32::from_rgb(red, green, blue)
}

/// The colour of a profile's pill: the one it carries, else the one its environment warns with.
pub fn profile_color(profile: &Profile) -> egui::Color32 {
    profile.color.map_or_else(
        || environment_color(profile.environment),
        |[red, green, blue]| egui::Color32::from_rgb(red, green, blue),
    )
}

/// The environment colour as the three bytes a profile stores.
fn environment_rgb(env: Environment) -> [u8; 3] {
    match env {
        Environment::Local => [0x8a, 0x8f, 0x98],
        Environment::Dev => [0x3f, 0xb9, 0x50],
        Environment::Test => [0xe3, 0xb3, 0x41],
        Environment::Acceptance => [0xf0, 0x88, 0x3e],
        Environment::Production => [0xf8, 0x51, 0x49],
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
            port: default_port(Kind::Mssql),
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
    if profile.kind == Kind::Redis {
        return validate_redis(&profile.cfg);
    }
    connect::validate(&profile.cfg)
}

/// What a Redis connection needs to be worth saving: an address to knock on, and a database the
/// server has an index for. Its user stays optional: the default ACL user has no name.
fn validate_redis(cfg: &ConnConfig) -> Result<(), String> {
    if cfg.host.trim().is_empty() {
        return Err("Enter a host name or address.".into());
    }
    if cfg.port == 0 {
        return Err("Enter a port between 1 and 65535.".into());
    }
    let index = match cfg.database.as_deref().map(str::trim) {
        Some(database) if !database.is_empty() => database,
        _ => return Ok(()),
    };
    match index.parse::<u8>() {
        Ok(index) if index <= LAST_DATABASE_INDEX => Ok(()),
        _ => Err(format!(
            "Enter a database index between 0 and {}.",
            LAST_DATABASE_INDEX
        )),
    }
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

    /// A profile as it comes back from the store, with its id.
    fn saved(id: i64, name: &str) -> Profile {
        Profile {
            id: Some(id),
            ..profile("", name, Environment::Acceptance)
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
            predicted_dt: 0.1,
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

    /// Select `name` and open its form, then let the modal fade in: its first frames are translucent.
    fn editing(manager: &mut ProfileManager, ctx: &egui::Context, name: &str) {
        press(manager, ctx, name);
        press(manager, ctx, "Edit");
        settle(manager, ctx);
    }

    /// Frames without a press, enough for a window that just opened to draw at full strength.
    fn settle(manager: &mut ProfileManager, ctx: &egui::Context) {
        for _ in 0..3 {
            frame(manager, ctx, []);
        }
    }

    /// Every text drawn in this frame.
    fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<&str> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text()),
                _ => None,
            })
            .collect()
    }

    /// Whether a border is drawn in `color`: the pill preview is the only one in the form.
    fn framed_in(shapes: &[egui::epaint::ClippedShape], color: egui::Color32) -> bool {
        shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => rect.stroke.color == color,
            _ => false,
        })
    }

    /// The form of the profile being edited.
    fn form(manager: &ProfileManager) -> &ProfileForm {
        manager.form.as_ref().expect("the form is open")
    }

    /// Click the empty field hinted `hint` and type `text` into it: the database field of a SQL
    /// Server form is hinted "the login's default", of a Redis one "0".
    fn type_in(manager: &mut ProfileManager, ctx: &egui::Context, hint: &str, text: &str) {
        let (_, shapes) = frame(manager, ctx, []);
        frame(manager, ctx, click(center(&shapes, hint)));
        let typed: Vec<egui::Event> = text
            .chars()
            .map(|letter| egui::Event::Text(letter.to_string()))
            .collect();
        frame(manager, ctx, typed);
    }

    /// The Escape key: the way a modal is told to leave the profile alone.
    fn escape() -> [egui::Event; 1] {
        [egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            modifiers: egui::Modifiers::NONE,
            repeat: false,
            pressed: true,
        }]
    }

    /// Open the Kind selector, whose button reads `from`, and pick the entry `to`.
    fn pick_kind(manager: &mut ProfileManager, ctx: &egui::Context, from: &str, to: &str) {
        let (_, shapes) = frame(manager, ctx, []);
        frame(manager, ctx, click(center(&shapes, from)));
        let (_, shapes) = frame(manager, ctx, []);
        frame(manager, ctx, click(center(&shapes, to)));
    }

    /// The middle of the first text that starts with `start`.
    fn center_from(shapes: &[egui::epaint::ClippedShape], start: &str) -> egui::Pos2 {
        shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text().starts_with(start) => {
                    Some(text.pos + text.galley.rect.center().to_vec2())
                }
                _ => None,
            })
            .expect("text is drawn")
    }

    /// The middle of the swatch filled with `color`: the colour picker's button.
    fn swatch(shapes: &[egui::epaint::ClippedShape], color: egui::Color32) -> egui::Pos2 {
        shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == color => Some(rect.rect.center()),
                _ => None,
            })
            .expect("the swatch is drawn")
    }

    /// Press at `pos`, pull `dx` pixels to the right over the frames, let go: a DragValue drag.
    fn drag(manager: &mut ProfileManager, ctx: &egui::Context, pos: egui::Pos2, dx: f32) {
        let press = egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        frame(manager, ctx, [egui::Event::PointerMoved(pos), press]);
        for step in 1..=4 {
            let pulled = pos + egui::vec2(dx * step as f32 / 4.0, 0.0);
            frame(manager, ctx, [egui::Event::PointerMoved(pulled)]);
        }
        let pulled = pos + egui::vec2(dx, 0.0);
        frame(
            manager,
            ctx,
            [egui::Event::PointerButton {
                pos: pulled,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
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

    // A palette that drifts, or two environments sharing a colour, hides the warning a live server carries.
    #[test]
    fn every_environment_is_drawn_in_its_own_colour() {
        assert_eq!(
            Environment::ALL.map(environment_color),
            [
                egui::Color32::from_rgb(0x8a, 0x8f, 0x98),
                egui::Color32::from_rgb(0x3f, 0xb9, 0x50),
                egui::Color32::from_rgb(0xe3, 0xb3, 0x41),
                egui::Color32::from_rgb(0xf0, 0x88, 0x3e),
                egui::Color32::from_rgb(0xf8, 0x51, 0x49),
            ]
        );
    }

    // A pill that always follows the environment hides the colour the user picked; one that always
    // reads the stored colour shows a stale swatch for a profile that has none.
    #[test]
    fn a_profile_without_a_colour_follows_its_environment() {
        let mut profile = profile("", "acerta", Environment::Test);
        assert_eq!(
            profile_color(&profile),
            environment_color(Environment::Test)
        );

        profile.color = Some([0x12, 0x34, 0x56]);
        assert_eq!(
            profile_color(&profile),
            egui::Color32::from_rgb(0x12, 0x34, 0x56)
        );
    }

    // a derived Debug would print the typed password into a log, a panic or an assert_eq! failure.
    #[test]
    fn a_debug_of_a_save_never_prints_the_password() {
        let stored = profile("", "acerta", Environment::Acceptance);
        let debug = format!(
            "{:?} {:?}",
            ProfileAction::Save {
                profile: stored.clone(),
                password: Some("secret".into()),
            },
            FormAction::Save {
                profile: stored,
                password: Some("secret".into()),
            }
        );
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

    // read_only defaulting to off, or the defaults coming from ConnConfig::default(), opens a live
    // server writable; an AI flag on from the start sends a half-filled profile's schema to a model
    // nobody asked for.
    #[test]
    fn new_starts_read_only_on_the_local_port() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(Vec::new());

        assert_eq!(press(&mut manager, &ctx, "New"), None);
        assert_eq!(
            form(&manager).profile,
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
        assert!(form(&manager).password.is_empty());
    }

    // a Save that carries Some("") for an untouched password field overwrites the keychain entry with nothing.
    #[test]
    fn an_edit_keeps_the_stored_password_and_a_typed_one_replaces_it() {
        let ctx = egui::Context::default();
        let stored = profile("clients", "acerta", Environment::Acceptance);
        let mut manager = ProfileManager::new(vec![stored.clone()]);

        editing(&mut manager, &ctx, "acerta");
        assert_eq!(form(&manager).password, "");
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

        editing(&mut manager, &ctx, "acerta");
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

        editing(&mut manager, &ctx, "acerta");
        let (_, shapes) = frame(&mut manager, &ctx, []);
        let flag = center(&shapes, "AI: local providers only");
        assert_eq!(
            frame(&mut manager, &ctx, click(flag)).0,
            None,
            "ticking the box saves nothing by itself"
        );
        assert!(form(&manager).profile.ai_local_only);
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
            form(&manager).error.as_deref(),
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
            form(&manager).error.as_deref(),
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
        assert_eq!(manager.confirm_delete, Some(1));
        assert_eq!(
            press(&mut manager, &ctx, "Yes"),
            Some(ProfileAction::Delete(1))
        );
        assert_eq!(manager.confirm_delete, None, "the question is answered");
    }

    // a No that still returns Delete, or that leaves the question standing, deletes on the next Yes.
    #[test]
    fn no_in_the_confirmation_removes_nothing() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(vec![profile("", "acerta", Environment::Acceptance)]);

        press(&mut manager, &ctx, "acerta");
        press(&mut manager, &ctx, "Delete");
        assert_eq!(press(&mut manager, &ctx, "No"), None);
        assert_eq!(manager.confirm_delete, None);
    }

    // a form drawn as a plain window lets a click behind it pick another profile while its fields are open.
    #[test]
    fn the_form_covers_the_list_it_came_from() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(vec![saved(1, "acerta"), saved(2, "beta")]);
        editing(&mut manager, &ctx, "acerta");

        let (_, shapes) = frame(&mut manager, &ctx, []);
        frame(&mut manager, &ctx, click(center(&shapes, "beta")));
        assert_eq!(manager.selected, Some(1), "the list takes no click");
    }

    // a kind switch that always rewrites the port throws away a typed one; one that never does
    // leaves a Redis profile knocking on the SQL Server port.
    #[test]
    fn the_kind_selector_moves_a_default_port_and_keeps_a_typed_one() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(Vec::new());
        press(&mut manager, &ctx, "New");
        settle(&mut manager, &ctx);

        pick_kind(&mut manager, &ctx, MSSQL, REDIS);
        assert_eq!(form(&manager).profile.kind, Kind::Redis);
        assert_eq!(form(&manager).profile.cfg.port, 6379);

        pick_kind(&mut manager, &ctx, REDIS, MSSQL);
        assert_eq!(form(&manager).profile.cfg.port, 1433);

        manager
            .form
            .as_mut()
            .expect("the form stays open")
            .profile
            .cfg
            .port = 14_330;
        pick_kind(&mut manager, &ctx, MSSQL, REDIS);
        assert_eq!(form(&manager).profile.cfg.port, 14_330);
    }

    // the switch belongs to the form, saved profile included: a saved Redis profile that turns into
    // a SQL Server one on 6379 connects to nothing.
    #[test]
    fn a_saved_profile_switches_its_default_port_with_its_kind() {
        let ctx = egui::Context::default();
        let mut cache = saved(1, "cache");
        cache.kind = Kind::Redis;
        cache.cfg.port = 6379;
        let mut manager = ProfileManager::new(vec![cache]);
        editing(&mut manager, &ctx, "cache");

        pick_kind(&mut manager, &ctx, REDIS, MSSQL);
        assert_eq!(form(&manager).profile.cfg.port, 1433);
    }

    // a Cancel that leaves the form open, or one that answers with a Save, keeps a half-edited
    // profile on screen; the same for the Escape and the click outside the modal.
    #[test]
    fn cancel_and_escape_close_the_form_without_saving() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(vec![saved(1, "acerta")]);
        editing(&mut manager, &ctx, "acerta");
        manager
            .form
            .as_mut()
            .expect("the form is open")
            .profile
            .name = "renamed".into();
        assert_eq!(press(&mut manager, &ctx, "Cancel"), None);
        assert!(manager.form.is_none(), "Cancel closes the form");

        editing(&mut manager, &ctx, "acerta");
        manager
            .form
            .as_mut()
            .expect("the form is open")
            .profile
            .name = "renamed".into();
        assert_eq!(frame(&mut manager, &ctx, escape()).0, None);
        assert!(manager.form.is_none(), "Escape closes the form");
    }

    // Redis labels left as "Database" and "User" send the user after a name Redis numbers, and after
    // a login its default ACL user does not have.
    #[test]
    fn a_redis_form_names_the_index_and_the_acl_user() {
        let ctx = egui::Context::default();
        let mut cache = saved(1, "cache");
        cache.kind = Kind::Redis;
        let mut manager = ProfileManager::new(vec![cache]);
        editing(&mut manager, &ctx, "cache");

        let (_, shapes) = frame(&mut manager, &ctx, []);
        let drawn = texts(&shapes);
        for label in [
            "Database index",
            "User (ACL, optional)",
            "Trust server certificate",
            "Encrypt connection",
        ] {
            assert!(drawn.contains(&label), "{label} is missing");
        }

        let mut manager = ProfileManager::new(vec![saved(2, "acerta")]);
        editing(&mut manager, &ctx, "acerta");
        let (_, shapes) = frame(&mut manager, &ctx, []);
        let drawn = texts(&shapes);
        assert!(drawn.contains(&"Database"), "a SQL Server database");
        assert!(drawn.contains(&"User"), "a SQL Server login");
    }

    // a Default that only repaints the swatch keeps a colour the user handed back to the environment.
    #[test]
    fn the_default_button_hands_the_colour_back_to_the_environment() {
        let ctx = egui::Context::default();
        let mut cache = saved(1, "cache");
        cache.color = Some([0x12, 0x34, 0x56]);
        let mut manager = ProfileManager::new(vec![cache]);
        editing(&mut manager, &ctx, "cache");

        assert_eq!(press(&mut manager, &ctx, DEFAULT_COLOUR), None);
        assert_eq!(form(&manager).profile.color, None);
    }

    // a preview painted in the environment colour whatever was picked hides the colour the profile
    // will be drawn in, and one painted from an empty swatch shows grey.
    #[test]
    fn the_preview_pill_carries_the_colour_of_the_profile() {
        let ctx = egui::Context::default();
        let mut picked = saved(1, "cache");
        picked.environment = Environment::Test;
        picked.color = Some([0x12, 0x34, 0x56]);
        let mut manager = ProfileManager::new(vec![picked]);
        editing(&mut manager, &ctx, "cache");
        let (_, shapes) = frame(&mut manager, &ctx, []);
        assert!(
            framed_in(&shapes, egui::Color32::from_rgb(0x12, 0x34, 0x56)),
            "the picked colour"
        );

        let mut plain = saved(2, "acerta");
        plain.environment = Environment::Test;
        let mut manager = ProfileManager::new(vec![plain]);
        editing(&mut manager, &ctx, "acerta");
        let (_, shapes) = frame(&mut manager, &ctx, []);
        assert!(
            framed_in(&shapes, environment_color(Environment::Test)),
            "the environment colour"
        );
    }

    // a Save that rebuilds the profile field by field drops the colour the picker set.
    #[test]
    fn a_picked_colour_is_saved_with_the_profile() {
        let ctx = egui::Context::default();
        let stored = saved(1, "acerta");
        let mut manager = ProfileManager::new(vec![stored.clone()]);
        editing(&mut manager, &ctx, "acerta");
        manager
            .form
            .as_mut()
            .expect("Edit opens the form")
            .profile
            .color = Some([0x12, 0x34, 0x56]);

        assert_eq!(
            press(&mut manager, &ctx, "Save"),
            Some(ProfileAction::Save {
                profile: Profile {
                    color: Some([0x12, 0x34, 0x56]),
                    ..stored
                },
                password: None,
            })
        );
    }

    // a field rebuilt from the profile every frame throws away what the user typed into it.
    #[test]
    fn what_is_typed_into_the_database_field_is_saved() {
        let ctx = egui::Context::default();
        let stored = saved(1, "acerta");
        let mut manager = ProfileManager::new(vec![stored]);
        editing(&mut manager, &ctx, "acerta");

        type_in(&mut manager, &ctx, "the login's default", "sales");
        let (_, shapes) = frame(&mut manager, &ctx, []);
        assert!(texts(&shapes).contains(&"sales"), "the field keeps it");

        let Some(ProfileAction::Save { profile, .. }) = press(&mut manager, &ctx, "Save") else {
            panic!("the typed database saves");
        };
        assert_eq!(profile.cfg.database.as_deref(), Some("sales"));
    }

    // a Redis profile without an address is a connection that cannot be tried.
    #[test]
    fn a_redis_profile_needs_an_address() {
        let ctx = egui::Context::default();
        let mut cache = saved(1, "cache");
        cache.kind = Kind::Redis;
        cache.cfg.port = 6379;
        cache.cfg.host = String::new();
        let mut manager = ProfileManager::new(vec![cache]);
        editing(&mut manager, &ctx, "cache");

        assert_eq!(press(&mut manager, &ctx, "Save"), None);
        assert_eq!(
            form(&manager).error.as_deref(),
            Some("Enter a host name or address.")
        );
    }

    // a Redis index the server does not have opens database 0, or fails on the first command; an
    // index saved with the spaces around it reaches the server as text nobody can parse.
    #[test]
    fn a_redis_database_is_an_index_the_server_has() {
        let ctx = egui::Context::default();
        let mut cache = saved(1, "cache");
        cache.kind = Kind::Redis;
        cache.cfg.port = 6379;

        for database in ["16", "-1", "cache"] {
            let mut manager = ProfileManager::new(vec![cache.clone()]);
            editing(&mut manager, &ctx, "cache");
            type_in(&mut manager, &ctx, "0", database);
            assert_eq!(press(&mut manager, &ctx, "Save"), None, "{database}");
            assert_eq!(
                form(&manager).error.as_deref(),
                Some("Enter a database index between 0 and 15."),
                "{database}"
            );
        }

        for (typed, index) in [("15", Some("15")), (" 7 ", Some("7")), ("  ", None)] {
            let mut manager = ProfileManager::new(vec![cache.clone()]);
            editing(&mut manager, &ctx, "cache");
            type_in(&mut manager, &ctx, "0", typed);
            let Some(ProfileAction::Save { profile, .. }) = press(&mut manager, &ctx, "Save")
            else {
                panic!("{typed:?} saves");
            };
            assert_eq!(profile.cfg.database.as_deref(), index, "{typed:?}");
        }
    }

    // the default Redis ACL user has no name: a form that demands a user locks out the only login a
    // server without ACLs has.
    #[test]
    fn a_redis_profile_saves_without_a_user() {
        let ctx = egui::Context::default();
        let mut cache = saved(1, "cache");
        cache.kind = Kind::Redis;
        cache.cfg.port = 6379;
        cache.cfg.user = String::new();
        let mut manager = ProfileManager::new(vec![cache]);
        editing(&mut manager, &ctx, "cache");

        let action = press(&mut manager, &ctx, "Save");
        let Some(ProfileAction::Save { profile, password }) = action else {
            panic!("a Redis profile without a user saves");
        };
        assert_eq!(profile.cfg.user, "");
        assert_eq!(password, None);
    }

    // a picker whose change is never read leaves the pill, and the saved profile, on the old colour.
    #[test]
    fn the_colour_picker_writes_its_colour_into_the_profile() {
        let ctx = egui::Context::default();
        let mut manager = ProfileManager::new(vec![saved(1, "acerta")]);
        editing(&mut manager, &ctx, "acerta");
        assert_eq!(form(&manager).profile.color, None, "an untouched swatch");

        let (_, shapes) = frame(&mut manager, &ctx, []);
        let swatch = swatch(&shapes, environment_color(Environment::Acceptance));
        frame(&mut manager, &ctx, click(swatch));
        let (_, shapes) = frame(&mut manager, &ctx, []);
        let red = center_from(&shapes, "R ");
        drag(&mut manager, &ctx, red, 40.0);

        assert!(
            form(&manager).profile.color.is_some(),
            "the picker wrote a colour"
        );
    }
}
