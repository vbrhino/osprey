//! Console text into Pulsar requests: one `METHOD path` per line, `#` and `//` lines are comments.
//! A Pulsar request never carries a body, so a line that is not a request line is refused.

use crate::pulsar::protocol::{Method, PulsarRequest};

/// Console text into requests; text before an unrecognised line is an error naming its line number.
pub fn parse_console(text: &str) -> Result<Vec<PulsarRequest>, String> {
    let mut requests = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || is_comment(line) {
            continue;
        }
        let Some(request) = request_line(line) else {
            return Err(format!(
                "line {}: expected METHOD path, found {line:?}",
                index + 1
            ));
        };
        requests.push(request);
    }
    Ok(requests)
}

/// The request a line holds: a known method, whitespace, a path without spaces, `/` prefixed.
fn request_line(line: &str) -> Option<PulsarRequest> {
    let (word, path) = line.split_once(char::is_whitespace)?;
    let path = path.trim();
    if path.is_empty() || path.contains(char::is_whitespace) {
        return None;
    }
    let method = Method::parse(word)?;
    Some(PulsarRequest {
        method,
        path: if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        },
    })
}

/// A line whose first non-blank characters are `#` or `//`.
fn is_comment(line: &str) -> bool {
    line.starts_with('#') || line.starts_with("//")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pulsar::protocol::Method;

    // A script is more than its first line, and the header of a diagnostic script is comment text:
    // a parser that stopped at the first line or read a `#` line as a request runs one GET too few.
    #[test]
    fn every_request_line_of_a_script_is_read_and_comments_are_skipped() {
        let requests =
            parse_console("# tenants\n\nGET /admin/v2/tenants\nGET admin/v2/namespaces/public")
                .expect("script");
        assert_eq!(
            requests,
            [
                PulsarRequest {
                    method: Method::Get,
                    path: "/admin/v2/tenants".to_owned()
                },
                PulsarRequest {
                    method: Method::Get,
                    path: "/admin/v2/namespaces/public".to_owned()
                },
            ]
        );
    }

    // A path Dev Tools writes without its leading `/` still addresses the broker's root; taken as
    // relative it would be appended to the base URL's path prefix.
    #[test]
    fn a_path_keeps_its_leading_slash() {
        assert_eq!(
            parse_console("GET admin/v2/tenants")
                .expect("request")
                .first()
                .map(|request| request.path.as_str()),
            Some("/admin/v2/tenants")
        );
    }

    // Text that is not a request line — a JSON body, a method the gate cannot name, a path with a
    // space in it — is a request the gate cannot judge, so it fails the script instead of running it.
    #[test]
    fn text_that_is_not_a_request_line_names_its_line() {
        for script in [
            "GET /admin/v2/tenants\n{\"size\":1}",
            "BREW /admin/v2/tenants",
            "GET /admin/v2/tenants extra",
            "GET",
        ] {
            let error = parse_console(script).expect_err("not a request line");
            assert!(error.starts_with("line "), "{error}");
        }
    }
}
