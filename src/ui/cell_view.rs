//! Viewing one cell: long text in full, JSON and XML pretty-printed.

use std::sync::Arc;

use crate::ui::icons;

/// Text shown in place of a NULL value.
const NULL_TEXT: &str = "NULL";

/// The word on the button that puts the cell's text on the clipboard.
const COPY: &str = "Copy";

/// The indent one level of pretty-printed text gets.
const INDENT: &str = "  ";

/// Names the prettified text the viewer keeps between frames.
const CACHE: &str = "cell view prettified";

/// What kind of text a cell holds, and how it came back from [`prettify`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pretty {
    /// A JSON object or array, one value per line.
    Json,
    /// XML, one element per line.
    Xml,
    /// Anything else, as the server sent it.
    Text,
}

/// Detects JSON (object/array) or XML (starts with '<'), returns the pretty text; Text when neither parses.
pub fn prettify(text: &str) -> (Pretty, String) {
    let trimmed = text.trim();
    if (trimmed.starts_with('{') || trimmed.starts_with('['))
        && let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed)
        && let Ok(pretty) = serde_json::to_string_pretty(&value)
    {
        return (Pretty::Json, pretty);
    }
    if trimmed.starts_with('<')
        && let Some(pretty) = pretty_xml(trimmed)
    {
        return (Pretty::Xml, pretty);
    }
    (Pretty::Text, text.to_owned())
}

/// Shows one cell: its column, what kind of text it holds, the text in a read-only scrollable
/// monospace view, and a button that copies it.
pub fn show_cell(ui: &mut egui::Ui, column: &str, value: Option<&str>) {
    let Some(value) = value else {
        ui.heading(column);
        ui.weak(NULL_TEXT);
        return;
    };

    let (kind, text) = prettified(ui, value);
    ui.horizontal(|ui| {
        ui.heading(column);
        ui.weak(kind.label());
        if ui.button(format!("{} {COPY}", icons::COPY)).clicked() {
            ui.ctx().copy_text(String::from(&*text));
        }
    });
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add(egui::Label::new(egui::RichText::new(&*text).monospace()));
    });
}

/// The cell's text in its pretty-printed form, kept between frames: repainting a multi-megabyte XML
/// or JSON column must not parse it again. One entry per viewer [`egui::Ui`], replaced as soon as
/// that viewer is shown another cell.
fn prettified(ui: &egui::Ui, value: &str) -> (Pretty, Arc<str>) {
    let id = ui.make_persistent_id(CACHE);
    ui.ctx().data_mut(|data| {
        let shown = data.get_temp_mut_or_insert_with(id, || Prettified::of(value));
        if shown.value != value {
            *shown = Prettified::of(value);
        }
        (shown.kind, Arc::clone(&shown.text))
    })
}

/// The prettified text of one cell, with the text it was made from.
#[derive(Clone)]
struct Prettified {
    /// The cell text `kind` and `text` were made from.
    value: String,
    /// What that text is.
    kind: Pretty,
    /// Its pretty-printed form, shared with every frame that shows it.
    text: Arc<str>,
}

impl Prettified {
    /// The prettified form of `value`.
    fn of(value: &str) -> Self {
        let (kind, text) = prettify(value);
        Self {
            value: value.to_owned(),
            kind,
            text: Arc::from(text),
        }
    }
}

impl Pretty {
    /// The word the viewer labels the cell with.
    fn label(self) -> &'static str {
        match self {
            Pretty::Json => "JSON",
            Pretty::Xml => "XML",
            Pretty::Text => "Text",
        }
    }
}

/// The XML of `text` with one element per line, indented per element depth; `None` when it is not XML.
fn pretty_xml(text: &str) -> Option<String> {
    let document = roxmltree::Document::parse(text).ok()?;
    let mut out = String::new();
    write_element(&mut out, document.root_element(), 0);
    Some(out)
}

