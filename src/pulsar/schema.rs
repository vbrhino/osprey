//! The schema a broker holds for a topic: the one request that reads it, what its answer says, and
//! how a message's payload is read with it.
//!
//! A broker answers the schema of a topic it holds none for with a 404 naming no schema, which is a
//! topic shown without one rather than a read that failed.

use serde_json::Value;

use crate::pulsar::protocol::{Method, PulsarRequest};

/// The schema of one topic, as the broker answered it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TopicSchema {
    /// The topic as the admin API names it in a path: `tenant/namespace/name`.
    pub topic: String,
    /// What kind of schema the broker holds for it.
    pub kind: SchemaKind,
    /// The version the broker gives this definition.
    pub version: i64,
    /// The definition, on lines when it is JSON and as the broker wrote it when it is not.
    pub definition: String,
}

impl TopicSchema {
    /// The payload of a message as the page shows it under this schema.
    pub fn payload(&self, payload: &[u8]) -> Payload {
        match self.kind {
            SchemaKind::Avro => match avro_json(&self.definition, payload) {
                Ok(json) => Payload::Decoded(json),
                Err(why) => Payload::Corrupt(why),
            },
            // A JSON payload is already JSON text, a STRING payload is text and a BYTES payload is
            // whatever the producer sent: the value view gives each of them its shape.
            SchemaKind::Json | SchemaKind::String | SchemaKind::Bytes | SchemaKind::Other(_) => {
                Payload::Held
            }
        }
    }
}

/// What the page knows of a topic's schema.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Schema {
    /// The read has not gone out, or its answer has not come back.
    #[default]
    Waiting,
    /// The broker holds no schema for the topic.
    Absent,
    /// The broker answered this schema for the topic.
    Held(TopicSchema),
    /// The read failed, with what the user reads about it.
    Failed(String),
}

/// What kind of schema a broker holds for a topic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SchemaKind {
    /// Avro: the payload is Avro binary, read with the definition.
    Avro,
    /// JSON: the payload is JSON text.
    Json,
    /// String: the payload is text.
    String,
    /// Bytes: the payload is whatever the producer sent.
    Bytes,
    /// A kind this app does not read, named as the broker words it — Protobuf among them.
    Other(String),
}

impl SchemaKind {
    /// The kind a broker's word names; Protobuf and any later kind come out as `Other`, named as
    /// the broker worded it.
    pub fn parse(word: &str) -> Self {
        let name = word.trim();
        match name.to_ascii_uppercase().as_str() {
            "AVRO" => Self::Avro,
            "JSON" => Self::Json,
            "STRING" => Self::String,
            "BYTES" => Self::Bytes,
            _ => Self::Other(name.to_owned()),
        }
    }

    /// The word the page names the kind with.
    pub fn label(&self) -> String {
        match self {
            Self::Avro => "AVRO".to_owned(),
            Self::Json => "JSON".to_owned(),
            Self::String => "STRING".to_owned(),
            Self::Bytes => "BYTES".to_owned(),
            Self::Other(word) => word.clone(),
        }
    }
}

/// A message's payload as the page shows it under the topic's schema.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Payload {
    /// The schema read it: JSON text for the value view to lay out as a tree.
    Decoded(String),
    /// No schema reads it: the bytes as the broker holds them.
    #[default]
    Held,
    /// The topic's schema does not fit the payload: why, and the page shows the bytes it holds.
    Corrupt(String),
}

/// The request that reads the schema of `topic`: one GET per topic, its answer kept on the link.
pub fn request(topic: &str) -> PulsarRequest {
    PulsarRequest {
        method: Method::Get,
        path: format!("/admin/v2/schemas/{topic}/schema"),
    }
}

/// The schema out of a broker's answer for `topic`: its kind, its version and its definition on
/// lines; None when the answer names no kind, which is a broker that says nothing about the topic.
pub fn answer(topic: &str, body: &Value) -> Option<TopicSchema> {
    Some(TopicSchema {
        topic: topic.to_owned(),
        kind: SchemaKind::parse(body["type"].as_str()?),
        version: body["version"].as_i64().unwrap_or_default(),
        definition: definition(&body["data"]),
    })
}

/// The definition as the page shows it: JSON put on lines, anything else as the broker wrote it.
fn definition(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => pretty(text),
        // A broker that answers the definition as an object rather than a string still gets lines.
        document => serde_json::to_string_pretty(document).unwrap_or_else(|_| document.to_string()),
    }
}

/// A definition that is a JSON document on one line, put on lines; any other text as it came.
fn pretty(text: &str) -> String {
    match serde_json::from_str::<Value>(text) {
        Ok(document) => serde_json::to_string_pretty(&document).unwrap_or_else(|_| text.to_owned()),
        Err(_) => text.to_owned(),
    }
}

