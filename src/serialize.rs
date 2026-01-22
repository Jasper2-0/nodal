//! Serialization support for saving and loading editor state.
//!
//! Provides INI-format serialization for node positions and panning.
//!
//! # Error Handling
//!
//! This module provides two sets of functions:
//! - Lenient functions (`parse_ini_string`, `load_from_ini_string`) that silently skip invalid data
//! - Strict functions (`parse_ini_string_strict`) that return detailed errors
//!
//! Use the lenient functions for maximum compatibility with hand-edited or partially
//! valid files. Use the strict functions when you need to validate the format.

use crate::error::{ParseError, Result};
use crate::state::EditorState;
use crate::types::{NodeId, Vec2};

/// Saves the editor state to an INI-format string.
///
/// The saved state includes:
/// - Panning offset
/// - Node positions
pub fn save_to_ini_string(state: &EditorState) -> String {
    let mut output = String::new();

    // Header
    output.push_str("[Editor]\n");
    output.push_str(&format!(
        "Panning={},{}\n",
        state.panning[0], state.panning[1]
    ));
    output.push('\n');

    // Nodes
    output.push_str("[Nodes]\n");
    output.push_str(&format!("Count={}\n", state.nodes.len()));
    for (node_id, node) in &state.nodes {
        output.push_str(&format!(
            "Node_{}={},{}\n",
            node_id.get(),
            node.origin[0],
            node.origin[1]
        ));
    }

    output
}

/// Parsed INI data for loading.
#[derive(Default, Debug, Clone)]
pub struct ParsedIni {
    /// Panning offset, if found.
    pub panning: Option<Vec2>,
    /// Node positions as (node_id, position) pairs.
    pub node_positions: Vec<(i32, Vec2)>,
}

/// Parses an INI-format string into structured data (lenient mode).
///
/// This function silently skips invalid lines and malformed data,
/// returning whatever could be parsed successfully.
///
/// For strict parsing with error reporting, use [`parse_ini_string_strict`].
pub fn parse_ini_string(ini: &str) -> ParsedIni {
    let mut result = ParsedIni::default();

    for line in ini.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('[') || line.starts_with(';') || line.starts_with('#')
        {
            continue;
        }

        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            let value = value.trim();

            if key == "Panning" {
                if let Some((x, y)) = value.split_once(',') {
                    if let (Ok(x), Ok(y)) = (x.trim().parse::<f32>(), y.trim().parse::<f32>()) {
                        result.panning = Some([x, y]);
                    }
                }
            } else if let Some(suffix) = key.strip_prefix("Node_") {
                if let Ok(id) = suffix.parse::<i32>() {
                    if let Some((x, y)) = value.split_once(',') {
                        if let (Ok(x), Ok(y)) = (x.trim().parse::<f32>(), y.trim().parse::<f32>()) {
                            result.node_positions.push((id, [x, y]));
                        }
                    }
                }
            }
        }
    }

    result
}

/// Parses an INI-format string into structured data (strict mode).
///
/// Unlike [`parse_ini_string`], this function returns an error if:
/// - A line contains invalid syntax (no `=` separator)
/// - A coordinate value cannot be parsed as a float
/// - A node ID cannot be parsed as an integer
///
/// Comments (lines starting with `;` or `#`) and empty lines are allowed.
///
/// # Errors
///
/// Returns a [`ParseError`] with the line number and description of the problem.
pub fn parse_ini_string_strict(ini: &str) -> Result<ParsedIni> {
    let mut result = ParsedIni::default();
    let mut current_section: Option<&str> = None;

    for (line_idx, line) in ini.lines().enumerate() {
        let line_num = line_idx + 1; // 1-indexed for user-friendly errors
        let line = line.trim();

        // Skip empty lines and comments
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }

        // Section header
        if line.starts_with('[') {
            if !line.ends_with(']') {
                return Err(ParseError::new(
                    line_num,
                    format!("unclosed section bracket: '{}'", line),
                )
                .into());
            }
            current_section = Some(&line[1..line.len() - 1]);
            continue;
        }

        // Key-value pair
        let Some((key, value)) = line.split_once('=') else {
            return Err(ParseError::new(
                line_num,
                format!("expected 'key=value', got '{}'", line),
            )
            .into());
        };

        let key = key.trim();
        let value = value.trim();

        match current_section {
            Some("Editor") => {
                if key == "Panning" {
                    result.panning = Some(parse_vec2(value, line_num)?);
                }
                // Unknown keys in Editor section are ignored for forward compatibility
            }
            Some("Nodes") => {
                if key == "Count" {
                    // Count is informational, we don't require it to match
                    continue;
                }
                if let Some(suffix) = key.strip_prefix("Node_") {
                    let id = suffix.parse::<i32>().map_err(|_| {
                        ParseError::new(line_num, format!("invalid node ID: '{}'", suffix))
                    })?;
                    let pos = parse_vec2(value, line_num)?;
                    result.node_positions.push((id, pos));
                }
                // Unknown keys in Nodes section are ignored
            }
            Some(_section) => {
                // Unknown sections are ignored for forward compatibility
            }
            None => {
                // Keys outside sections are an error in strict mode
                return Err(
                    ParseError::new(line_num, format!("key '{}' outside of section", key)).into(),
                );
            }
        }
    }

    Ok(result)
}

