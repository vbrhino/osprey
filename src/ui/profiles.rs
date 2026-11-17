//! The profile form, the folders profiles are grouped in, and their colours.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use crate::conn::config::ConnConfig;
use crate::conn::probe::test_connection;
use crate::pulsar::protocol::PulsarConfig;
use crate::store::profiles::{Auth, Environment, Kind, Profile};
use crate::ui::connect;
use crate::ui::theme;

/// Width of the text fields in the profile form.
const FIELD_WIDTH: f32 = 240.0;

/// The group of profiles saved without a folder; it sorts before every folder name.
pub(crate) const NO_FOLDER: &str = "(no folder)";

/// The form of a profile that is not in the store yet.
const NEW_CONNECTION: &str = "New connection";

/// The form of a profile that is already in the store.
const EDIT_CONNECTION: &str = "Edit connection";

/// The button that hands the pill colour back to the environment.
const DEFAULT_COLOUR: &str = "Default";

/// The modal holding the form: one for the app, so its fields survive the frames it stays open.
const FORM: &str = "profile-form";

/// The highest database index a Redis server numbers its databases up to.
const LAST_DATABASE_INDEX: u8 = 15;

/// The authentication choice that sends no credentials.
const NO_AUTH: &str = "None";

/// The SQL Server choice of a login the server knows itself.
const SQL_SERVER_AUTH: &str = "SQL Server login";

/// The SQL Server choice of NTLM with a domain account.
const WINDOWS_AUTH: &str = "Windows (NTLM)";

/// What the user field of a Windows (NTLM) profile says it wants.
const WINDOWS_USER_HINT: &str = r"DOMAIN\user";

/// The Elasticsearch choice of a user and a password.
const BASIC_AUTH: &str = "Basic (user + password)";

/// The Elasticsearch choice of an API key, sent as the password of an empty user.
const API_KEY_AUTH: &str = "API key";

/// The Redis choice of a password, with an optional ACL user.
const PASSWORD_AUTH: &str = "Password";

/// The Pulsar choice of an OAuth2 client id and secret minting a broker token.
const SERVICE_ACCOUNT_AUTH: &str = "Service account";

/// What the Pulsar form calls its tenant field.
const TENANT_LABEL: &str = "Tenant (optional)";

/// What the empty Pulsar tenant field says it stands for.
const TENANT_HINT: &str = "every tenant";

/// What the Pulsar form calls its namespace field.
const NAMESPACE_LABEL: &str = "Namespace (optional)";

/// What the empty Pulsar namespace field says it stands for.
const NAMESPACE_HINT: &str = "every namespace of the tenant";

/// What the Pulsar form calls its OAuth2 issuer field.
const ISSUER_LABEL: &str = "Issuer URL";

/// What the Pulsar audience field starts on when it is left empty.
const AUDIENCE_HINT: &str = "pulsar";

/// Button that opens the box a Pulsar `credentials.json` is pasted into.
const PASTE_CREDENTIALS: &str = "Paste credentials.json";

/// Button that fills the service-account fields from what was pasted.
const FILL_CREDENTIALS: &str = "Fill";

/// What the empty paste box says it wants.
const CREDENTIALS_HINT: &str =
    "{ \"issuer_url\": \"…\", \"client_id\": \"…\", \"client_secret\": \"…\" }";

/// What a service account on a plain-HTTP broker is warned about.
const PLAIN_TOKEN_WARNING: &str = "the token travels unencrypted";

/// What the TLS box does, on hover.
const TLS_HOVER: &str =
    "Encrypt the connection with TLS. Leave it off for a server that speaks plain text.";

/// What the trust box does, on hover.
const TRUST_HOVER: &str =
    "Accept any certificate the server presents, without checking who signed it.";

/// The colour of a test that connected.
const POSITIVE: egui::Color32 = egui::Color32::from_rgb(0x4c, 0xaf, 0x50);

/// How often a form with a running test looks for its answer.
const TEST_POLL: Duration = Duration::from_millis(100);

/// What the form tells while a test runs.
const TESTING: &str = "Testing…";

/// What a test says when the thread that ran it ended without an answer.
const TEST_STOPPED: &str = "the test stopped without an answer";

/// Where the connection test of a form stands.
enum Test {
    /// Nothing was tested since the form opened or a field changed.
    Idle,
    /// A connection is being tried on a thread of its own; dropping this drops its answer.
    Running(Receiver<Result<String, String>>),
    /// How the last test ended: the line it connected with, or the error.
    Shown(Result<String, String>),
}

/// What the profile form answered.
#[derive(Clone, PartialEq)]
pub enum FormAction {
    /// Write this profile, and its password only when the form typed a new one. The profile is
    /// boxed: it is the only variant carrying one, and it carries the whole connection's settings.
    Save {
        profile: Box<Profile>,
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
    /// The Pulsar tenant field as it is typed; empty browses every tenant.
    tenant: String,
    /// The Pulsar namespace field as it is typed; empty browses every namespace.
    namespace: String,
    /// The Pulsar issuer field as it is typed.
    issuer_url: String,
    /// The Pulsar audience field as it is typed; empty mints for `pulsar`.
    audience: String,
    /// What has been pasted into the credentials.json box, None while it is closed.
    credentials: Option<String>,
    /// Whether an Elasticsearch profile on password authentication is an API key: no user.
    api_key: bool,
    /// Whether the user picked the authentication themselves, which a pasted address stops guessing.
    auth_picked: bool,
    /// Whether the user ticked or cleared the TLS box themselves, which the kind and address stop guessing.
    encrypt_touched: bool,
    /// Why the last Save was refused.
    error: Option<String>,
    /// How the connection test stands.
    test: Test,
    /// The profile and typed password of a Test connection click the app has not taken yet.
    test_wanted: Option<(Profile, Option<String>)>,
}

impl ProfileForm {
    /// A form on `profile`, without a typed password and without an error. A SQL Server profile
    /// always has a login, so one that arrives on None opens on the login the server knows itself.
    pub fn new(mut profile: Profile) -> Self {
        let database = profile.cfg.database.clone().unwrap_or_default();
        let tenant = profile.cfg.tenant.clone().unwrap_or_default();
        let namespace = profile.cfg.namespace.clone().unwrap_or_default();
        let issuer_url = profile.cfg.issuer_url.clone().unwrap_or_default();
        let audience = profile.cfg.audience.clone().unwrap_or_default();
        let api_key = profile.id.is_some() && profile.cfg.user.is_empty();
        if profile.kind == Kind::Mssql && profile.cfg.auth == Auth::None {
            profile.cfg.auth = Auth::Password;
        }
        Self {
            profile,
            password: String::new(),
            database,
            tenant,
            namespace,
            issuer_url,
            audience,
            credentials: None,
            api_key,
            auth_picked: false,
            encrypt_touched: false,
            error: None,
            test: Test::Idle,
            test_wanted: None,
        }
    }

    /// The profile and typed password of a Test connection click, once; the app answers with
    /// [`Self::run_test`] or [`Self::fail_test`].
    pub(super) fn take_test_request(&mut self) -> Option<(Profile, Option<String>)> {
        self.test_wanted.take()
    }

    /// Tries `profile` with `password` on a thread of its own and shows the outcome under the buttons.
    pub(super) fn run_test(&mut self, ctx: &egui::Context, profile: &Profile, password: String) {
        let kind = profile.kind;
        let mut cfg = profile.cfg.clone();
        cfg.password = password;
        let (sender, receiver) = mpsc::channel();
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("test-connection".to_owned())
            .spawn(move || {
                let outcome = test_connection(kind, &cfg);
                // The form may be gone by now; then nobody wants the answer.
                let _ = sender.send(outcome);
                ctx.request_repaint();
            });
        self.test = match spawned {
            Ok(_) => Test::Running(receiver),
            Err(error) => Test::Shown(Err(error.to_string())),
        };
    }