/// An Avro payload read with the topic's definition, as JSON text; Err is what the definition and
/// the bytes disagree on, which is the payload shown raw with that reason above it.
fn avro_json(definition: &str, payload: &[u8]) -> Result<String, String> {
    let schema = apache_avro::Schema::parse_str(definition).map_err(|error| {
        format!("the topic's Avro definition is not one this app reads: {error}")
    })?;
    let reader = apache_avro::reader::datum::GenericDatumReader::builder(&schema)
        .build()
        .map_err(|error| format!("the topic's Avro definition cannot be read: {error}"))?;
    let value = reader
        .read_value(&mut &payload[..])
        .map_err(|error| format!("the payload is not what the topic's schema says: {error}"))?;
    let json =
        Value::try_from(value).map_err(|error| format!("the read payload is no JSON: {error}"))?;
    serde_json::to_string(&json)
        .map_err(|error| format!("the read payload cannot be shown: {error}"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::pulsar::readonly::check;

    /// The definition of a record of a long, a string and a nullable string.
    const AGREEMENT: &str = r#"{"type":"record","name":"Agreement","fields":[{"name":"id","type":"long"},{"name":"kind","type":"string"},{"name":"note","type":["null","string"]}]}"#;

    /// A record of that definition as Avro binary: `42` as a zigzag long, `agreement` as a length
    /// and its bytes, and the null branch of the `["null","string"]` union — written out here, so a
    /// payload the reader makes of itself is not what the test trusts.
    fn agreement() -> Vec<u8> {
        let mut bytes = vec![0x54, 0x12];
        bytes.extend_from_slice(b"agreement");
        bytes.push(0x00);
        bytes
    }

    // The one call the Schema tab makes has to be on the read-only list, or the tab is a hole in a
    // read-only connection.
    #[test]
    fn the_schema_read_is_one_get_on_a_path_the_list_names() {
        let req = request("acerta/ce-calendar/payroll");
        assert_eq!(
            req.path,
            "/admin/v2/schemas/acerta/ce-calendar/payroll/schema"
        );
        assert_eq!(check(&req), Ok(()), "{}", req.path);
    }

    // The broker answers the definition under `data` as one line of JSON: shown as it came it is one
    // unreadable line, and a kind the page does not know has to keep the broker's word.
    #[test]
    fn an_answer_gives_its_kind_its_version_and_its_definition_on_lines() {
        let schema = answer(
            "public/default/orders",
            &json!({
                "version": 3,
                "type": "avro",
                "timestamp": 1_794_922_098_390_i64,
                "data": AGREEMENT,
                "properties": {}
            }),
        )
        .expect("an answer with a kind");
        assert_eq!(schema.topic, "public/default/orders");
        assert_eq!(schema.kind, SchemaKind::Avro);
        assert_eq!(schema.kind.label(), "AVRO");
        assert_eq!(schema.version, 3);
        assert!(
            schema.definition.contains('\n') && schema.definition.contains("\"name\": \"kind\""),
            "{}",
            schema.definition
        );
        assert_eq!(
            serde_json::from_str::<Value>(&schema.definition).ok(),
            Some(json!(
                serde_json::from_str::<Value>(AGREEMENT).expect("a definition")
            )),
            "the lines hold the same definition as the one line the broker answered"
        );

        // A definition that is no JSON, and a kind this app does not read, keep the broker's words.
        let text = answer(
            "public/default/orders",
            &json!({"version": 0, "type": "protobuf", "data": "syntax = \"proto3\";"}),
        )
        .expect("an answer with a kind");
        assert_eq!(text.kind, SchemaKind::Other("protobuf".to_owned()));
        assert_eq!(text.kind.label(), "protobuf");
        assert_eq!(text.definition, "syntax = \"proto3\";");
        assert_eq!(text.version, 0);

        assert_eq!(
            answer("public/default/orders", &json!({"reason": "no schema"})),
            None
        );
    }

    // An Avro payload is the message: read with the wrong schema, or read wrong, it has to say so
    // and leave the bytes on screen rather than show a record the producer never sent.
    #[test]
    fn an_avro_payload_reads_with_the_schema_to_json_and_a_bad_one_says_so() {
        let schema = answer(
            "public/default/orders",
            &json!({"version": 0, "type": "AVRO", "data": AGREEMENT}),
        )
        .expect("an answer with a kind");
        assert_eq!(
            schema.payload(&agreement()),
            Payload::Decoded(r#"{"id":42,"kind":"agreement","note":null}"#.to_owned())
        );

        // The string's bytes are missing: the reader runs off the payload.
        let cut = agreement()[..4].to_vec();
        let Payload::Corrupt(why) = schema.payload(&cut) else {
            panic!("a payload cut off its string is not a record");
        };
        assert!(why.contains("not what the topic's schema says"), "{why}");

        // Text where a record was asked for is the same failure.
        let Payload::Corrupt(why) = schema.payload(b"{\"id\":42}") else {
            panic!("JSON text is not Avro binary");
        };
        assert!(!why.is_empty(), "{why}");
    }

    // Only an Avro schema says how to read a payload: a JSON payload is already JSON text and a
    // STRING or BYTES payload is the bytes the broker holds, so decoding them would invent a shape.
    #[test]
    fn only_an_avro_schema_reads_a_payload() {
        for kind in ["JSON", "STRING", "BYTES", "PROTOBUF"] {
            let schema = answer(
                "public/default/orders",
                &json!({"version": 0, "type": kind, "data": AGREEMENT}),
            )
            .expect("an answer with a kind");
            assert_eq!(
                schema.payload(br#"{"id":42}"#),
                Payload::Held,
                "{kind} decodes nothing"
            );
        }
    }
}