/// Parses a comma-separated pair of floats.
fn parse_vec2(value: &str, line_num: usize) -> Result<Vec2> {
    let Some((x_str, y_str)) = value.split_once(',') else {
        return Err(ParseError::new(line_num, format!("expected 'x,y', got '{}'", value)).into());
    };

    let x = x_str.trim().parse::<f32>().map_err(|_| {
        ParseError::new(
            line_num,
            format!("invalid X coordinate: '{}'", x_str.trim()),
        )
    })?;

    let y = y_str.trim().parse::<f32>().map_err(|_| {
        ParseError::new(
            line_num,
            format!("invalid Y coordinate: '{}'", y_str.trim()),
        )
    })?;

    Ok([x, y])
}

/// Applies parsed INI data to the editor state.
pub fn apply_parsed_ini(state: &mut EditorState, parsed: ParsedIni) {
    if let Some(pan) = parsed.panning {
        state.panning = pan;
    }

    for (id, pos) in parsed.node_positions {
        let node_id = NodeId::new(id);
        if let Some(node) = state.nodes.get_mut(&node_id) {
            node.origin = pos;
        } else {
            // Create node if it doesn't exist
            state.nodes.insert(
                node_id,
                crate::state::NodeData {
                    origin: pos,
                    ..Default::default()
                },
            );
        }
    }
}

/// Loads editor state from an INI-format string (lenient mode).
///
/// Returns `true` if parsing succeeded (always true for valid format).
/// Invalid lines are silently skipped.
///
/// For strict parsing with error reporting, use [`load_from_ini_string_strict`].
pub fn load_from_ini_string(state: &mut EditorState, ini: &str) -> bool {
    let parsed = parse_ini_string(ini);
    apply_parsed_ini(state, parsed);
    true
}

/// Loads editor state from an INI-format string (strict mode).
///
/// # Errors
///
/// Returns an error if the INI format is invalid. See [`parse_ini_string_strict`]
/// for details on what constitutes an invalid format.
pub fn load_from_ini_string_strict(state: &mut EditorState, ini: &str) -> Result<()> {
    let parsed = parse_ini_string_strict(ini)?;
    apply_parsed_ini(state, parsed);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load_roundtrip() {
        let mut state = EditorState::new();
        state.panning = [100.0, 200.0];

        let node_id = NodeId::new(1);
        state.nodes.insert(
            node_id,
            crate::state::NodeData {
                origin: [50.0, 75.0],
                ..Default::default()
            },
        );

        let ini = save_to_ini_string(&state);
        assert!(ini.contains("Panning=100,200"));
        assert!(ini.contains("Node_1=50,75"));

        let mut new_state = EditorState::new();
        load_from_ini_string(&mut new_state, &ini);

        assert_eq!(new_state.panning, [100.0, 200.0]);
        assert_eq!(new_state.nodes.get(&node_id).unwrap().origin, [50.0, 75.0]);
    }

    #[test]
    fn strict_parse_valid() {
        let ini = r#"
[Editor]
Panning=10.5,20.5

[Nodes]
Count=2
Node_1=100,200
Node_2=300,400
"#;

        let result = parse_ini_string_strict(ini).unwrap();
        assert_eq!(result.panning, Some([10.5, 20.5]));
        assert_eq!(result.node_positions.len(), 2);
        assert_eq!(result.node_positions[0], (1, [100.0, 200.0]));
        assert_eq!(result.node_positions[1], (2, [300.0, 400.0]));
    }

    #[test]
    fn strict_parse_with_comments() {
        let ini = r#"
; This is a comment
[Editor]
# Another comment
Panning=0,0
"#;

        let result = parse_ini_string_strict(ini).unwrap();
        assert_eq!(result.panning, Some([0.0, 0.0]));
    }

    #[test]
    fn strict_parse_invalid_coordinate() {
        let ini = r#"
[Editor]
Panning=abc,def
"#;

        let result = parse_ini_string_strict(ini);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(format!("{}", err).contains("line 3"));
        assert!(format!("{}", err).contains("X coordinate"));
    }

    #[test]
    fn strict_parse_missing_separator() {
        let ini = r#"
[Editor]
Panning 100,200
"#;

        let result = parse_ini_string_strict(ini);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(format!("{}", err).contains("expected 'key=value'"));
    }

    #[test]
    fn strict_parse_key_outside_section() {
        let ini = r#"
Panning=100,200
"#;

        let result = parse_ini_string_strict(ini);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(format!("{}", err).contains("outside of section"));
    }

    #[test]
    fn strict_parse_unclosed_section() {
        let ini = r#"
[Editor
Panning=100,200
"#;

        let result = parse_ini_string_strict(ini);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(format!("{}", err).contains("unclosed section"));
    }

    #[test]
    fn lenient_parse_ignores_errors() {
        let ini = r#"
[Editor]
Panning=abc,def
SomeOtherKey=value

[Nodes]
Node_1=100,200
Node_invalid=bad,data
Node_2=300,400
"#;

        // Lenient mode should still parse what it can
        let result = parse_ini_string(ini);
        assert!(result.panning.is_none()); // Invalid, so not set
        assert_eq!(result.node_positions.len(), 2); // Only valid nodes
        assert_eq!(result.node_positions[0], (1, [100.0, 200.0]));
        assert_eq!(result.node_positions[1], (2, [300.0, 400.0]));
    }
}
