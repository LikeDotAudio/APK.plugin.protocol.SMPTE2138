// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
// oaComSMPTE2138/Methods/oaST2138Codec_rs/mod.rs
// Author: Anthony Peter Kuzub (via Gemini)
// Version: 20260413.1400.1
//
// Description: SMPTE ST 2138-1 Protocol Buffer codec. Provides 
// efficient serialization for constraint and device management 
// in NMOS environments.

// pyo3 is optional and enabled only by the `python` feature, so it must not be
// imported at crate root ungated -- the same note `LIB.EMBER` carries. The
// prost half below is unconditional: `parameter_for` and the tests read the
// generated types with no interpreter in the process. PLAN-883.01.
#[cfg(feature = "python")]
use pyo3::prelude::*;
#[cfg(feature = "python")]
use pyo3::types::{PyBytes, PyDict};
// The trait, not the types: `encode`/`decode` are its methods, and only the
// pyclass wrapper and the tests below call them. `parameter_for` builds a value
// and never serializes one, so an ungated import here is dead weight in a
// default `cargo build` and the compiler says so.
#[cfg(any(feature = "python", test))]
use prost::Message;
use std::collections::HashMap;

pub mod st2138 {
    include!(concat!(env!("OUT_DIR"), "/st2138.rs"));
}

#[cfg(feature = "python")]
#[pyclass]
struct St2138Codec;

// NOT the codec's recipe -- that is `parameter_for` below, and it is ungated.
// Only the interpreter-facing wrapper sits behind the feature.
#[cfg(feature = "python")]
#[pymethods]
impl St2138Codec {
    #[new]
    fn new() -> Self {
        St2138Codec
    }

    fn encode_parameter(&self, py: Python<'_>, name: String, value_f32: f32) -> PyResult<Py<PyAny>> {
        let parameter = parameter_for(name, value_f32);

        let mut buf = Vec::new();
        parameter.encode(&mut buf).map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        
        Ok(PyBytes::new_bound(py, &buf).into())
    }

    fn decode_parameter<'py>(&self, py: Python<'py>, data: &[u8]) -> PyResult<Bound<'py, PyDict>> {
        let parameter = st2138::Param::decode(data).map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        
        let dict = PyDict::new_bound(py);
        if let Some(name) = &parameter.name {
            if let Some(en_text) = name.display_strings.get("en") {
                dict.set_item("name", en_text)?;
            } else {
                // Fallback to first available string if "en" is missing
                if let Some(first) = name.display_strings.values().next() {
                    dict.set_item("name", first)?;
                }
            }
        }
        dict.set_item("type", parameter.r#type)?;
        // The number, when the sender put one there: `value_of` reads the
        // FLOAT32 kind this codec writes and nothing else.
        if let Some(value) = value_of(&parameter) {
            dict.set_item("value", value)?;
        }

        Ok(dict)
    }
}

/// The `Param` this codec puts on the wire, as a value rather than as five
/// statements inside a `#[pymethods]` body -- so the shape can be asserted
/// without an interpreter.
///
/// It carries a name in `en`, the type `FLOAT32` and the number itself in
/// `Param.value` (field 6, kind `float32_value`). Until LOOSE-smpte2138-codec the
/// float handed to `encode_parameter` was named `_value_f32` and never read, so a
/// device was told a float parameter existed and never what it read.
fn parameter_for(name: String, value: f32) -> st2138::Param {
    let mut parameter = st2138::Param::default();
    let mut poly_text = st2138::PolyglotText::default();
    let mut display_strings = HashMap::new();
    display_strings.insert("en".to_string(), name);
    poly_text.display_strings = display_strings;
    parameter.name = Some(poly_text);
    parameter.r#type = st2138::ParamType::Float32 as i32;
    parameter.value = Some(st2138::Value {
        kind: Some(st2138::value::Kind::Float32Value(value)),
    });
    parameter
}

/// The FLOAT32 a `Param` carries, or `None` when its value is empty or of
/// another kind. The decoder's half of `parameter_for`.
#[cfg_attr(not(any(feature = "python", test)), allow(dead_code))]
fn value_of(parameter: &st2138::Param) -> Option<f32> {
    match parameter.value.as_ref()?.kind.as_ref()? {
        st2138::value::Kind::Float32Value(value) => Some(*value),
        _ => None,
    }
}