/// Writes `element` and its descendants indented `depth` levels: its attributes and the namespace
/// declarations it adds on the opening tag, its text kept, comments and processing instructions left
/// out, and the whitespace between elements left out because it is layout rather than content.
fn write_element(out: &mut String, element: roxmltree::Node<'_, '_>, depth: usize) {
    push_indent(out, depth);
    out.push('<');
    write_name(
        out,
        element,
        element.tag_name().namespace(),
        element.tag_name().name(),
    );

    for (prefix, uri) in added_namespaces(element) {
        out.push_str(" xmlns");
        if let Some(prefix) = prefix {
            out.push(':');
            out.push_str(prefix);
        }
        out.push_str("=\"");
        escape(out, uri);
        out.push('"');
    }
    for attribute in element.attributes() {
        out.push(' ');
        write_name(out, element, attribute.namespace(), attribute.name());
        out.push_str("=\"");
        escape(out, attribute.value());
        out.push('"');
    }

    if !element.children().any(|child| child.is_element()) {
        let text = element
            .children()
            .filter(|child| child.is_text())
            .filter_map(|child| child.text())
            .collect::<String>();
        let text = text.trim();
        if text.is_empty() {
            out.push_str(" />");
            return;
        }
        out.push('>');
        escape(out, text);
        write_closing_tag(out, element);
        return;
    }

    out.push('>');
    for child in element.children() {
        match child.node_type() {
            roxmltree::NodeType::Element => {
                out.push('\n');
                write_element(out, child, depth + 1);
            }
            roxmltree::NodeType::Text => {
                if let Some(text) = child.text().map(str::trim)
                    && !text.is_empty()
                {
                    out.push('\n');
                    push_indent(out, depth + 1);
                    escape(out, text);
                }
            }
            _ => {}
        }
    }
    out.push('\n');
    push_indent(out, depth);
    write_closing_tag(out, element);
}

/// Writes `depth` levels of indent.
fn push_indent(out: &mut String, depth: usize) {
    for _ in 0..depth {
        out.push_str(INDENT);
    }
}

/// Writes `local` as it was written in the document: under the prefix bound to `namespace` here.
fn write_name(
    out: &mut String,
    element: roxmltree::Node<'_, '_>,
    namespace: Option<&str>,
    local: &str,
) {
    if let Some(prefix) = namespace.and_then(|uri| element.lookup_prefix(uri)) {
        out.push_str(prefix);
        out.push(':');
    }
    out.push_str(local);
}

/// The closing tag of `element`.
fn write_closing_tag(out: &mut String, element: roxmltree::Node<'_, '_>) {
    out.push_str("</");
    let tag = element.tag_name();
    write_name(out, element, tag.namespace(), tag.name());
    out.push('>');
}

/// The namespaces `element` declares itself: the ones in its scope that its parent has not declared.
///
/// `roxmltree` keeps them out of [`roxmltree::Node::attributes`], while the prefixes it reports for
/// names depend on them, so they are printed as the attributes they were in the source.
fn added_namespaces<'a>(element: roxmltree::Node<'a, '_>) -> Vec<(Option<&'a str>, &'a str)> {
    let parent: Vec<(Option<&str>, &str)> = element
        .parent_element()
        .into_iter()
        .flat_map(|parent| parent.namespaces())
        .map(|namespace| (namespace.name(), namespace.uri()))
        .collect();
    element
        .namespaces()
        .map(|namespace| (namespace.name(), namespace.uri()))
        .filter(|pair| !parent.contains(pair))
        .collect()
}

