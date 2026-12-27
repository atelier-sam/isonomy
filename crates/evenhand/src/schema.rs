//! The shape of an input or of an output, drawn from the type that reads or writes it.

use std::borrow::Cow;
use std::marker::PhantomData;

use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::Value;

/// In one piece, without references: a shape reads on its own, and can be restricted without following links.
fn settings() -> SchemaSettings {
    SchemaSettings::draft2020_12().with(|s| {
        s.inline_subschemas = true;
        s.meta_schema = None;
    })
}

#[must_use]
pub fn input_schema<T: JsonSchema>() -> Value {
    settings().for_deserialize().into_generator().into_root_schema_for::<T>().into()
}

#[must_use]
pub fn output_schema<T: JsonSchema>() -> Value {
    settings().for_serialize().into_generator().into_root_schema_for::<T>().into()
}

/// The same shape, where `field` accepts only these words: those of a list of words, or the cases of a choice told apart by `tag`.
///
/// Anything that does not match gives `Null`, which the registry refuses at startup.
#[must_use]
pub fn restrict(mut shape: Value, field: &str, tag: &str, words: &[&str]) -> Value {
    let keep = |v: &Value| v.as_str().is_some_and(|w| words.contains(&w));
    let Some(aimed) = shape.get_mut("properties").and_then(|p| p.get_mut(field)) else { return Value::Null };
    let mut left = 0;
    if let Some(Value::Array(list)) = aimed.get_mut("enum") {
        list.retain(keep);
        left = list.len();
    } else if let Some(Value::Array(cases)) = aimed.get_mut("oneOf") {
        cases.retain(|one| keep(&one["const"]) || keep(&one["properties"][tag]["const"]));
        left = cases.len();
    }
    if left == words.len() { shape } else { Value::Null }
}

/// For a field that may be `null` but may not be missing: a plain `Option` would be described as optional.
pub struct OrNull<T>(PhantomData<T>);

impl<T: JsonSchema> JsonSchema for OrNull<T> {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        format!("OrNull_{}", T::schema_name()).into()
    }

    fn json_schema(g: &mut SchemaGenerator) -> Schema {
        <Option<T>>::json_schema(g)
    }
}
