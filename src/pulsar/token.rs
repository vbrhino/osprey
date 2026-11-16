//! The service-account token: minted by hand at the issuer's `access_token` endpoint over the same
//! `ureq` agent the broker requests run on, kept in memory until it is about to expire.

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use serde_json::Value;
use ureq::Agent;
use ureq::http::{self, Response};

use crate::engine::http::{base64, excerpt};
use crate::pulsar::protocol::PulsarConfig;

/// How long before its expiry a token is minted again.
const RENEW_BEFORE: Duration = Duration::from_secs(60);
/// The lifetime assumed for a token whose issuer names no `expires_in`.
const UNKNOWN_LIFETIME: Duration = Duration::from_secs(300);
/// The longest lifetime honoured: an issuer naming a larger one would run the thread out of `Instant`.
const LONGEST_LIFETIME: Duration = Duration::from_secs(86_400);

/// An access token and the moment it is minted again. Its value is never formatted.
pub struct Token {
    value: String,
    renews_at: Instant,
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Token")
            .field("value", &"***")
            .finish_non_exhaustive()
    }
}

impl Token {
    /// Whether this token still answers at the broker: false once it is due to be minted again.
    pub fn usable(&self, now: Instant) -> bool {
        now < self.renews_at
    }

    /// The `Authorization` header value the broker takes this token in.
    pub fn header(&self) -> String {
        format!("Bearer {}", self.value)
    }
}

/// Mints a token for `config`'s service account: `POST <issuer>/access_token` as a form with
/// `grant_type=client_credentials` and the profile's audience, the client id and secret as basic auth.
pub fn mint(agent: &Agent, config: &PulsarConfig) -> Result<Token, String> {
    let issuer = config.issuer_url.trim_end_matches('/');
    let body = format!(
        "grant_type=client_credentials&audience={}",
        form_encode(&config.audience)
    );
    let credentials = base64(format!("{}:{}", config.client_id, config.client_secret).as_bytes());
    let request = http::Request::builder()
        .method(http::Method::POST)
        .uri(format!("{issuer}/access_token"))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("Authorization", format!("Basic {credentials}"))
        .body(body)
        .map_err(|error| error.to_string())?;
    let mut response: Response<ureq::Body> = agent.run(request).map_err(|error| match error {
        ureq::Error::Timeout(_) => format!("no answer from the issuer {issuer}"),
        other => format!("the issuer {issuer} did not answer: {other}"),
    })?;
    let status = response.status().as_u16();
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|error| format!("the issuer {issuer} sent no answer: {error}"))?;
    if !(200..300).contains(&status) {
        return Err(format!(
            "the issuer refused the token: {status}: {}",
            excerpt(&text)
        ));
    }
    let answer: Value = serde_json::from_str(&text)
        .map_err(|_| format!("the issuer answered without a token: {issuer}"))?;
    let value = answer["access_token"]
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("the issuer answered without a token: {issuer}"))?
        .to_owned();
    let seconds = answer["expires_in"]
        .as_u64()
        .unwrap_or(UNKNOWN_LIFETIME.as_secs());
    let lifetime = Duration::from_secs(seconds).min(LONGEST_LIFETIME);
    // A token shorter than twice the renew window is renewed at half its lifetime, or it would be
    // minted again for every single request.
    let window = if lifetime > RENEW_BEFORE * 2 {
        RENEW_BEFORE
    } else {
        lifetime / 2
    };
    Ok(Token {
        value,
        renews_at: Instant::now() + lifetime - window,
    })
}