    /// Shows `message` as the outcome of a test that could not start.
    pub(super) fn fail_test(&mut self, message: String) {
        self.test = Test::Shown(Err(message));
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
        let labels = FieldLabels::of(self.profile.kind);
        self.poll_test();
        let typed_before = self.fields();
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
                    .selected_text(self.profile.kind.display())
                    .show_ui(ui, |ui| {
                        for kind in Kind::ALL {
                            ui.selectable_value(&mut self.profile.kind, kind, kind.display());
                        }
                    });
                if self.profile.kind != previous {
                    self.profile.cfg.port =
                        switched_port(self.profile.cfg.port, previous, self.profile.kind);
                    // NTLM is a SQL Server login only, and SQL Server always has one.
                    if self.profile.kind == Kind::Mssql || self.profile.cfg.auth == Auth::Windows {
                        self.profile.cfg.auth = Auth::Password;
                    }
                    self.follow_default_encrypt();
                }
                ui.end_row();

                ui.label("Environment");
                let environment_before = self.profile.environment;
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
                // a profile the store does not have yet and that points at a live server writes
                // like any other until the user says otherwise, so the safe choice is the one it
                // starts on; a saved profile keeps the choice it was saved with
                if self.profile.id.is_none()
                    && self.profile.environment == Environment::Production
                    && self.profile.environment != environment_before
                {
                    self.profile.cfg.read_only = true;
                }
                ui.end_row();

                ui.label(labels.host);
                let host = ui.add(
                    egui::TextEdit::singleline(&mut self.profile.cfg.host)
                        .desired_width(FIELD_WIDTH),
                );
                if host.changed() {
                    self.guess_auth_from_host();
                    self.follow_default_encrypt();
                }
                ui.end_row();

                ui.label("Port");
                ui.add(egui::DragValue::new(&mut self.profile.cfg.port).range(1..=65535));
                ui.end_row();

                if self.profile.kind == Kind::Pulsar {
                    ui.label(TENANT_LABEL);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tenant)
                            .desired_width(FIELD_WIDTH)
                            .hint_text(TENANT_HINT),
                    );
                    ui.end_row();

                    ui.label(NAMESPACE_LABEL);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.namespace)
                            .desired_width(FIELD_WIDTH)
                            .hint_text(NAMESPACE_HINT),
                    );
                    ui.end_row();
                } else {
                    ui.label(labels.database);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.database)
                            .desired_width(FIELD_WIDTH)
                            .hint_text(labels.database_hint),
                    );
                    ui.end_row();
                }

                ui.label("Authentication");
                self.draw_auth_choice(ui);
                ui.end_row();

                if self.profile.cfg.auth != Auth::None {
                    if self.profile.kind == Kind::Pulsar {
                        ui.label(ISSUER_LABEL);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.issuer_url)
                                .desired_width(FIELD_WIDTH),
                        );
                        ui.end_row();
                    }
                    if !self.is_api_key() {
                        ui.label(labels.user);
                        let mut user = egui::TextEdit::singleline(&mut self.profile.cfg.user)
                            .desired_width(FIELD_WIDTH);
                        if self.profile.cfg.auth == Auth::Windows {
                            user = user.hint_text(WINDOWS_USER_HINT);
                        }
                        ui.add(user);
                        ui.end_row();
                    }

                    ui.label(self.secret_label());
                    let mut password = egui::TextEdit::singleline(&mut self.password)
                        .password(true)
                        .desired_width(FIELD_WIDTH);
                    if editing {
                        password = password.hint_text("keeps the stored password");
                    }
                    ui.add(password);
                    ui.end_row();

                    if self.profile.kind == Kind::Pulsar {
                        ui.label("Audience");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.audience)
                                .desired_width(FIELD_WIDTH)
                                .hint_text(AUDIENCE_HINT),
                        );
                        ui.end_row();

                        ui.label("");
                        if ui.button(PASTE_CREDENTIALS).clicked() {
                            self.credentials = Some(String::new());
                        }
                        ui.end_row();

                        let mut filled = None;
                        ui.label("");
                        if let Some(pasted) = &mut self.credentials {
                            ui.vertical(|ui| {
                                ui.add(
                                    egui::TextEdit::multiline(pasted)
                                        .desired_width(FIELD_WIDTH)
                                        .desired_rows(4)
                                        .hint_text(CREDENTIALS_HINT),
                                );
                                if ui.button(FILL_CREDENTIALS).clicked() {
                                    filled = Some(parse_credentials(pasted));
                                }
                            });
                        }
                        ui.end_row();
                        match filled {
                            Some(Ok(credentials)) => self.apply_credentials(credentials),
                            Some(Err(error)) => self.error = Some(error),
                            None => {}
                        }

                        if self.token_travels_plain() {
                            ui.label("");
                            ui.colored_label(ui.visuals().warn_fg_color, PLAIN_TOKEN_WARNING);
                            ui.end_row();
                        }
                    }
                }

                ui.checkbox(&mut self.profile.cfg.read_only, "Read only");
                ui.end_row();

                let tls = ui
                    .checkbox(&mut self.profile.cfg.encrypt, labels.tls)
                    .on_hover_text(TLS_HOVER);
                if tls.changed() {
                    self.encrypt_touched = true;
                }
                ui.end_row();

                if !self.profile.cfg.encrypt {
                    self.profile.cfg.trust_cert = false;
                } else {
                    ui.checkbox(&mut self.profile.cfg.trust_cert, "Trust server certificate")
                        .on_hover_text(TRUST_HOVER);
                    ui.end_row();
                }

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

        if self.fields() != typed_before {
            self.test = Test::Idle;
        }

        let mut answer = None;
        ui.horizontal(|ui| {
            if ui.button("Save").clicked() {
                match self.prepared(true) {
                    Ok((profile, password)) => {
                        self.error = None;
                        answer = Some(FormAction::Save {
                            profile: Box::new(profile),
                            password,
                        });
                    }
                    Err(error) => self.error = Some(error),
                }
            }
            let running = matches!(self.test, Test::Running(_));
            if ui
                .add_enabled(!running, egui::Button::new("Test connection"))
                .clicked()
            {
                match self.prepared(false) {
                    Ok(request) => {
                        self.test = Test::Idle;
                        self.test_wanted = Some(request);
                    }
                    Err(error) => self.test = Test::Shown(Err(error)),
                }
            }
            if ui.button("Cancel").clicked() {
                answer = Some(FormAction::Cancel);
            }
        });

        match &self.test {
            Test::Idle => {}
            Test::Running(_) => {
                ui.ctx().request_repaint_after(TEST_POLL);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(TESTING);
                });
            }
            Test::Shown(Ok(line)) => {
                ui.colored_label(POSITIVE, line);
            }
            Test::Shown(Err(error)) => {
                let color = ui.visuals().error_fg_color;
                ui.colored_label(color, error);
            }
        }
        if let Some(error) = &self.error {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, error);
        }
        answer
    }

    /// Takes the answer of a running test if it came; a test whose thread ended without one failed.
    fn poll_test(&mut self) {
        let Test::Running(receiver) = &self.test else {
            return;
        };
        match receiver.try_recv() {
            Ok(outcome) => self.test = Test::Shown(outcome),
            Err(TryRecvError::Disconnected) => {
                self.test = Test::Shown(Err(TEST_STOPPED.to_owned()));
            }
            Err(TryRecvError::Empty) => {}
        }
    }

    /// Everything a user can type or pick in the form, to tell whether a frame changed any of it.
    fn fields(
        &self,
    ) -> (
        Profile,
        String,
        String,
        String,
        String,
        String,
        String,
        Option<String>,
        bool,
    ) {
        (
            self.profile.clone(),
            self.password.clone(),
            self.database.clone(),
            self.tenant.clone(),
            self.namespace.clone(),
            self.issuer_url.clone(),
            self.audience.clone(),
            self.credentials.clone(),
            self.api_key,
        )
    }

    /// The profile and typed password the form stands for, after the fixes a saved profile gets
    /// (the typed database, no credentials on None, an Elasticsearch address's userinfo); the first
    /// thing that stops it otherwise. A test needs no name.
    fn prepared(&mut self, named: bool) -> Result<(Profile, Option<String>), String> {
        let typed = self.database.trim().to_owned();
        let optional = |typed: &str| (!typed.trim().is_empty()).then(|| typed.trim().to_owned());
        let tenant = optional(&self.tenant);
        let namespace = optional(&self.namespace);
        let issuer_url = optional(&self.issuer_url);
        let audience = optional(&self.audience);
        self.profile.cfg.database = (!typed.is_empty()).then_some(typed);
        let pulsar = self.profile.kind == Kind::Pulsar;
        self.profile.cfg.tenant = pulsar.then_some(tenant).flatten();
        self.profile.cfg.namespace = pulsar.then_some(namespace).flatten();
        self.profile.cfg.issuer_url = pulsar.then_some(issuer_url).flatten();
        self.profile.cfg.audience = pulsar.then_some(audience).flatten();
        if self.profile.cfg.auth == Auth::None {
            self.profile.cfg.user.clear();
            self.password.clear();
            // A broker on None wants no token: its issuer and audience go with the login.
            self.profile.cfg.issuer_url = None;
            self.profile.cfg.audience = None;
        } else if self.is_api_key() {
            self.profile.cfg.user.clear();
        }
        validate(&self.profile, named)?;
        let mut profile = self.profile.clone();
        let mut password = (!self.password.is_empty()).then(|| self.password.clone());
        if profile.kind == Kind::Elastic
            && let Some((host, user, secret)) = split_userinfo(&profile.cfg.host)
        {
            profile.cfg.host = host;
            profile.cfg.user = user;
            if let Some(secret) = secret {
                password = Some(secret);
            }
        }
        Ok((profile, password))
    }

    /// Whether this is an Elasticsearch profile on an API key: a password without a user.
    fn is_api_key(&self) -> bool {
        self.profile.kind == Kind::Elastic
            && self.profile.cfg.auth == Auth::Password
            && self.api_key
    }

    /// A new Elasticsearch or Redis form whose host was typed as a bare `http(s)://` address starts
    /// on None, and on a password once the address carries userinfo; a picked choice is left alone.
    fn guess_auth_from_host(&mut self) {
        if self.profile.id.is_some() || self.auth_picked || self.profile.kind == Kind::Mssql {
            return;
        }
        let host = self.profile.cfg.host.trim().to_ascii_lowercase();
        if !(host.starts_with("http://") || host.starts_with("https://")) {
            return;
        }
        self.profile.cfg.auth = if split_userinfo(&host).is_some() {
            Auth::Password
        } else {
            Auth::None
        };
    }

    /// Sets the TLS box to the kind's default while a new profile's box is untouched.
    fn follow_default_encrypt(&mut self) {
        if self.profile.id.is_none() && !self.encrypt_touched {
            self.profile.cfg.encrypt = default_encrypt(self.profile.kind, &self.profile.cfg.host);
        }
    }

    /// What the form calls the secret field: a Pulsar service account's client secret, an
    /// Elasticsearch API key, any other profile's password.
    fn secret_label(&self) -> &'static str {
        match self.profile.kind {
            Kind::Pulsar => "Client secret",
            _ if self.is_api_key() => "API key",
            _ => "Password",
        }
    }

    /// Whether a Pulsar service account's token would travel over a plain-HTTP connection.
    fn token_travels_plain(&self) -> bool {
        self.profile.kind == Kind::Pulsar
            && self.profile.cfg.auth != Auth::None
            && PulsarConfig::from_conn(&self.profile.cfg)
                .base_url
                .starts_with("http://")
    }

    /// Fills the service-account fields a pasted `credentials.json` named; its secret goes to the
    /// typed-password field, which the app writes to the credential store and never to the row.
    fn apply_credentials(&mut self, credentials: Credentials) {
        self.issuer_url = credentials.issuer_url;
        self.profile.cfg.user = credentials.client_id;
        self.password = credentials.client_secret;
        self.audience = credentials.audience.unwrap_or_default();
        self.profile.cfg.auth = Auth::Password;
        self.auth_picked = true;
    }

    /// The authentication choice of the profile's kind; picking None drops the user and password the
    /// form held. Windows (NTLM) is a SQL Server choice, the API key an Elasticsearch one, the
    /// service account a Pulsar one.
    fn draw_auth_choice(&mut self, ui: &mut egui::Ui) {
        let selected = match (self.profile.cfg.auth, self.is_api_key()) {
            (Auth::None, _) => NO_AUTH,
            (Auth::Windows, _) => WINDOWS_AUTH,
            (Auth::Password, true) => API_KEY_AUTH,
            (Auth::Password, false) => match self.profile.kind {
                Kind::Mssql => SQL_SERVER_AUTH,
                Kind::Elastic => BASIC_AUTH,
                Kind::Redis => PASSWORD_AUTH,
                Kind::Pulsar => SERVICE_ACCOUNT_AUTH,
            },
        };
        let choices: &[(Auth, &str)] = match self.profile.kind {
            Kind::Mssql => &[
                (Auth::Password, SQL_SERVER_AUTH),
                (Auth::Windows, WINDOWS_AUTH),
            ],
            Kind::Elastic => &[
                (Auth::None, NO_AUTH),
                (Auth::Password, BASIC_AUTH),
                (Auth::Password, API_KEY_AUTH),
            ],
            Kind::Redis => &[(Auth::None, NO_AUTH), (Auth::Password, PASSWORD_AUTH)],
            Kind::Pulsar => &[
                (Auth::None, NO_AUTH),
                (Auth::Password, SERVICE_ACCOUNT_AUTH),
            ],
        };
        egui::ComboBox::from_id_salt("profile-auth")
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for (auth, label) in choices {
                    if ui.selectable_label(selected == *label, *label).clicked() {
                        self.profile.cfg.auth = *auth;
                        self.api_key = *label == API_KEY_AUTH;
                        self.auth_picked = true;
                    }
                }
            });
    }
}

