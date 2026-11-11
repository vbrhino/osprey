//! Dev Tools console text into requests: a `METHOD path` line at column 0 starts a request, the lines
//! up to the next request line are its body, `#` and `//` lines are comments.

/// The HTTP method a console request line asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Head,
    Post,
    Put,
    Delete,
    Patch,
}

/// One console request: its method, its path starting with `/` with the query string kept, its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EsRequest {
    pub method: Method,
    pub path: String,
    pub body: Option<String>,
}

/// Console text into requests; text before the first request line is an error naming its line number.
pub fn parse_console(text: &str) -> Result<Vec<EsRequest>, String> {
    let mut requests: Vec<EsRequest> = Vec::new();
    let mut body: Vec<&str> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if let Some((method, path)) = request_line(line) {
            if let Some(previous) = requests.last_mut() {
                previous.body = take_body(&mut body);
            }
            requests.push(EsRequest {
                method,
                path: path_of(path),
                body: None,
            });
            continue;
        }
        if is_comment(line) {
            continue;
        }
        if requests.is_empty() {
            if !line.trim().is_empty() {
                return Err(format!(
                    "line {}: expected a request line, found {line:?}",
                    index + 1
                ));
            }
            continue;
        }
        body.push(line);
    }
    if let Some(previous) = requests.last_mut() {
        previous.body = take_body(&mut body);
    }
    Ok(requests)
}

/// The method and path of a request line: a known method at column 0, whitespace, a path without spaces.
fn request_line(line: &str) -> Option<(Method, &str)> {
    let (word, path) = line.split_once(char::is_whitespace)?;
    let path = path.trim();
    if path.is_empty() || path.contains(char::is_whitespace) {
        return None;
    }
    Some((method_of(word)?, path))
}

/// The method a request line starts with, in any case.
fn method_of(word: &str) -> Option<Method> {
    match word.to_ascii_uppercase().as_str() {
        "GET" => Some(Method::Get),
        "HEAD" => Some(Method::Head),
        "POST" => Some(Method::Post),
        "PUT" => Some(Method::Put),
        "DELETE" => Some(Method::Delete),
        "PATCH" => Some(Method::Patch),
        _ => None,
    }
}

/// The path as written, with the leading `/` that Dev Tools lets you leave out.
fn path_of(path: &str) -> String {
    if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    }
}

/// A line whose first non-blank characters are `#` or `//`.
fn is_comment(line: &str) -> bool {
    let rest = line.trim_start();
    rest.starts_with('#') || rest.starts_with("//")
}

/// The collected body lines as written, without the blank lines that trail them.
fn take_body(lines: &mut Vec<&str>) -> Option<String> {
    let mut lines = std::mem::take(lines);
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::{EsRequest, Method, parse_console};

    // The shape of the console: the request line becomes the request, the lines after it its body.
    #[test]
    fn a_request_line_and_the_lines_after_it_are_its_body() {
        assert_eq!(
            parse_console("GET /orders/_search\n{\"size\": 1}"),
            Ok(vec![EsRequest {
                method: Method::Get,
                path: "/orders/_search".to_owned(),
                body: Some("{\"size\": 1}".to_owned()),
            }])
        );
    }

    // Dev Tools allows leaving out the leading `/`; not adding it addresses a path Elasticsearch has not.
    #[test]
    fn a_path_without_a_leading_slash_gets_one() {
        assert_eq!(
            parse_console("GET orders/_search\nPOST _count").unwrap(),
            [
                EsRequest {
                    method: Method::Get,
                    path: "/orders/_search".to_owned(),
                    body: None,
                },
                EsRequest {
                    method: Method::Post,
                    path: "/_count".to_owned(),
                    body: None,
                },
            ]
        );
    }

    // A method word matches in any case: matching case-sensitively drops `get /a` as unparseable text.
    #[test]
    fn method_words_match_in_any_case() {
        let requests =
            parse_console("get /a\nHEAD /b\nPost /c\npUt /d\nDELETE /e\nPatCh /f").unwrap();
        assert_eq!(
            requests.iter().map(|req| req.method).collect::<Vec<_>>(),
            [
                Method::Get,
                Method::Head,
                Method::Post,
                Method::Put,
                Method::Delete,
                Method::Patch
            ]
        );
    }

    // A body ends where the next request line starts, and a request with no body lines has None, not Some("").
    #[test]
    fn requests_follow_each_other_and_a_request_without_body_lines_has_no_body() {
        assert_eq!(
            parse_console("GET /a\n\nGET /b\n"),
            Ok(vec![
                EsRequest {
                    method: Method::Get,
                    path: "/a".to_owned(),
                    body: None,
                },
                EsRequest {
                    method: Method::Get,
                    path: "/b".to_owned(),
                    body: None,
                },
            ])
        );
    }

    // NDJSON stays multi-line and only the blank lines that trail a body go: joining the lines or keeping the
    // blanks would send a body that is not what was typed.
    #[test]
    fn body_lines_are_kept_as_written_and_trailing_blank_lines_trimmed() {
        let requests =
            parse_console("POST /_bulk\n{\"index\":{}}\n\n{\"x\":1}\n\n\nGET /a").unwrap();
        assert_eq!(
            requests[0].body.as_deref(),
            Some("{\"index\":{}}\n\n{\"x\":1}")
        );
        assert_eq!(requests[1].body, None);
    }

    // A comment line never reaches a body: a `#` line between a body and the next request would otherwise
    // be sent to the server as part of that body.
    #[test]
    fn comment_lines_are_skipped() {
        let requests =
            parse_console("# note\n// other\nGET /a\n{\"size\":1}\n# after the body\n\nGET /b")
                .unwrap();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].body.as_deref(), Some("{\"size\":1}"));
    }

    // Text before the first request line is a mistake in the script; the error names its line to find it.
    #[test]
    fn text_before_the_first_request_line_is_an_error_naming_the_line() {
        let error = parse_console("\n# fine\noops\nGET /a").unwrap_err();
        assert!(error.contains("line 3"), "{error}");
    }

    // Only a line that really forms a request starts one: anything else at column 0, an unknown word or a
    // method without a path, is body text of the request before it.
    #[test]
    fn a_line_at_column_0_that_is_not_a_request_line_is_body_text() {
        let requests = parse_console("GET /a\nFOO bar\nGET\nGET /b").unwrap();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].body.as_deref(), Some("FOO bar\nGET"));
    }

    // A request line starts at column 0: an indented method word is body text, otherwise a body line that
    // mentions a method splits the request in two.
    #[test]
    fn an_indented_method_word_is_not_a_request_line() {
        let requests = parse_console("GET /a\n  GET /b").unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].body.as_deref(), Some("  GET /b"));
    }

    // The query string belongs to the path: `/_cat/indices?v` asks for the verbose form.
    #[test]
    fn a_query_string_stays_in_the_path() {
        assert_eq!(
            parse_console("GET /_cat/indices?v=format&h=index").unwrap()[0].path,
            "/_cat/indices?v=format&h=index"
        );
    }
}