/// `text` as a form value: everything outside the characters a form carries unescaped as `%XX`.
fn form_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            let _ = write!(out, "{}", char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;
    use std::sync::mpsc;

    /// A one-shot issuer on a loopback port answering `status` with `body`, its request on the channel.
    fn fake_issuer(status: u16, body: &str) -> (PulsarConfig, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("free port");
        let port = listener.local_addr().expect("address").port();
        let (seen_tx, seen) = mpsc::channel();
        let body = body.to_owned();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("connection");
            let mut request = Vec::new();
            let mut buffer = [0u8; 4096];
            loop {
                let read = stream.read(&mut buffer).expect("request");
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..read]);
                let text = String::from_utf8_lossy(&request);
                if let Some(head) = text.find("\r\n\r\n") {
                    let length = text[..head]
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .and_then(|value| value.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if request.len() >= head + 4 + length {
                        break;
                    }
                }
            }
            let _ = seen_tx.send(String::from_utf8_lossy(&request).into_owned());
            let head = format!(
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream
                .write_all(head.as_bytes())
                .and_then(|()| stream.write_all(body.as_bytes()));
        });
        (
            PulsarConfig {
                issuer_url: format!("http://127.0.0.1:{port}"),
                client_id: "ce-pulsar-dashboard-service".to_owned(),
                client_secret: "hunter2".to_owned(),
                audience: "pulsar".to_owned(),
                ..PulsarConfig::default()
            },
            seen,
        )
    }

    /// The agent the worker mints with.
    fn agent() -> Agent {
        Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(5)))
            .build()
            .new_agent()
    }

    // The issuer only takes the grant the client id is entitled to: without basic auth, without the
    // grant type or without the audience, minting answers 400 and the broker never gets a token.
    #[test]
    fn minting_posts_the_grant_with_basic_auth() {
        let (config, seen) = fake_issuer(200, r#"{"access_token":"tok","expires_in":3600}"#);
        let token = mint(&agent(), &config).expect("token");

        assert_eq!(token.header(), "Bearer tok");
        let request = seen.recv_timeout(Duration::from_secs(5)).expect("request");
        assert!(request.starts_with("POST /access_token "), "{request}");
        assert!(request.contains("authorization: Basic"), "{request}");
        assert!(
            request.contains(&format!(
                "Basic {}",
                base64(b"ce-pulsar-dashboard-service:hunter2")
            )),
            "{request}"
        );
        assert!(
            request.ends_with("grant_type=client_credentials&audience=pulsar"),
            "{request}"
        );
    }

    // An audience with a character the form cannot carry unescaped (`+` reads as a space, `&` starts
    // a second field) is minted for the wrong audience and the broker refuses the token.
    #[test]
    fn an_audience_is_escaped_into_one_form_field() {
        let (config, seen) = fake_issuer(200, r#"{"access_token":"tok","expires_in":3600}"#);
        let config = PulsarConfig {
            audience: "a+b &c".to_owned(),
            ..config
        };
        mint(&agent(), &config).expect("token");

        let request = seen.recv_timeout(Duration::from_secs(5)).expect("request");
        assert!(request.ends_with("audience=a%2Bb%20%26c"), "{request}");
    }

    // A refused mint has to say who refused it without repeating what was sent: an error carrying the
    // request would put the client secret in the app's log and on the screen.
    #[test]
    fn a_refused_mint_names_the_issuer_and_not_the_secret() {
        let (config, _seen) = fake_issuer(400, r#"{"error":"invalid_client"}"#);
        let error = mint(&agent(), &config).expect_err("refused");

        assert!(error.contains("invalid_client"), "{error}");
        assert!(!error.contains("hunter2"), "{error}");
        assert!(
            !error.contains(&base64(b"ce-pulsar-dashboard-service:hunter2")),
            "{error}"
        );
    }

    // An answer without `access_token`, or one that is not JSON, is no token: taken as one, every
    // broker request goes out with an empty bearer and the user reads "unauthorized" instead.
    #[test]
    fn an_answer_without_a_token_fails_the_mint() {
        for body in [r#"{"token":"tok"}"#, "not json", r#"{"access_token":""}"#] {
            let (config, _seen) = fake_issuer(200, body);
            let error = mint(&agent(), &config).expect_err("no token");
            assert!(error.contains("without a token"), "{error}");
            assert!(!error.contains("hunter2"), "{error}");
        }
    }

    // A short-lived token (ForgeRock hands out 60 s ones) still has to be usable for the requests of
    // one browse: renewed at every request, minting costs a round trip per call; renewed only at its
    // expiry, the last request of the window goes out with a dead token.
    #[test]
    fn a_short_lived_token_is_renewed_at_half_its_lifetime() {
        let (config, _seen) = fake_issuer(200, r#"{"access_token":"tok","expires_in":60}"#);
        let token = mint(&agent(), &config).expect("token");
        assert!(token.usable(Instant::now()));

        let (config, _seen) = fake_issuer(200, r#"{"access_token":"tok","expires_in":3600}"#);
        let long = mint(&agent(), &config).expect("token");
        assert!(long.usable(Instant::now() + Duration::from_secs(3_539)));
        assert!(!long.usable(Instant::now() + Duration::from_secs(3_541)));
    }

    // An issuer that names no lifetime, one that says zero, and one past a day are three different
    // answers: the first two decide whether the next request mints again, the last one whether the
    // renewal moment runs past the clock.
    #[test]
    fn a_lifetime_is_defaulted_respected_and_clamped() {
        // No `expires_in`: the 300 s default, minted again a minute before it ends.
        let (config, _seen) = fake_issuer(200, r#"{"access_token":"tok"}"#);
        let token = mint(&agent(), &config).expect("token");
        assert!(token.usable(Instant::now() + Duration::from_secs(239)));
        assert!(!token.usable(Instant::now() + Duration::from_secs(241)));

        // A lifetime past a day is clamped to a day, so the renewal stays a moment the clock holds.
        let (config, _seen) =
            fake_issuer(200, r#"{"access_token":"tok","expires_in":99999999999}"#);
        let token = mint(&agent(), &config).expect("token");
        assert!(token.usable(Instant::now() + Duration::from_secs(86_339)));
        assert!(!token.usable(Instant::now() + Duration::from_secs(86_341)));

        // `expires_in: 0` is a token that is already past: the next request mints a new one.
        let (config, _seen) = fake_issuer(200, r#"{"access_token":"tok","expires_in":0}"#);
        let token = mint(&agent(), &config).expect("token");
        assert!(!token.usable(Instant::now()));
    }

    // The bearer itself never reaches a log line, a panic or an assert_eq! failure: the worker keeps
    // it in the state it holds between two requests, and that state is formatted when a command fails.
    #[test]
    fn a_token_prints_stars_and_never_its_value() {
        let (config, _seen) =
            fake_issuer(200, r#"{"access_token":"tok-abc123","expires_in":3600}"#);
        let token = mint(&agent(), &config).expect("token");

        let debug = format!("{token:?}");
        assert!(!debug.contains("tok-abc123"), "{debug}");
        assert!(debug.contains("***"), "{debug}");
    }
}