/// What the form calls its address, database and user fields for one kind of profile.
struct FieldLabels {
    /// The host field's label.
    host: &'static str,
    /// The database field's label.
    database: &'static str,
    /// What the empty database field says it stands for.
    database_hint: &'static str,
    /// The user field's label.
    user: &'static str,
    /// The TLS checkbox's label.
    tls: &'static str,
}

impl FieldLabels {
    /// The labels in the words of `kind`'s engine.
    fn of(kind: Kind) -> Self {
        match kind {
            Kind::Mssql => Self {
                host: "Host",
                database: "Database",
                database_hint: "the login's default",
                user: "User",
                tls: "Encrypt connection (TLS)",
            },
            Kind::Redis => Self {
                host: "Host",
                database: "Database index",
                database_hint: "0",
                user: "User (ACL, optional)",
                tls: "TLS",
            },
            Kind::Elastic => Self {
                host: "Host or URL",
                database: "Default index (optional)",
                database_hint: "no default",
                user: "User",
                tls: "TLS",
            },
            Kind::Pulsar => Self {
                host: "Admin URL",
                database: "",
                database_hint: "",
                user: "Client ID",
                tls: "TLS",
            },
        }
    }
}

/// The service-account fields a pasted Pulsar `credentials.json` names.
struct Credentials {
    /// The OAuth2 issuer the token is minted at.
    issuer_url: String,
    /// The OAuth2 client id.
    client_id: String,
    /// The OAuth2 client secret, kept out of the profile row.
    client_secret: String,
    /// The audience the token is minted for, None for the broker's default.
    audience: Option<String>,
}