#[cfg(feature = "python")]
#[pymodule]
// Inline comment: Logic for oast2138codec_rs
pub fn oast2138codec_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<St2138Codec>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! The first tests this crate has ever had, and the first thing that has
    //! ever proved its `build.rs` produced anything: every assertion below
    //! names a type that only exists if prost-build compiled the `.proto`
    //! files at build time.
    //!
    //! They pin the codec's recipe rather than certify it against a Catena
    //! device. One pins an absence: the seventh `.proto` generates nothing.

    use super::*;

    #[test]
    fn the_build_script_compiled_the_protos_and_six_of_the_seven_produced_types() {
        // One type per `.proto` in `build.rs`'s list, so a proto dropped from
        // that array -- or a build script that quietly stopped running -- fails
        // to compile here rather than at the next `include!`.
        let _language = st2138::PolyglotText::default(); // language.proto
        let _menu = st2138::Menu::default(); // menu.proto
        let _constraint = st2138::Constraint::default(); // constraint.proto
        let _parameter = st2138::Param::default(); // param.proto
        let _device = st2138::Device::default(); // device.proto
        let _external = st2138::ExternalObjectPayload::default(); // externalobject.proto

        // service.proto is the seventh and it declares NO message -- only the
        // `CatenaService` gRPC service. `prost_build::Config::new()` is
        // configured with no service generator, so it emits nothing at all for
        // that file. The build script compiles seven protos; six of them carry
        // types into this crate. Nothing said so before this line.

        // And the wire numbers, not just the names: ST 2138 assigns these and
        // an editor "tidying" the enum in `proto/param.proto` would change what
        // this crate puts on the wire without changing a line of Rust.
        assert_eq!(st2138::ParamType::Undefined as i32, 0);
        assert_eq!(st2138::ParamType::Float32 as i32, 6, "the type this codec writes");
        assert_eq!(st2138::ParamType::String as i32, 7);
        assert_eq!(st2138::ParamType::StructVariantArray as i32, 33);
        assert_eq!(st2138::ParamType::Data as i32, 50);
    }

    #[test]
    fn a_parameter_round_trips_with_its_english_name_and_its_type() {
        let encoded = {
            let mut bytes = Vec::new();
            parameter_for("Fader 1".to_string(), -6.5).encode(&mut bytes).unwrap();
            bytes
        };
        let decoded = st2138::Param::decode(&encoded[..]).expect("prost decodes what prost encoded");

        assert_eq!(decoded.r#type, st2138::ParamType::Float32 as i32);
        assert_eq!(
            decoded.name.as_ref().unwrap().display_strings.get("en"),
            Some(&"Fader 1".to_string())
        );
        assert_eq!(value_of(&decoded), Some(-6.5), "the number survives the wire");
        // The name is a language map, and this codec only ever writes one key.
        assert_eq!(decoded.name.unwrap().display_strings.len(), 1);
    }

    #[test]
    fn the_float_argument_is_field_6_on_the_wire() {
        // `encode_parameter(name, value)` puts `value` in `Param.value` as a
        // FLOAT32 kind. Two different numbers make two different encodings,
        // and the bytes are longer than a Param with no value at all.
        let encode = |parameter: st2138::Param| {
            let mut bytes = Vec::new();
            parameter.encode(&mut bytes).unwrap();
            bytes
        };
        let half = encode(parameter_for("Fader 1".to_string(), 0.5));
        let quarter = encode(parameter_for("Fader 1".to_string(), 0.25));
        assert_ne!(half, quarter, "the value is in the bytes");

        let mut without = parameter_for("Fader 1".to_string(), 0.5);
        without.value = None;
        assert!(half.len() > encode(without).len());

        let decoded = st2138::Param::decode(&half[..]).unwrap();
        assert_eq!(value_of(&decoded), Some(0.5));
        // Another kind is not read as a float.
        let mut text = decoded;
        text.value = Some(st2138::Value {
            kind: Some(st2138::value::Kind::StringValue("0.5".into())),
        });
        assert_eq!(value_of(&text), None);
    }

    #[test]
    fn the_recipe_sets_three_fields_and_leaves_the_rest_at_their_defaults() {
        // `decode_parameter` reads back only `name`, `type` and a FLOAT32
        // `value`, so anything a device sets in the other fields is dropped on
        // the way to Python. This states what the encoder writes; the decoder's
        // half of the same narrowing needs an interpreter to exercise.
        let parameter = parameter_for("Gain".to_string(), 0.0);

        assert!(!parameter.read_only);
        assert_eq!(parameter.widget, "");
        assert_eq!(parameter.precision, 0);
        assert!(parameter.constraint.is_none());
        assert_eq!(parameter.max_length, 0);
        assert_eq!(parameter.total_length, 0);
        assert_eq!(parameter.access_scope, "");
        assert!(parameter.client_hints.is_empty());
    }
}

/// The parameter recipe, asserted, for `crate::self_test`.
///
/// It checks the three things `parameter_for`'s doc comment says are true: the
/// name reaches `en`, the type is FLOAT32, and the number handed in comes back
/// out of `Param.value`.
pub(crate) fn self_test_parameters() -> Result<(), String> {
    let parameter = parameter_for("APK Gain".to_string(), -3.0);
    let name = parameter
        .name
        .as_ref()
        .and_then(|text| text.display_strings.get("en"))
        .cloned()
        .unwrap_or_default();
    if name != "APK Gain" {
        return Err(format!("the name reached the wire as {name:?}"));
    }
    if parameter.r#type != st2138::ParamType::Float32 as i32 {
        return Err(format!("the type is {} and not FLOAT32", parameter.r#type));
    }
    let value = value_of(&parameter);
    if value == Some(-3.0) {
        Ok(())
    } else {
        Err(format!("the value reached the wire as {value:?}, not -3.0"))
    }
}
