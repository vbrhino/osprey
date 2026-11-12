//! Dev Tools console text into requests: a `METHOD path` line starts a request, the lines up to the
//! next request line are its body, `#` and `//` lines are comments, `"""` strings become JSON strings.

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
    let mut in_literal = false;
    for (index, line) in text.lines().enumerate() {
        if in_literal {
            in_literal = literal_open_after(line, in_literal);
            body.push(line);
            continue;
        }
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
        in_literal = literal_open_after(line, in_literal);
        body.push(line);
    }
    if let Some(previous) = requests.last_mut() {
        previous.body = take_body(&mut body);
    }
    Ok(requests)
}

/// The method and path of a request line: a known method, whitespace, a path without spaces; leading
/// blanks are allowed.
fn request_line(line: &str) -> Option<(Method, &str)> {
    let (word, path) = line.trim_start().split_once(char::is_whitespace)?;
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
        Some(quoted_literals(&lines.join("\n")))
    }
}

/// Whether a `"""` literal is still open at the end of `line`, given whether one was open at its start.
fn literal_open_after(line: &str, open: bool) -> bool {
    open ^ (line.matches("\"\"\"").count() % 2 == 1)
}

/// The body with every `"""…"""` literal outside a JSON string replaced by the JSON string of its text.
fn quoted_literals(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    let mut in_string = false;
    let mut escaped = false;
    while let Some(c) = rest.chars().next() {
        if !in_string
            && let Some(inner) = rest.strip_prefix("\"\"\"")
            && let Some(end) = inner.find("\"\"\"")
        {
            out.push_str(&serde_json::Value::from(&inner[..end]).to_string());
            rest = &inner[end + 3..];
            continue;
        }
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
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

    // Pasted Kibana requests are often indented; refusing `  GET /_cat/health` fails the script.
    #[test]
    fn an_indented_request_line_is_a_request_line() {
        let requests = parse_console("  GET /_cat/health\n\tPOST /a").unwrap();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].path, "/_cat/health");
        assert_eq!(requests[1].method, Method::Post);
    }

    // The acceptance shape: a plain multi-line literal parses as the JSON string with a newline.
    #[test]
    fn a_multi_line_triple_quoted_value_parses() {
        let requests = parse_console("POST /a\n{\"q\": \"\"\"multi\nline\"\"\"}").unwrap();
        let body: serde_json::Value =
            serde_json::from_str(requests[0].body.as_deref().unwrap()).unwrap();
        assert_eq!(body["q"], "multi\nline");
    }

    // The line scan and the byte scan must agree: two literals on one line, quotes and backslashes inside
    // a literal, and escaped quotes in a plain string must neither split the request nor break the JSON.
    #[test]
    fn triple_quote_edge_cases_keep_one_request_and_valid_json() {
        let text = "POST /a\n{\"x\": \"\"\"a\"\"\", \"y\": \"\"\"say \"hi\" \\ no\nGET /z\"\"\", \"z\": \"p\\\"\\\"\\\"q\"}";
        let requests = parse_console(text).unwrap();
        assert_eq!(requests.len(), 1);
        let body: serde_json::Value =
            serde_json::from_str(requests[0].body.as_deref().unwrap()).unwrap();
        assert_eq!(body["x"], "a");
        assert_eq!(body["y"], "say \"hi\" \\ no\nGET /z");
        assert_eq!(body["z"], "p\"\"\"q");
    }

    // An unterminated `"""` swallows no request silently: the text stays as written and the rest of the
    // script is body, so the server reports the bad JSON instead of a wrong request going out.
    #[test]
    fn an_unterminated_triple_quote_is_left_as_written() {
        let requests = parse_console("POST /a\n{\"q\": \"\"\"open\nGET /b").unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(
            requests[0].body.as_deref(),
            Some("{\"q\": \"\"\"open\nGET /b")
        );
    }

    // Kibana's `"""` strings reach Elasticsearch as JSON strings; sent raw they are x_content_parse_exception.
    // A request-like or comment-like line inside one is text, not a request or a comment.
    #[test]
    fn a_triple_quoted_string_becomes_a_json_string() {
        let requests = parse_console(
            "POST /a/_search\n{\"q\": \"\"\"multi\nGET /x\n# keep\"\"\", \"s\": \"a\\\"b\"}\nGET /b",
        )
        .unwrap();
        assert_eq!(requests.len(), 2);
        let body: serde_json::Value =
            serde_json::from_str(requests[0].body.as_deref().unwrap()).unwrap();
        assert_eq!(body["q"], "multi\nGET /x\n# keep");
        assert_eq!(body["s"], "a\"b");
    }

    // An indented comment is still a comment; with the column-0 rule gone it must not turn into body.
    #[test]
    fn an_indented_comment_is_still_a_comment() {
        let requests = parse_console("GET /a\n  # note\n{\"x\":1}").unwrap();
        assert_eq!(requests[0].body.as_deref(), Some("{\"x\":1}"));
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