/// The `credentials.json` a Pulsar client is handed: issuer, client id and secret, under the
/// snake_case a CE credential file writes or the camelCase the Pulsar client itself uses.
fn parse_credentials(text: &str) -> Result<Credentials, String> {
    let answer = || Err("That is not a JSON object.".to_owned());
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text.trim()) else {
        return answer();
    };
    let Some(object) = value.as_object() else {
        return answer();
    };
    let field = |names: &[&str]| -> Option<String> {
        names
            .iter()
            .find_map(|name| object.get(*name)?.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let issuer = field(&["issuer_url", "issuerUrl"]).or_else(|| {
        field(&["token_url", "tokenUrl"]).map(|url| {
            url.trim_end_matches("/access_token")
                .trim_end_matches('/')
                .to_owned()
        })
    });
    match (
        issuer,
        field(&["client_id", "clientId"]),
        field(&["client_secret", "clientSecret", "secret"]),
    ) {
        (Some(issuer_url), Some(client_id), Some(client_secret)) => Ok(Credentials {
            issuer_url,
            client_id,
            client_secret,
            audience: field(&["audience"]),
        }),
        _ => Err("credentials.json holds no issuer_url, client_id and client_secret.".to_owned()),
    }
}

/// Whether a new profile of `kind` at `host` starts with TLS on: SQL Server always, Elasticsearch
/// and Pulsar when the address says `https://`, Redis never.
fn default_encrypt(kind: Kind, host: &str) -> bool {
    match kind {
        Kind::Mssql => true,
        Kind::Redis => false,
        Kind::Elastic | Kind::Pulsar => host
            .trim_start()
            .get(..8)
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://")),
    }
}

/// The port after a switch to `to`: the new kind's default while the port still was the old kind's,
/// the typed port once the user put a number there themselves.
fn switched_port(port: u16, from: Kind, to: Kind) -> u16 {
    if port == from.default_port() {
        to.default_port()
    } else {
        port
    }
}

/// The order saved profiles are listed in: folder, then environment, then name.
pub(crate) fn list_order(a: &Profile, b: &Profile) -> std::cmp::Ordering {
    (&a.folder, a.environment, &a.name).cmp(&(&b.folder, b.environment, &b.name))
}

/// The name a folder is listed under, which for a profile with no folder is the name the
/// connection tree gives it.
pub(crate) fn folder_label(profile: &Profile) -> &str {
    if profile.folder.is_empty() {
        NO_FOLDER
    } else {
        &profile.folder
    }
}

/// Profiles by folder (sorted), each folder's profiles by environment, then name.
pub fn grouped(profiles: &[Profile]) -> Vec<(&str, Vec<&Profile>)> {
    let mut sorted: Vec<&Profile> = profiles.iter().collect();
    sorted.sort_by(|a, b| list_order(a, b));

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

/// The word an environment is named by where the bar spells it out, longer than the label it is
/// stored and pill-labelled under.
pub fn environment_name(env: Environment) -> &'static str {
    match env {
        Environment::Local => "Local",
        Environment::Dev => "Development",
        Environment::Test => "Test",
        Environment::Acceptance => "Acceptance",
        Environment::Production => "Production",
    }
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

/// Splits `user[:password]@` off an `http(s)://` host: the host without it, the user and the password.
/// `None` when the host carries no userinfo.
fn split_userinfo(host: &str) -> Option<(String, String, Option<String>)> {
    let host = host.trim();
    let (scheme, rest) = host.split_once("://")?;
    if !matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https") {
        return None;
    }
    let end = rest.find('/').unwrap_or(rest.len());
    let (userinfo, hostname) = rest[..end].rsplit_once('@')?;
    if hostname.is_empty() {
        return None;
    }
    let (user, password) = match userinfo.split_once(':') {
        Some((user, password)) => (user, Some(password.to_owned()).filter(|p| !p.is_empty())),
        None => (userinfo, None),
    };
    Some((
        format!("{scheme}://{hostname}{}", &rest[end..]),
        user.to_owned(),
        password,
    ))
}

/// The first thing that stops this profile from being saved, or from being tried when it needs no
/// name (`named` false); `Ok` when nothing does.
fn validate(profile: &Profile, named: bool) -> Result<(), String> {
    if named && profile.name.trim().is_empty() {
        return Err("Enter a name for this connection.".into());
    }
    match profile.kind {
        Kind::Mssql => connect::validate(&profile.cfg),
        Kind::Redis => validate_redis(&profile.cfg),
        Kind::Elastic => validate_address(&profile.cfg),
        Kind::Pulsar => validate_pulsar(&profile.cfg),
    }
}

/// What a Pulsar connection needs to be worth saving: an address to knock on, and for a service
/// account the issuer and client id its token is minted for. The secret stays optional: a saved
/// profile keeps the one in the credential store.
fn validate_pulsar(cfg: &ConnConfig) -> Result<(), String> {
    validate_address(cfg)?;
    if cfg.auth == Auth::None {
        return Ok(());
    }
    if cfg
        .issuer_url
        .as_deref()
        .unwrap_or_default()
        .trim()
        .is_empty()
    {
        return Err("Enter the issuer URL of the service account.".into());
    }
    if cfg.user.trim().is_empty() {
        return Err("Enter the client id of the service account.".into());
    }
    Ok(())
}

/// An address to knock on: what every engine needs, whatever it asks for besides.
fn validate_address(cfg: &ConnConfig) -> Result<(), String> {
    if cfg.host.trim().is_empty() {
        return Err("Enter a host name or address.".into());
    }
    if cfg.port == 0 {
        return Err("Enter a port between 1 and 65535.".into());
    }
    Ok(())
}

/// What a Redis connection needs to be worth saving: an address to knock on, and a database the
/// server has an index for. Its user stays optional: the default ACL user has no name.
fn validate_redis(cfg: &ConnConfig) -> Result<(), String> {
    validate_address(cfg)?;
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

    /// What the form names a SQL Server profile: the button its Kind selector is clicked by.
    const MSSQL: &str = "SQL Server";

    /// What the form names a Redis profile.
    const REDIS: &str = "Redis";

    /// What the form names an Elasticsearch profile.
    const ELASTIC: &str = "Elasticsearch";

    /// What the form names a Pulsar profile.
    const PULSAR: &str = "Pulsar";

    /// A profile as the form gets it: pointing at a server nobody is on.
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
                auth: Auth::Password,

                ..ConnConfig::default()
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

    /// A saved Redis profile, on the port Redis listens on.
    fn cache(id: i64) -> Profile {
        Profile {
            kind: Kind::Redis,
            cfg: ConnConfig {
                port: 6379,
                ..saved(id, "cache").cfg
            },
            ..saved(id, "cache")
        }
    }

    /// A saved Pulsar profile: a plain-HTTP proxy, one tenant and namespace browsed, minting at a
    /// service account whose secret is not in the row.
    fn broker(id: i64) -> Profile {
        Profile {
            kind: Kind::Pulsar,
            cfg: ConnConfig {
                host: "http://pulsar-proxy.example.test".into(),
                port: 80,
                user: "ce-pulsar-dashboard-service".into(),
                encrypt: false,
                auth: Auth::Password,
                tenant: Some("acerta".into()),
                namespace: Some("ce-calendar".into()),
                issuer_url: Some("https://t-signin.example.test/am/oauth2".into()),
                ..saved(id, "broker").cfg
            },
            ..saved(id, "broker")
        }
    }

    /// The form of `profile`, in a context, drawn long enough for its widgets to answer a click.
    fn open(profile: Profile) -> (ProfileForm, egui::Context) {
        let ctx = egui::Context::default();
        let mut form = ProfileForm::new(profile);
        settle(&mut form, &ctx);
        (form, ctx)
    }

    /// One frame of the form in `ctx`: the action it answered with and the shapes it drew.
    fn frame(
        form: &mut ProfileForm,
        ctx: &egui::Context,
        events: impl IntoIterator<Item = egui::Event>,
    ) -> (Option<FormAction>, Vec<egui::epaint::ClippedShape>) {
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
        let mut output = ctx.run_ui(input, |ui| action = form.show(ui.ctx()));
        output.textures_delta.clear();
        (action, output.shapes)
    }

    /// Frames without a press, enough for a modal that just opened to draw at full strength.
    fn settle(form: &mut ProfileForm, ctx: &egui::Context) {
        for _ in 0..3 {
            frame(form, ctx, []);
        }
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

    /// The middle of the button, or field, whose text is `label`.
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

    /// Press the button whose text is `label`: what the form answered with.
    fn press(form: &mut ProfileForm, ctx: &egui::Context, label: &str) -> Option<FormAction> {
        let (_, shapes) = frame(form, ctx, []);
        frame(form, ctx, click(center(&shapes, label))).0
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

    /// Click the empty field hinted `hint` and type `text` into it: the database field of a SQL
    /// Server form is hinted "the login's default", of a Redis one "0".
    fn type_in(form: &mut ProfileForm, ctx: &egui::Context, hint: &str, text: &str) {
        let (_, shapes) = frame(form, ctx, []);
        frame(form, ctx, click(center(&shapes, hint)));
        let typed: Vec<egui::Event> = text
            .chars()
            .map(|letter| egui::Event::Text(letter.to_string()))
            .collect();
        frame(form, ctx, typed);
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
    fn pick_kind(form: &mut ProfileForm, ctx: &egui::Context, from: &str, to: &str) {
        let (_, shapes) = frame(form, ctx, []);
        frame(form, ctx, click(center(&shapes, from)));
        let (_, shapes) = frame(form, ctx, []);
        frame(form, ctx, click(center(&shapes, to)));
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
    fn drag(form: &mut ProfileForm, ctx: &egui::Context, pos: egui::Pos2, dx: f32) {
        let press = egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        frame(form, ctx, [egui::Event::PointerMoved(pos), press]);
        for step in 1..=4 {
            let pulled = pos + egui::vec2(dx * step as f32 / 4.0, 0.0);
            frame(form, ctx, [egui::Event::PointerMoved(pulled)]);
        }
        let pulled = pos + egui::vec2(dx, 0.0);
        frame(
            form,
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
            profile("example", "2 prod", Environment::Production),
            profile("example", "0 tst", Environment::Test),
            profile("example", "4 dev", Environment::Dev),
            profile("example", "1 local", Environment::Local),
            profile("example", "3 dev", Environment::Dev),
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
        let mut profile = profile("", "example", Environment::Test);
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
        let debug = format!(
            "{:?}",
            FormAction::Save {
                profile: Box::new(profile("", "example", Environment::Acceptance)),
                password: Some("secret".into()),
            }
        );
        assert!(!debug.contains("secret"), "{debug}");
        assert!(debug.contains("***"), "{debug}");
    }

    // an action leaking every frame, e.g. a click guard dropped, saves the profile over and over.
    #[test]
    fn a_frame_without_a_press_answers_nothing() {
        let (mut form, ctx) = open(profile("", "example", Environment::Acceptance));
        for _ in 0..3 {
            assert_eq!(frame(&mut form, &ctx, []).0, None);
        }
    }

    // a Save that carries Some("") for an untouched password field overwrites the keychain entry with nothing.
    #[test]
    fn an_edit_keeps_the_stored_password_and_a_typed_one_replaces_it() {
        let stored = profile("clients", "example", Environment::Acceptance);
        let (mut form, ctx) = open(stored.clone());
        assert_eq!(form.password, "");
        assert_eq!(
            press(&mut form, &ctx, "Save"),
            Some(FormAction::Save {
                profile: Box::new(stored.clone()),
                password: None,
            })
        );

        let (mut form, ctx) = open(stored);
        form.password = "secret".into();
        let Some(FormAction::Save { password, .. }) = press(&mut form, &ctx, "Save") else {
            panic!("Save asks for a save");
        };
        assert_eq!(password.as_deref(), Some("secret"));
    }

    // a checkbox bound to a copy the save never reads, or one left out of the form, keeps sending a
    // sensitive profile's schema to a cloud model whatever the user ticked.
    #[test]
    fn the_form_toggles_the_local_only_flag_into_the_saved_profile() {
        let stored = profile("clients", "example", Environment::Acceptance);
        let (mut form, ctx) = open(stored.clone());
        let (_, shapes) = frame(&mut form, &ctx, []);
        let flag = center(&shapes, "AI: local providers only");
        assert_eq!(
            frame(&mut form, &ctx, click(flag)).0,
            None,
            "ticking the box saves nothing by itself"
        );
        assert!(form.profile.ai_local_only);
        assert_eq!(
            press(&mut form, &ctx, "Save"),
            Some(FormAction::Save {
                profile: Box::new(Profile {
                    ai_local_only: true,
                    ..stored
                }),
                password: None,
            })
        );
    }

    // is_empty() without trim lets a profile named only with spaces into the store.
    #[test]
    fn a_blank_name_is_not_saved() {
        let (mut form, ctx) = open(profile("", "   ", Environment::Dev));
        assert_eq!(press(&mut form, &ctx, "Save"), None);
        assert_eq!(
            form.error.as_deref(),
            Some("Enter a name for this connection.")
        );
    }

    // dropping the connect::validate call saves a profile that cannot connect.
    #[test]
    fn a_named_profile_without_a_host_is_not_saved() {
        let mut unusable = profile("", "example", Environment::Dev);
        unusable.cfg.host = String::new();
        let (mut form, ctx) = open(unusable);
        assert_eq!(press(&mut form, &ctx, "Save"), None);
        assert_eq!(form.error.as_deref(), Some("Enter a host name or address."));
    }

    // a kind switch that always rewrites the port throws away a typed one; one that never does
    // leaves a Redis profile knocking on the SQL Server port.
    #[test]
    fn the_kind_selector_moves_a_default_port_and_keeps_a_typed_one() {
        let (mut form, ctx) = open(profile("", "example", Environment::Dev));

        pick_kind(&mut form, &ctx, MSSQL, REDIS);
        assert_eq!(form.profile.kind, Kind::Redis);
        assert_eq!(form.profile.cfg.port, 6379);

        pick_kind(&mut form, &ctx, REDIS, MSSQL);
        assert_eq!(form.profile.cfg.port, 1433);

        form.profile.cfg.port = 14_330;
        pick_kind(&mut form, &ctx, MSSQL, REDIS);
        assert_eq!(form.profile.cfg.port, 14_330);
    }

    // the switch belongs to the form, saved profile included: a saved Redis profile that turns into
    // a SQL Server one on 6379 connects to nothing.
    #[test]
    fn a_saved_profile_switches_its_default_port_with_its_kind() {
        let (mut form, ctx) = open(cache(1));
        pick_kind(&mut form, &ctx, REDIS, MSSQL);
        assert_eq!(form.profile.cfg.port, 1433);
    }

    // a Cancel that answers with a Save, or one that leaves the form open so its fields keep
    // leaking, keeps a half-edited profile on screen; the Escape key closes it the same way.
    #[test]
    fn cancel_and_escape_close_the_form_without_saving() {
        let (mut form, ctx) = open(saved(1, "example"));
        form.profile.name = "renamed".into();
        assert_eq!(press(&mut form, &ctx, "Cancel"), Some(FormAction::Cancel));
        assert_eq!(
            frame(&mut form, &ctx, []).0,
            None,
            "Cancel leaves nothing behind"
        );

        let (mut form, ctx) = open(saved(1, "example"));
        form.profile.name = "renamed".into();
        assert_eq!(
            frame(&mut form, &ctx, escape()).0,
            Some(FormAction::Cancel),
            "Escape answers the way Cancel does"
        );
        assert_eq!(
            frame(&mut form, &ctx, []).0,
            None,
            "Escape leaves nothing behind"
        );
    }

    // Redis labels left as "Database" and "User" send the user after a name Redis numbers, and after
    // a login its default ACL user does not have.
    #[test]
    fn a_redis_form_names_the_index_and_the_acl_user() {
        let (mut form, ctx) = open(cache(1));
        let (_, shapes) = frame(&mut form, &ctx, []);
        let drawn = texts(&shapes);
        for label in [
            "Database index",
            "User (ACL, optional)",
            "Trust server certificate",
            "TLS",
        ] {
            assert!(drawn.contains(&label), "{label} is missing");
        }

        let (mut form, ctx) = open(saved(2, "example"));
        let (_, shapes) = frame(&mut form, &ctx, []);
        let drawn = texts(&shapes);
        assert!(drawn.contains(&"Database"), "a SQL Server database");
        assert!(drawn.contains(&"User"), "a SQL Server login");
    }

    // a kind missing from the selector cannot be picked at all; one switched without its port knocks
    // on the SQL Server port of a cluster. Its labels left as SQL Server's ask for a login and a
    // database Elasticsearch does not have, and hide that a URL and an API key are accepted.
    #[test]
    fn the_elasticsearch_kind_is_offered_with_its_port_and_labels() {
        let (mut form, ctx) = open(profile("", "example", Environment::Dev));
        pick_kind(&mut form, &ctx, MSSQL, ELASTIC);
        assert_eq!(form.profile.kind, Kind::Elastic);
        assert_eq!(form.profile.cfg.port, 9200);

        let (_, shapes) = frame(&mut form, &ctx, []);
        let drawn = texts(&shapes);
        for label in ["Host or URL", "Default index (optional)", "Authentication"] {
            assert!(drawn.contains(&label), "{label} is missing");
        }
    }

    // the SQL Server check asks for a user name, which refuses every API-key profile; an empty host
    // is still no cluster to knock on.
    #[test]
    fn an_elasticsearch_profile_saves_without_a_user_but_not_without_a_host() {
        let cluster = Profile {
            kind: Kind::Elastic,
            cfg: ConnConfig {
                user: String::new(),
                port: 9200,
                ..saved(3, "search").cfg
            },
            ..saved(3, "search")
        };
        let (mut form, ctx) = open(cluster.clone());
        assert!(matches!(
            press(&mut form, &ctx, "Save"),
            Some(FormAction::Save { .. })
        ));

        let mut nowhere = cluster;
        nowhere.cfg.host = String::new();
        let (mut form, ctx) = open(nowhere);
        assert_eq!(press(&mut form, &ctx, "Save"), None);
        assert_eq!(form.error.as_deref(), Some("Enter a host name or address."));
    }

    // a typed `http://u:p@h:9200` saved as is keeps the password in profiles.host, the history key and the status bar.
    #[test]
    fn userinfo_in_an_elasticsearch_host_moves_to_user_and_password() {
        let mut cluster = saved(3, "search");
        cluster.kind = Kind::Elastic;
        cluster.cfg.host = "http://u:p@example.test:9200".into();
        cluster.cfg.user = String::new();
        let (mut form, ctx) = open(cluster);
        let Some(FormAction::Save { profile, password }) = press(&mut form, &ctx, "Save") else {
            panic!("Save asks for a save");
        };
        assert_eq!(profile.cfg.host, "http://example.test:9200");
        assert_eq!(profile.cfg.user, "u");
        assert_eq!(password.as_deref(), Some("p"));
    }

    // each branch of the split: a dropped guard wipes a typed password, `split_once` leaks half of a password containing
    // `@` into the host, a lost path or case-sensitive scheme saves a different cluster.
    #[test]
    fn the_userinfo_split_keeps_what_is_not_userinfo() {
        // (kind, typed host, typed password, saved host, saved user, saved password)
        let cases = [
            (
                Kind::Elastic,
                "https://u@example.test:9200",
                "typed",
                "https://example.test:9200",
                "u",
                Some("typed"),
            ),
            (
                Kind::Elastic,
                "http://u:p@ss@example.test:9200",
                "",
                "http://example.test:9200",
                "u",
                Some("p@ss"),
            ),
            (
                Kind::Elastic,
                "HTTP://u:p@example.test:9200/es/",
                "",
                "HTTP://example.test:9200/es/",
                "u",
                Some("p"),
            ),
            (
                Kind::Elastic,
                " http://u:p@example.test:9200 ",
                "",
                "http://example.test:9200",
                "u",
                Some("p"),
            ),
            (
                Kind::Elastic,
                "http://example.test:9200/a@b",
                "",
                "http://example.test:9200/a@b",
                "",
                None,
            ),
            (
                Kind::Mssql,
                "http://u:p@example.test",
                "",
                "http://u:p@example.test",
                "sa",
                None,
            ),
        ];
        for (kind, host, typed, saved_host, user, password) in cases {
            let mut cluster = saved(3, "search");
            cluster.kind = kind;
            cluster.cfg.host = host.into();
            cluster.cfg.user = if kind == Kind::Mssql { "sa" } else { "" }.into();
            cluster.cfg.port = 9200;
            let (mut form, ctx) = open(cluster);
            form.password = typed.into();
            let Some(FormAction::Save {
                profile,
                password: saved,
            }) = press(&mut form, &ctx, "Save")
            else {
                panic!("{host} asks for a save");
            };
            assert_eq!(profile.cfg.user, user, "{host}");
            assert_eq!(
                saved.as_deref(),
                password.or((!typed.is_empty()).then_some(typed)),
                "{host}"
            );
            assert!(
                profile.cfg.host.trim() == saved_host || profile.cfg.host == saved_host,
                "{host}: {}",
                profile.cfg.host
            );
        }
    }

    // a Default that only repaints the swatch keeps a colour the user handed back to the environment.
    #[test]
    fn the_default_button_hands_the_colour_back_to_the_environment() {
        let mut picked = cache(1);
        picked.color = Some([0x12, 0x34, 0x56]);
        let (mut form, ctx) = open(picked);
        assert_eq!(press(&mut form, &ctx, DEFAULT_COLOUR), None);
        assert_eq!(form.profile.color, None);
    }

    // a preview painted in the environment colour whatever was picked hides the colour the profile
    // will be drawn in, and one painted from an empty swatch shows grey.
    #[test]
    fn the_preview_pill_carries_the_colour_of_the_profile() {
        let mut picked = saved(1, "cache");
        picked.color = Some([0x12, 0x34, 0x56]);
        let (mut form, ctx) = open(picked);
        let (_, shapes) = frame(&mut form, &ctx, []);
        assert!(
            framed_in(&shapes, egui::Color32::from_rgb(0x12, 0x34, 0x56)),
            "the picked colour"
        );

        let (mut form, ctx) = open(saved(2, "example"));
        let (_, shapes) = frame(&mut form, &ctx, []);
        assert!(
            framed_in(&shapes, environment_color(Environment::Acceptance)),
            "the environment colour"
        );
    }

    // a Save that rebuilds the profile field by field drops the colour the picker set.
    #[test]
    fn a_picked_colour_is_saved_with_the_profile() {
        let stored = saved(1, "example");
        let (mut form, ctx) = open(stored.clone());
        form.profile.color = Some([0x12, 0x34, 0x56]);
        assert_eq!(
            press(&mut form, &ctx, "Save"),
            Some(FormAction::Save {
                profile: Box::new(Profile {
                    color: Some([0x12, 0x34, 0x56]),
                    ..stored
                }),
                password: None,
            })
        );
    }

    // a field rebuilt from the profile every frame throws away what the user typed into it.
    #[test]
    fn what_is_typed_into_the_database_field_is_saved() {
        let stored = saved(1, "example");
        let (mut form, ctx) = open(stored);
        type_in(&mut form, &ctx, "the login's default", "sales");
        let (_, shapes) = frame(&mut form, &ctx, []);
        assert!(texts(&shapes).contains(&"sales"), "the field keeps it");

        let Some(FormAction::Save { profile, .. }) = press(&mut form, &ctx, "Save") else {
            panic!("the typed database saves");
        };
        assert_eq!(profile.cfg.database.as_deref(), Some("sales"));
    }

    // a Redis profile without an address is a connection that cannot be tried.
    #[test]
    fn a_redis_profile_needs_an_address() {
        let mut unusable = cache(1);
        unusable.cfg.host = String::new();
        let (mut form, ctx) = open(unusable);
        assert_eq!(press(&mut form, &ctx, "Save"), None);
        assert_eq!(form.error.as_deref(), Some("Enter a host name or address."));
    }

    // a Redis index the server does not have opens database 0, or fails on the first command; an
    // index saved with the spaces around it reaches the server as text nobody can parse.
    #[test]
    fn a_redis_database_is_an_index_the_server_has() {
        for database in ["16", "-1", "cache"] {
            let (mut form, ctx) = open(cache(1));
            type_in(&mut form, &ctx, "0", database);
            assert_eq!(press(&mut form, &ctx, "Save"), None, "{database}");
            assert_eq!(
                form.error.as_deref(),
                Some("Enter a database index between 0 and 15."),
                "{database}"
            );
        }

        for (typed, index) in [("15", Some("15")), (" 7 ", Some("7")), ("  ", None)] {
            let (mut form, ctx) = open(cache(1));
            type_in(&mut form, &ctx, "0", typed);
            let Some(FormAction::Save { profile, .. }) = press(&mut form, &ctx, "Save") else {
                panic!("{typed:?} saves");
            };
            assert_eq!(profile.cfg.database.as_deref(), index, "{typed:?}");
        }
    }

    // the default Redis ACL user has no name: a form that demands a user locks out the only login a
    // server without ACLs has.
    #[test]
    fn a_redis_profile_saves_without_a_user() {
        let mut anonymous = cache(1);
        anonymous.cfg.user = String::new();
        let (mut form, ctx) = open(anonymous);
        let Some(FormAction::Save { profile, password }) = press(&mut form, &ctx, "Save") else {
            panic!("a Redis profile without a user saves");
        };
        assert_eq!(profile.cfg.user, "");
        assert_eq!(password, None);
    }

    // a picker whose change is never read leaves the pill, and the saved profile, on the old colour.
    #[test]
    fn the_colour_picker_writes_its_colour_into_the_profile() {
        let (mut form, ctx) = open(saved(1, "example"));
        assert_eq!(form.profile.color, None, "an untouched swatch");

        let (_, shapes) = frame(&mut form, &ctx, []);
        let swatch = swatch(&shapes, environment_color(Environment::Acceptance));
        frame(&mut form, &ctx, click(swatch));
        let (_, shapes) = frame(&mut form, &ctx, []);
        let red = center_from(&shapes, "R ");
        drag(&mut form, &ctx, red, 40.0);

        assert!(form.profile.color.is_some(), "the picker wrote a colour");
    }

    /// Empty the host field of the form, click it and type `text` into it, as a pasted address.
    fn type_host(form: &mut ProfileForm, ctx: &egui::Context, text: &str) {
        form.profile.cfg.host.clear();
        let (_, shapes) = frame(form, ctx, []);
        let field = center(&shapes, "Host or URL") + egui::vec2(150.0, 0.0);
        frame(form, ctx, click(field));
        let typed: Vec<egui::Event> = text
            .chars()
            .map(|letter| egui::Event::Text(letter.to_string()))
            .collect();
        frame(form, ctx, typed);
    }

    /// A stored Elasticsearch profile on basic authentication.
    fn search() -> Profile {
        let mut elastic = profile("", "search", Environment::Test);
        elastic.kind = Kind::Elastic;
        elastic.cfg.user = "sa".into();
        elastic
    }

    /// A new Elasticsearch form, not yet saved.
    fn new_search() -> Profile {
        Profile {
            id: None,
            ..search()
        }
    }

    // A None that only hides the fields keeps the typed user and password in the saved profile and
    // sends them to a server that wants none.
    #[test]
    fn choosing_none_hides_user_and_password_and_saves_no_credentials() {
        let (mut form, ctx) = open(search());
        type_in(&mut form, &ctx, "keeps the stored password", "secret");

        pick_kind(&mut form, &ctx, "Basic (user + password)", "None");

        let (_, shapes) = frame(&mut form, &ctx, []);
        let drawn = texts(&shapes);
        assert!(!drawn.contains(&"User"), "the user field is hidden");
        assert!(!drawn.contains(&"Password"), "the password field is hidden");
        let Some(FormAction::Save { profile, password }) = press(&mut form, &ctx, "Save") else {
            panic!("a profile without credentials saves");
        };
        assert_eq!(profile.cfg.auth, Auth::None);
        assert_eq!(profile.cfg.user, "");
        assert_eq!(password, None, "the typed password is dropped");
    }

    // A pasted address without userinfo is a server without a login; one with userinfo, or a plain
    // host name, says nothing about a login and keeps the password.
    #[test]
    fn a_new_form_with_a_bare_url_starts_on_none() {
        for (typed, auth) in [
            ("http://example.test:9200", Auth::None),
            ("https://sa:secret@example.test:9200", Auth::Password),
            ("example.test", Auth::Password),
        ] {
            let (mut form, ctx) = open(new_search());
            type_host(&mut form, &ctx, typed);
            assert_eq!(form.profile.cfg.auth, auth, "{typed}");
        }
    }

    // A guess that overrides the user turns a saved profile, or a choice just made, into one that
    // sends no password to a server that wants one.
    #[test]
    fn a_bare_url_leaves_a_saved_profile_and_a_picked_choice_alone() {
        let (mut form, ctx) = open(search());
        type_host(&mut form, &ctx, "http://example.test:9200");
        assert_eq!(form.profile.cfg.auth, Auth::Password, "a saved profile");

        let (mut form, ctx) = open(new_search());
        pick_kind(&mut form, &ctx, "Basic (user + password)", "None");
        pick_kind(&mut form, &ctx, "None", "Basic (user + password)");
        type_host(&mut form, &ctx, "http://example.test:9200");
        assert_eq!(form.profile.cfg.auth, Auth::Password, "a picked choice");
    }

    // An API key sent with a user is sent as basic authentication and refused: the user field goes,
    // the password field asks for the key, and the saved profile has no user.
    #[test]
    fn choosing_an_api_key_hides_the_user_and_saves_none() {
        let (mut form, ctx) = open(search());
        pick_kind(&mut form, &ctx, "Basic (user + password)", "API key");

        let (_, shapes) = frame(&mut form, &ctx, []);
        let drawn = texts(&shapes);
        assert!(!drawn.contains(&"User"), "the user field is hidden");
        assert!(!drawn.contains(&"Password"), "the field asks for the key");
        type_in(&mut form, &ctx, "keeps the stored password", "secret");
        let Some(FormAction::Save { profile, password }) = press(&mut form, &ctx, "Save") else {
            panic!("an API key profile saves");
        };
        assert_eq!(profile.cfg.auth, Auth::Password);
        assert_eq!(profile.cfg.user, "");
        assert_eq!(password.as_deref(), Some("secret"));
    }

    // A stored profile without a user is an API key: opened as basic authentication, a save asks
    // for a user the cluster does not know.
    #[test]
    fn a_saved_profile_without_a_user_opens_on_its_api_key() {
        let mut keyed = search();
        keyed.cfg.user = String::new();
        let (mut form, ctx) = open(keyed);

        let (_, shapes) = frame(&mut form, &ctx, []);
        let drawn = texts(&shapes);
        assert!(drawn.contains(&"API key"), "the choice reads API key");
        assert!(!drawn.contains(&"User"), "the user field is hidden");
    }

    // A form that can only offer a SQL login cannot reach a server whose access runs on the domain
    // account; picking Windows has to save it and say what the user field wants.
    #[test]
    fn a_sql_server_form_offers_windows_and_saves_it() {
        let mut domain = saved(1, "example");
        domain.cfg.user = String::new();
        let (mut form, ctx) = open(domain);

        let (_, shapes) = frame(&mut form, &ctx, []);
        assert!(
            texts(&shapes).contains(&"SQL Server login"),
            "the choice reads SQL Server login"
        );
        assert!(
            !texts(&shapes).contains(&r"DOMAIN\user"),
            "a SQL login is not asked for a domain"
        );

        pick_kind(&mut form, &ctx, "SQL Server login", "Windows (NTLM)");

        let (_, shapes) = frame(&mut form, &ctx, []);
        let drawn = texts(&shapes);
        assert!(
            drawn.contains(&r"DOMAIN\user"),
            "the user field hints DOMAIN\\user"
        );
        assert!(
            drawn.contains(&"Password"),
            "Windows keeps the password field"
        );
        type_in(&mut form, &ctx, r"DOMAIN\user", r"ACME\ada");
        let Some(FormAction::Save { profile, .. }) = press(&mut form, &ctx, "Save") else {
            panic!("a Windows profile saves");
        };
        assert_eq!(profile.cfg.auth, Auth::Windows);
        assert_eq!(profile.cfg.user, r"ACME\ada");
    }

    // A SQL Server profile has no login-less authentication: one that arrives on None, from an older
    // file or another PC, would otherwise save a login with no user and no password.
    #[test]
    fn a_sql_server_profile_on_none_opens_on_a_password() {
        let mut none = saved(1, "example");
        none.cfg.auth = Auth::None;
        let (mut form, ctx) = open(none);

        let (_, shapes) = frame(&mut form, &ctx, []);
        assert!(
            texts(&shapes).contains(&"SQL Server login"),
            "the choice reads SQL Server login"
        );
        let Some(FormAction::Save { profile, .. }) = press(&mut form, &ctx, "Save") else {
            panic!("a SQL Server profile saves");
        };
        assert_eq!(profile.cfg.auth, Auth::Password);
    }

    // NTLM is a SQL Server login: offered for Redis or Elasticsearch it saves a profile whose
    // server cannot answer it.
    #[test]
    fn redis_and_elasticsearch_forms_do_not_offer_windows() {
        for profile in [cache(2), search()] {
            let (mut form, ctx) = open(profile);
            let (_, shapes) = frame(&mut form, &ctx, []);
            assert!(!texts(&shapes).contains(&"Windows (NTLM)"));
        }
    }

    // A kind switched away from SQL Server keeps a Windows login its server cannot answer, and one
    // switched to it lands on a login the server knows.
    #[test]
    fn switching_kind_moves_the_authentication_with_it() {
        let (mut form, ctx) = open(saved(1, "example"));
        pick_kind(&mut form, &ctx, "SQL Server login", "Windows (NTLM)");
        pick_kind(&mut form, &ctx, "SQL Server", "Redis");
        assert_eq!(form.profile.cfg.auth, Auth::Password);

        let (mut form, ctx) = open(cache(3));
        pick_kind(&mut form, &ctx, "Password", "None");
        pick_kind(&mut form, &ctx, "Redis", "SQL Server");
        assert_eq!(form.profile.cfg.auth, Auth::Password);
    }

    // A broker has no database and no login: a form that asks for those never gets the tenant, the
    // namespace or the issuer its connection is built from.
    #[test]
    fn the_pulsar_form_asks_for_its_url_scope_and_service_account() {
        let (mut form, ctx) = open(broker(1));
        let (_, shapes) = frame(&mut form, &ctx, []);
        let drawn = texts(&shapes);
        for label in [
            "Admin URL",
            TENANT_LABEL,
            NAMESPACE_LABEL,
            ISSUER_LABEL,
            "Client ID",
            "Client secret",
            "Audience",
            SERVICE_ACCOUNT_AUTH,
            PASTE_CREDENTIALS,
        ] {
            assert!(drawn.contains(&label), "{label} is missing");
        }
        assert!(!drawn.contains(&"Database"), "a broker has no database");
        assert!(!drawn.contains(&WINDOWS_AUTH), "a broker has no NTLM");

        // The broker's authentication is a choice of two; picking None puts the service account away.
        let (mut form, ctx) = open(broker(1));
        pick_kind(&mut form, &ctx, SERVICE_ACCOUNT_AUTH, NO_AUTH);
        assert_eq!(form.profile.cfg.auth, Auth::None);
        let (_, shapes) = frame(&mut form, &ctx, []);
        let drawn = texts(&shapes);
        assert!(
            !drawn.contains(&ISSUER_LABEL),
            "no service account, no issuer"
        );
        assert!(
            !drawn.contains(&PASTE_CREDENTIALS),
            "no service account, no paste"
        );
    }

    // The kind selector has to offer a broker with the fields it is browsed by: a profile switched
    // to Pulsar on the SQL Server port knocks on a port nothing listens on.
    #[test]
    fn the_pulsar_kind_is_offered_with_its_port_and_fields() {
        let (mut form, ctx) = open(profile("", "example", Environment::Dev));
        pick_kind(&mut form, &ctx, MSSQL, PULSAR);
        assert_eq!(form.profile.kind, Kind::Pulsar);
        assert_eq!(form.profile.cfg.port, 8080, "the port follows the engine");

        let (_, shapes) = frame(&mut form, &ctx, []);
        let drawn = texts(&shapes);
        for label in ["Admin URL", TENANT_LABEL, NAMESPACE_LABEL] {
            assert!(drawn.contains(&label), "{label} is missing");
        }
    }

    // A plain-HTTP broker is allowed, but the bearer token crosses that wire in the clear: the form
    // says so while a service account is set, and stops saying it the moment the connection is TLS.
    #[test]
    fn a_service_account_on_a_plain_url_is_warned_about_its_token() {
        let (mut form, ctx) = open(broker(1));
        let (_, shapes) = frame(&mut form, &ctx, []);
        assert!(texts(&shapes).contains(&PLAIN_TOKEN_WARNING));

        form.profile.cfg.host = "https://pulsar.example.test".into();
        form.profile.cfg.encrypt = true;
        let (_, shapes) = frame(&mut form, &ctx, []);
        assert!(
            !texts(&shapes).contains(&PLAIN_TOKEN_WARNING),
            "a TLS connection carries no warning"
        );

        form.profile.cfg.host = "http://pulsar-proxy.example.test".into();
        form.profile.cfg.encrypt = false;
        form.profile.cfg.auth = Auth::None;
        let (_, shapes) = frame(&mut form, &ctx, []);
        assert!(
            !texts(&shapes).contains(&PLAIN_TOKEN_WARNING),
            "without a service account no token travels"
        );
    }

    // The credentials.json a Pulsar client is handed is what an operator has in hand: pasting it has
    // to fill the four fields, and its secret belongs to the credential store, never the row.
    #[test]
    fn pasting_credentials_json_fills_the_service_account_and_keeps_its_secret_out_of_the_row() {
        let (mut form, ctx) = open(broker(1));
        press(&mut form, &ctx, PASTE_CREDENTIALS);
        type_in(
            &mut form,
            &ctx,
            CREDENTIALS_HINT,
            r#"{"issuer_url":"https://signin.example.test/am/oauth2","client_id":"ce-dashboard","client_secret":"hunter2","audience":"pulsar"}"#,
        );
        press(&mut form, &ctx, FILL_CREDENTIALS);

        assert_eq!(form.issuer_url, "https://signin.example.test/am/oauth2");
        assert_eq!(form.profile.cfg.user, "ce-dashboard");
        assert_eq!(form.password, "hunter2");
        assert_eq!(form.audience, "pulsar");
        assert_eq!(form.profile.cfg.auth, Auth::Password);

        let (profile, password) = form.prepared(true).expect("saved");
        assert_eq!(
            profile.cfg.issuer_url.as_deref(),
            Some("https://signin.example.test/am/oauth2")
        );
        assert_eq!(profile.cfg.user, "ce-dashboard");
        assert_eq!(profile.cfg.password, "", "the row holds no secret");
        assert_eq!(password.as_deref(), Some("hunter2"), "the store is told");
    }

    // A paste that is not a credentials.json — no JSON, the wrong shape, or one of the three fields
    // missing — leaves every field as it was and says what was wrong: half a service account saved is
    // a profile that connects unauthenticated.
    #[test]
    fn a_paste_that_is_not_a_credentials_json_changes_nothing() {
        for paste in [
            "token=abc",
            "[]",
            r#"{"issuer_url":"https://signin.example.test/am/oauth2","client_id":"ce"}"#,
            r#"{"issuer_url":"https://signin.example.test/am/oauth2","client_secret":"hunter2"}"#,
            r#"{"client_id":"ce","client_secret":"hunter2"}"#,
            r#"{"issuer_url":"","client_id":"ce","client_secret":"hunter2"}"#,
        ] {
            let (mut form, ctx) = open(broker(1));
            press(&mut form, &ctx, PASTE_CREDENTIALS);
            type_in(&mut form, &ctx, CREDENTIALS_HINT, paste);
            press(&mut form, &ctx, FILL_CREDENTIALS);

            assert!(form.error.is_some(), "{paste} was accepted");
            assert_eq!(
                form.issuer_url, "https://t-signin.example.test/am/oauth2",
                "{paste} changed the issuer"
            );
            assert_eq!(form.profile.cfg.user, "ce-pulsar-dashboard-service");
            assert!(form.password.is_empty(), "{paste} filled a secret");
        }
    }

    // The camelCase the Pulsar client itself writes, a `token_url` in place of an issuer, a paste with
    // a trailing newline and an audience left out all fill the same fields: the audience stays the
    // broker's default and the secret still goes to the credential store.
    #[test]
    fn every_shape_of_credentials_json_fills_the_service_account() {
        for (paste, issuer, audience) in [
            (
                r#"{"issuerUrl":"https://signin.example.test/am/oauth2","clientId":"ce","clientSecret":"hunter2"}"#,
                "https://signin.example.test/am/oauth2",
                "",
            ),
            (
                "{\"token_url\":\"https://signin.example.test/am/oauth2/access_token\",\"client_id\":\"ce\",\"client_secret\":\"hunter2\",\"audience\":\"pulsar\"}\n",
                "https://signin.example.test/am/oauth2",
                "pulsar",
            ),
        ] {
            let (mut form, ctx) = open(broker(1));
            press(&mut form, &ctx, PASTE_CREDENTIALS);
            type_in(&mut form, &ctx, CREDENTIALS_HINT, paste);
            press(&mut form, &ctx, FILL_CREDENTIALS);

            assert_eq!(form.issuer_url, issuer, "{paste}");
            assert_eq!(form.profile.cfg.user, "ce", "{paste}");
            assert_eq!(form.password, "hunter2", "{paste}");
            assert_eq!(form.audience, audience, "{paste}");
            assert!(form.error.is_none(), "{paste} was rejected");
        }
    }

    // A service account without its issuer or client id cannot mint a token; the profile that saves
    // without them connects unauthenticated and shows an empty broker.
    #[test]
    fn a_service_account_without_issuer_or_client_id_is_not_saved() {
        let (mut form, _) = open(broker(1));
        form.issuer_url.clear();
        let error = form.prepared(true).expect_err("no issuer");
        assert!(error.contains("issuer"), "{error}");

        let (mut form, _) = open(broker(2));
        form.profile.cfg.user.clear();
        let error = form.prepared(true).expect_err("no client id");
        assert!(error.contains("client id"), "{error}");

        let (mut form, _) = open(broker(3));
        form.profile.cfg.auth = Auth::None;
        assert!(form.prepared(true).is_ok(), "no service account, no issuer");
    }
}
