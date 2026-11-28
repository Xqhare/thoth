//! Kind of a bodge. Storing the table like this reduces the fs from 97kb to 34kb
//! But it should be more performant? I hope
//!
//! Also, its in its own file to help rustc a bit, see `include!` docs
use crate::{error::ThothError, utilities::Value};
use nemesis::NemesisError;
use std::collections::HashMap;

use crate::error::ThothResult;

// const UTF_CP_AMOUNT_IN_GRAPHEME_BREAK_PROPERTY: usize = 1429;
//
// pub static GBP_TABLE: [(u32, u32, Value); UTF_CP_AMOUNT_IN_GRAPHEME_BREAK_PROPERTY] =
//     make_gbp_table();
//
// /// Assumes that all lines are nonempty and follow:
// ///
// /// ```text
// /// 110C2         ; Extend
// /// 11100..11102  ; Extend
// /// ```
// ///
// /// This makes pre editing of the loaded text files necessary to parse correctly.
// const fn make_gbp_table() -> [(u32, u32, Value); UTF_CP_AMOUNT_IN_GRAPHEME_BREAK_PROPERTY] {
//     let mut table = [(0, 0, Value::Cr); UTF_CP_AMOUNT_IN_GRAPHEME_BREAK_PROPERTY];
//     let mut buf = (0, 0, Value::Cr);
//     let mut idx: usize = 0;
//     let mut found_start = false;
//     let mut found_end = false;
//     let mut found_value = false;
//     let mut byte_idx = 0;
//     let mut run = true;
//     let bytes = include_bytes!("grapheme_break_property.txt");
//     while run {
//         let byte = bytes[byte_idx];
//         if byte == b'\n' {
//             if buf.0 == 0 && buf.1 == 0 {
//                 assert!(
//                     false,
//                     "Default codepoint constructed. `(000D, 000D, Value::Cr)` OR `(0000, 0009, Value::Control)` would be valid. `(0000, 0000, Value::Cr)` is used as a default value to cause this message!"
//                 );
//             }
//             table[idx] = buf;
//             buf = (0, 0, Value::Control);
//             idx = idx.saturating_add(1);
//         } else {
//             if byte == b' ' || byte == b'.' {
//                 if !found_start {
//                     u32::from_str_radix("", 16);
//                 }
//             }
//         }
//     }
//     assert!(idx == UTF_CP_AMOUNT_IN_GRAPHEME_BREAK_PROPERTY - 1);
//     table
// }
//
// pub fn lookup(codepoint: u32) -> Option<Value> {
//     GBP_TABLE.iter().find_map(|entry| {
//         if entry.0 <= codepoint && codepoint >= entry.1 {
//             Some(entry.2)
//         } else {
//             None
//         }
//     })
// }

pub fn table() -> ThothResult<HashMap<u32, Value>> {
    parse_break_property_table(include_str!("grapheme_break_property.txt"))
}

fn parse_break_property_table(
    unicode17_break_property_table: &str,
) -> ThothResult<HashMap<u32, Value>> {
    let mut output: HashMap<u32, Value> = HashMap::new();
    for line in unicode17_break_property_table.lines() {
        if !line.starts_with('#') && !line.is_empty() {
            if let Some((bytes, value)) = line.split_once(';') {
                let value = if let Ok(value) = Value::try_from(value.trim().to_string()) {
                    value
                } else {
                    return Err(NemesisError::new(
                            "thoth::parse_break_property_table",
                            ThothError::TableParsing(format!("Unknown value: {value}")),
                        ).add_ctx("This is not a user error, something is wrong with the included pre generated table."));
                };
                if bytes.is_empty() {
                    return Err(NemesisError::new(
                            "thoth::parse_break_property_table",
                            ThothError::TableParsing("Empty bytes".to_string()),
                        ).add_ctx("This is not a user error, something is wrong with the included pre generated table."));
                }
                if bytes.contains("..") {
                    if let Some((begin, end)) = bytes.trim().split_once("..") {
                        for i in i32::from_str_radix(begin.trim(), 16).unwrap()
                            ..=i32::from_str_radix(end.trim(), 16).unwrap()
                        {
                            output.insert(i as u32, value.try_into().unwrap());
                        }
                    }
                } else {
                    output.insert(
                        i32::from_str_radix(bytes.trim(), 16).unwrap() as u32,
                        value.try_into().unwrap(),
                    );
                }
            }
        }
    }
    assert_eq!(output.len(), 18_101);
    Ok(output)
}