/// `text` with the XML metacharacters escaped, so what is printed parses as XML again.
fn escape(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // the point of the viewer is the layout: serde's plain writer puts the whole document on one
    // line, which is the column the user already had.
    #[test]
    fn json_is_written_one_value_per_line() {
        assert_eq!(
            prettify(r#"{"a":1,"b":[1,2]}"#),
            (
                Pretty::Json,
                "{\n  \"a\": 1,\n  \"b\": [\n    1,\n    2\n  ]\n}".to_owned()
            )
        );
    }

    // a column is padded with newlines: detecting on the first byte of the raw value calls both a
    // JSON and an XML column plain text.
    #[test]
    fn padding_does_not_hide_json_or_xml() {
        assert_eq!(prettify("\n  [1,2]  \n").0, Pretty::Json);
        assert_eq!(prettify("\n  <a/>  \n").0, Pretty::Xml);
    }

    // only an object or an array is worth prettifying: a number, a quoted string, or a bracket that
    // is no JSON at all, has to come back exactly as it was.
    #[test]
    fn only_an_object_or_an_array_counts_as_json() {
        for text in ["42", "\"a string\"", "[object]", "{\"a\":"] {
            assert_eq!(prettify(text), (Pretty::Text, text.to_owned()), "{text}");
        }
    }

    // plain text is the common case: it comes back byte for byte, surrounding whitespace included.
    #[test]
    fn plain_text_comes_back_unchanged() {
        let text = "  last login: Monday\n  ";
        assert_eq!(prettify(text), (Pretty::Text, text.to_owned()));
    }

    // every element one line deeper than its parent, and closing at the depth it opened at, with
    // its attributes and its text on it: a printer that drops either loses what the user opened the
    // cell for.
    #[test]
    fn xml_indents_each_element_one_level_deeper() {
        assert_eq!(
            prettify("<a x=\"1\"><b>hi</b><c><d/></c></a>"),
            (
                Pretty::Xml,
                "<a x=\"1\">\n  <b>hi</b>\n  <c>\n    <d />\n  </c>\n</a>".to_owned()
            )
        );
    }

    // the whitespace between two elements is layout, not content: printed as text it comes back as
    // stray lines inside every element.
    #[test]
    fn the_whitespace_between_elements_is_dropped() {
        assert_eq!(
            prettify("<a>   <b>x</b>   </a>"),
            (Pretty::Xml, "<a>\n  <b>x</b>\n</a>".to_owned())
        );
    }

    // an element can hold text between its children: printing text only for elements without any
    // drops the note the user opened the cell to read.
    #[test]
    fn text_between_child_elements_keeps_its_place() {
        assert_eq!(
            prettify("<a>note<b/>tail</a>"),
            (Pretty::Xml, "<a>\n  note\n  <b />\n  tail\n</a>".to_owned())
        );
    }

    // a value holds the characters that make XML: unescaped, the text the user copies no longer
    // parses, and an unescaped quote ends the attribute early.
    #[test]
    fn text_and_attribute_values_are_escaped() {
        assert_eq!(
            prettify(r#"<a t="say &quot;hi&quot;">&lt;tag&gt; &amp;</a>"#),
            (
                Pretty::Xml,
                r#"<a t="say &quot;hi&quot;">&lt;tag&gt; &amp;</a>"#.to_owned()
            )
        );
    }

    // roxmltree reports names without their prefix and keeps namespace declarations out of the
    // attribute list: local names alone collide two attributes that share one, and every prefix in
    // the copied text loses the binding it needs.
    #[test]
    fn namespace_declarations_and_prefixed_names_are_kept() {
        assert_eq!(
            prettify(r#"<r xmlns="urn:d" xmlns:p="urn:p"><e/><p:e p:a="1" a="2"/></r>"#),
            (
                Pretty::Xml,
                "<r xmlns=\"urn:d\" xmlns:p=\"urn:p\">\n  <e />\n  <p:e p:a=\"1\" a=\"2\" />\n</r>"
                    .to_owned()
            )
        );
    }

    // a document can open with a declaration and hold comments: they are not elements, and a printer
    // that stumbles over them shows the user the raw text instead of the tree.
    #[test]
    fn declaration_and_comment_are_left_out() {
        assert_eq!(
            prettify("<?xml version=\"1.0\"?><a><!-- note --><b/></a>"),
            (Pretty::Xml, "<a>\n  <b />\n</a>".to_owned())
        );
    }

    // a text column can start with `<`: only well-formed XML prettifies, and a parse failure has to
    // fall back to the text instead of showing nothing.
    #[test]
    fn xml_that_does_not_parse_stays_text() {
        for text in ["<a><b></a>", "< 3 and > 2", "<![CDATA[oops]]"] {
            assert_eq!(prettify(text), (Pretty::Text, text.to_owned()), "{text}");
        }
    }

    // a NULL has to say NULL, and in weak text: in normal text the user reads a value holding the
    // word NULL, and showing nothing leaves them staring at an empty cell.
    #[test]
    fn null_shows_the_word_in_weak_text() {
        let ctx = egui::Context::default();
        ctx.options_mut(|options| options.theme_preference = egui::ThemePreference::Dark);
        let drawn = show(&ctx, "payload", None, &[]);
        let weak = ctx.style_of(egui::Theme::Dark).visuals.weak_text_color();
        assert!(
            drawn
                .iter()
                .any(|(text, format, _)| text == NULL_TEXT && format.color == weak),
            "{drawn:?}"
        );
        assert!(drawn.iter().any(|(text, _, _)| text == "payload"));
    }

    // the label says which kind of text the cell holds, for every kind, and the value is drawn
    // monospace: without the label JSON and plain text look alike, without the font the indentation
    // the pretty printer just added is meaningless.
    #[test]
    fn every_cell_is_labelled_and_drawn_monospace() {
        for (value, label, drawn_value) in [
            ("{\"a\":1}", "JSON", "  \"a\": 1"),
            ("<a><b/></a>", "XML", "<b />"),
            ("last login: Monday", "Text", "last login: Monday"),
        ] {
            let ctx = egui::Context::default();
            let drawn = show(&ctx, "doc", Some(value), &[]);
            assert!(
                drawn.iter().any(|(text, _, _)| text == label),
                "{label} {drawn:?}"
            );
            let shown = drawn
                .iter()
                .find(|(text, _, _)| text.contains(drawn_value))
                .expect("the drawn value");
            assert_eq!(
                shown.1.font_id.family,
                egui::FontFamily::Monospace,
                "{label}"
            );
        }
    }

    // the prettified text is kept between frames, so it has to follow the cell: a viewer that is
    // shown another cell would otherwise go on showing the text of the one before it.
    #[test]
    fn the_viewer_follows_the_cell_it_is_shown() {
        let ctx = egui::Context::default();
        show(&ctx, "payload", Some("<a/>"), &[]);
        let drawn = show(&ctx, "payload", Some("<b/>"), &[]);
        assert!(
            drawn.iter().any(|(text, _, _)| text == "<b />"),
            "{drawn:?}"
        );
        assert!(!drawn.iter().any(|(text, _, _)| text.contains("<a />")));
    }

    // Copy hands over what the user sees, the prettified text, and not the raw column value they
    // opened the cell to avoid.
    #[test]
    fn copy_takes_the_prettified_text() {
        let ctx = egui::Context::default();
        let center = show(&ctx, "doc", Some("{\"a\":1}"), &[])
            .into_iter()
            .find(|(text, _, _)| text == &format!("{} {COPY}", icons::COPY))
            .expect("the drawn button")
            .2
            .center();
        let press = egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        let release = egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        };
        let (_, copied) = frame(&ctx, "doc", Some("{\"a\":1}"), &[press, release]);
        assert_eq!(copied, "{\n  \"a\": 1\n}");
    }

    /// One frame of the viewer for one cell: every run of text it drew, with its format and the
    /// rect it was drawn in, and the text the frame asked the platform to copy.
    fn frame(
        ctx: &egui::Context,
        column: &str,
        value: Option<&str>,
        events: &[egui::Event],
    ) -> (Vec<(String, egui::TextFormat, egui::Rect)>, String) {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_max(
                    egui::Pos2::ZERO,
                    egui::pos2(800.0, 600.0),
                )),
                events: events.to_vec(),
                ..Default::default()
            },
            |ui| show_cell(ui, column, value),
        );
        output.textures_delta.clear();
        let drawn = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => text.galley.job.sections.first().map(|section| {
                    (
                        text.galley.job.text.clone(),
                        section.format.clone(),
                        text.galley.rect.translate(text.pos.to_vec2()),
                    )
                }),
                _ => None,
            })
            .collect();
        let copied = output
            .platform_output
            .commands
            .iter()
            .find_map(|command| match command {
                egui::OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default();
        (drawn, copied)
    }

    /// One frame of the viewer: the text it drew, with its format and rect.
    fn show(
        ctx: &egui::Context,
        column: &str,
        value: Option<&str>,
        events: &[egui::Event],
    ) -> Vec<(String, egui::TextFormat, egui::Rect)> {
        frame(ctx, column, value, events).0
    }
}
