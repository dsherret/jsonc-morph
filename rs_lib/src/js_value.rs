use std::borrow::Cow;

use jsonc_parser::cst;
use jsonc_parser::cst::CstContainerNode;
use jsonc_parser::cst::CstInputValue;
use jsonc_parser::cst::CstLeafNode;
use jsonc_parser::cst::CstNode as JsoncCstNode;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use crate::throw_error;

const MAX_PREALLOC_CAPACITY: usize = 1024;

#[wasm_bindgen]
extern "C" {
  #[wasm_bindgen(js_namespace = Array, js_name = isArray, catch)]
  fn js_is_array(value: &JsValue) -> Result<bool, JsValue>;

  #[wasm_bindgen(js_namespace = ["Object", "prototype", "toString"], js_name = call, catch)]
  fn js_object_to_string(value: &JsValue) -> Result<String, JsValue>;
}

pub(crate) fn json_value_to_js(value: jsonc_parser::JsonValue<'_>) -> JsValue {
  enum Frame<'a> {
    Object {
      obj: js_sys::Object,
      entries: <jsonc_parser::JsonObject<'a> as IntoIterator>::IntoIter,
      pending_key: Option<Cow<'a, str>>,
    },
    Array {
      arr: js_sys::Array,
      elements: std::vec::IntoIter<jsonc_parser::JsonValue<'a>>,
    },
  }

  fn resolve<'a>(
    value: jsonc_parser::JsonValue<'a>,
  ) -> Result<JsValue, Frame<'a>> {
    match value {
      jsonc_parser::JsonValue::Null => Ok(JsValue::NULL),
      jsonc_parser::JsonValue::Boolean(b) => Ok(JsValue::from_bool(b)),
      jsonc_parser::JsonValue::String(s) => Ok(JsValue::from_str(&s)),
      jsonc_parser::JsonValue::Number(raw) => match parse_number_to_f64(raw) {
        Some(n) => Ok(JsValue::from_f64(n)),
        None => {
          debug_assert!(
            false,
            "scanner emitted unparseable number literal: {raw}"
          );
          Ok(JsValue::UNDEFINED)
        }
      },
      jsonc_parser::JsonValue::Array(arr) => Err(Frame::Array {
        arr: js_sys::Array::new(),
        elements: arr.into_iter(),
      }),
      jsonc_parser::JsonValue::Object(obj) => Err(Frame::Object {
        obj: js_sys::Object::new(),
        entries: obj.into_iter(),
        pending_key: None,
      }),
    }
  }

  let mut stack = Vec::new();
  let mut completed = match resolve(value) {
    Ok(v) => return v,
    Err(frame) => {
      stack.push(frame);
      None
    }
  };
  let mut definer: Option<PropertyDefiner> = None;

  loop {
    if let Some(child_val) = completed.take() {
      let Some(parent) = stack.last_mut() else {
        return child_val;
      };
      match parent {
        Frame::Object {
          obj, pending_key, ..
        } => {
          let key = pending_key.take().unwrap();
          definer
            .get_or_insert_with(PropertyDefiner::new)
            .define(obj, &key, &child_val);
        }
        Frame::Array { arr, .. } => {
          arr.push(&child_val);
        }
      }
    }

    let Some(frame) = stack.last_mut() else {
      unreachable!();
    };

    match frame {
      Frame::Object {
        obj,
        entries,
        pending_key,
      } => {
        let mut next_frame = None;
        for (key, val) in entries.by_ref() {
          match resolve(val) {
            Ok(js_val) => {
              definer
                .get_or_insert_with(PropertyDefiner::new)
                .define(obj, &key, &js_val);
            }
            Err(child_frame) => {
              *pending_key = Some(key);
              next_frame = Some(child_frame);
              break;
            }
          }
        }
        if let Some(child_frame) = next_frame {
          stack.push(child_frame);
        } else {
          let Some(Frame::Object { obj, .. }) = stack.pop() else {
            unreachable!();
          };
          completed = Some(obj.into());
        }
      }
      Frame::Array { arr, elements } => {
        let mut next_frame = None;
        for val in elements.by_ref() {
          match resolve(val) {
            Ok(js_val) => {
              arr.push(&js_val);
            }
            Err(child_frame) => {
              next_frame = Some(child_frame);
              break;
            }
          }
        }
        if let Some(child_frame) = next_frame {
          stack.push(child_frame);
        } else {
          let Some(Frame::Array { arr, .. }) = stack.pop() else {
            unreachable!();
          };
          completed = Some(arr.into());
        }
      }
    }
  }
}

pub(crate) fn cst_node_to_js(node: &JsoncCstNode) -> JsValue {
  enum Frame {
    Object {
      obj: js_sys::Object,
      props: std::vec::IntoIter<cst::CstObjectProp>,
      pending_key: Option<String>,
    },
    Array {
      arr: js_sys::Array,
      elements: std::vec::IntoIter<JsoncCstNode>,
    },
  }

  fn resolve(mut node: JsoncCstNode) -> Option<Result<JsValue, Frame>> {
    loop {
      match node {
        JsoncCstNode::Leaf(CstLeafNode::BooleanLit(b)) => {
          return Some(Ok(JsValue::from_bool(b.value())));
        }
        JsoncCstNode::Leaf(CstLeafNode::NullKeyword(_)) => {
          return Some(Ok(JsValue::NULL));
        }
        JsoncCstNode::Leaf(CstLeafNode::NumberLit(n)) => {
          return parse_number_to_f64(&n.to_string())
            .map(|num| Ok(JsValue::from_f64(num)));
        }
        JsoncCstNode::Leaf(CstLeafNode::StringLit(s)) => {
          return s.decoded_value().ok().map(|s| Ok(JsValue::from_str(&s)));
        }
        JsoncCstNode::Leaf(
          CstLeafNode::WordLit(_)
          | CstLeafNode::Token(_)
          | CstLeafNode::Whitespace(_)
          | CstLeafNode::Newline(_)
          | CstLeafNode::Comment(_),
        ) => return None,
        JsoncCstNode::Container(CstContainerNode::Root(r)) => {
          node = r.value()?;
        }
        JsoncCstNode::Container(CstContainerNode::ObjectProp(p)) => {
          node = p.value()?;
        }
        JsoncCstNode::Container(CstContainerNode::Object(o)) => {
          return Some(Err(Frame::Object {
            obj: js_sys::Object::new(),
            props: o.properties().into_iter(),
            pending_key: None,
          }));
        }
        JsoncCstNode::Container(CstContainerNode::Array(a)) => {
          return Some(Err(Frame::Array {
            arr: js_sys::Array::new(),
            elements: a.elements().into_iter(),
          }));
        }
      }
    }
  }

  let mut stack = Vec::new();
  let mut completed: Option<Option<JsValue>> = match resolve(node.clone()) {
    None => return JsValue::UNDEFINED,
    Some(Ok(v)) => return v,
    Some(Err(frame)) => {
      stack.push(frame);
      None
    }
  };
  let mut definer: Option<PropertyDefiner> = None;

  loop {
    if let Some(child_result) = completed.take() {
      let Some(parent) = stack.last_mut() else {
        return child_result.unwrap_or(JsValue::UNDEFINED);
      };
      match parent {
        Frame::Object {
          obj, pending_key, ..
        } => {
          let key = pending_key.take().unwrap();
          if let Some(val) = child_result {
            definer
              .get_or_insert_with(PropertyDefiner::new)
              .define(obj, &key, &val);
          }
        }
        Frame::Array { arr, .. } => {
          if let Some(val) = child_result {
            arr.push(&val);
          } else {
            stack.pop();
            completed = Some(None);
            continue;
          }
        }
      }
    }

    let Some(frame) = stack.last_mut() else {
      unreachable!();
    };

    match frame {
      Frame::Object {
        obj,
        props,
        pending_key,
      } => {
        let mut next_frame = None;
        for prop in props.by_ref() {
          let Some(name) = prop.decoded_name() else {
            continue;
          };
          let Some(val_node) = prop.value() else {
            continue;
          };
          match resolve(val_node) {
            None => continue,
            Some(Ok(js_val)) => {
              definer
                .get_or_insert_with(PropertyDefiner::new)
                .define(obj, &name, &js_val);
            }
            Some(Err(child_frame)) => {
              *pending_key = Some(name);
              next_frame = Some(child_frame);
              break;
            }
          }
        }
        if let Some(child_frame) = next_frame {
          stack.push(child_frame);
        } else {
          let Some(Frame::Object { obj, .. }) = stack.pop() else {
            unreachable!();
          };
          completed = Some(Some(obj.into()));
        }
      }
      Frame::Array { arr, elements } => {
        let mut next_frame = None;
        let mut failed = false;
        for elem in elements.by_ref() {
          match resolve(elem) {
            None => {
              failed = true;
              break;
            }
            Some(Ok(js_val)) => {
              arr.push(&js_val);
            }
            Some(Err(child_frame)) => {
              next_frame = Some(child_frame);
              break;
            }
          }
        }
        if failed {
          stack.pop();
          completed = Some(None);
        } else if let Some(child_frame) = next_frame {
          stack.push(child_frame);
        } else {
          let Some(Frame::Array { arr, .. }) = stack.pop() else {
            unreachable!();
          };
          completed = Some(Some(arr.into()));
        }
      }
    }
  }
}

pub(crate) fn js_value_to_cst_input(
  value: &JsValue,
) -> Result<CstInputValue, JsValue> {
  enum Frame {
    Array {
      source: JsValue,
      index: u32,
      len: u32,
      items: Vec<CstInputValue>,
    },
    Object {
      source: JsValue,
      keys: js_sys::Array,
      index: u32,
      len: u32,
      entries: Vec<(String, CstInputValue)>,
      pending_key: Option<String>,
    },
  }

  fn resolve(
    value: &JsValue,
    ancestors: &mut Option<js_sys::Set>,
  ) -> Result<Result<CstInputValue, Frame>, JsValue> {
    if value.is_null() {
      return Ok(Ok(CstInputValue::Null));
    }
    if value.is_undefined() {
      return Err(throw_error("Cannot convert undefined to a JSON value"));
    }
    if let Some(b) = value.as_bool() {
      return Ok(Ok(CstInputValue::Bool(b)));
    }
    if let Some(n) = value.as_f64() {
      return Ok(Ok(CstInputValue::from(n)));
    }
    if value.is_bigint() {
      let s = value.unchecked_ref::<js_sys::BigInt>().to_string(10)?;
      return Ok(Ok(CstInputValue::Number(String::from(s))));
    }
    if let Some(s) = value.as_string() {
      return Ok(Ok(CstInputValue::String(s)));
    }
    if value.is_function() {
      return Err(throw_error("Cannot convert function to a JSON value"));
    }
    if value.is_symbol() {
      return Err(throw_error("Cannot convert symbol to a JSON value"));
    }
    if !value.is_object() {
      return Err(throw_error("Unsupported value type for JSON conversion"));
    }

    if js_is_array(value)? {
      enter_container(value, ancestors)?;
      let len = read_array_length(value)?;
      return Ok(Err(Frame::Array {
        source: value.clone(),
        index: 0,
        len,
        items: Vec::with_capacity((len as usize).min(MAX_PREALLOC_CAPACITY)),
      }));
    }

    if is_unsupported_object(value)? {
      return Err(throw_error("Unsupported object type for JSON conversion"));
    }

    enter_container(value, ancestors)?;
    let keys = js_sys::Reflect::own_keys(value)?;
    let len = keys.length();
    Ok(Err(Frame::Object {
      source: value.clone(),
      keys,
      index: 0,
      len,
      entries: Vec::with_capacity((len as usize).min(MAX_PREALLOC_CAPACITY)),
      pending_key: None,
    }))
  }

  let mut ancestors: Option<js_sys::Set> = None;
  let mut stack = Vec::new();
  let mut completed = match resolve(value, &mut ancestors)? {
    Ok(v) => return Ok(v),
    Err(frame) => {
      stack.push(frame);
      None
    }
  };

  loop {
    if let Some(child_val) = completed.take() {
      let Some(parent) = stack.last_mut() else {
        return Ok(child_val);
      };
      match parent {
        Frame::Array { items, .. } => {
          items.push(child_val);
        }
        Frame::Object {
          entries,
          pending_key,
          ..
        } => {
          let key = pending_key.take().unwrap();
          entries.push((key, child_val));
        }
      }
    }

    let Some(frame) = stack.last_mut() else {
      unreachable!();
    };

    match frame {
      Frame::Array {
        source,
        index,
        len,
        items,
      } => {
        let mut next_frame = None;
        while *index < *len {
          let i = *index;
          *index += 1;
          let elem = js_sys::Reflect::get(source, &JsValue::from(i))?;
          if elem.is_undefined() {
            items.push(CstInputValue::Null);
            continue;
          }
          match resolve(&elem, &mut ancestors)? {
            Ok(cst_val) => items.push(cst_val),
            Err(child_frame) => {
              next_frame = Some(child_frame);
              break;
            }
          }
        }
        if let Some(child_frame) = next_frame {
          stack.push(child_frame);
        } else {
          let Some(Frame::Array { source, items, .. }) = stack.pop() else {
            unreachable!();
          };
          if let Some(set) = ancestors.as_ref() {
            set.delete(&source);
          }
          completed = Some(CstInputValue::Array(items));
        }
      }
      Frame::Object {
        source,
        keys,
        index,
        len,
        entries,
        pending_key,
      } => {
        let mut next_frame = None;
        while *index < *len {
          let i = *index;
          *index += 1;
          let key_js = keys.get(i);
          let Some(key) = key_js.as_string() else {
            continue;
          };
          if !is_enumerable_own_property(source, &key_js)? {
            continue;
          }
          let prop_val = js_sys::Reflect::get(source, &key_js)?;
          if prop_val.is_undefined() {
            continue;
          }
          match resolve(&prop_val, &mut ancestors)? {
            Ok(cst_val) => entries.push((key, cst_val)),
            Err(child_frame) => {
              *pending_key = Some(key);
              next_frame = Some(child_frame);
              break;
            }
          }
        }
        if let Some(child_frame) = next_frame {
          stack.push(child_frame);
        } else {
          let Some(Frame::Object {
            source, entries, ..
          }) = stack.pop()
          else {
            unreachable!();
          };
          if let Some(set) = ancestors.as_ref() {
            set.delete(&source);
          }
          completed = Some(CstInputValue::Object(entries));
        }
      }
    }
  }
}

/// Defines own enumerable data properties with a null-prototype descriptor so
/// keys like `"__proto__"` and any setters on `Object.prototype` cannot
/// interfere with object construction.
struct PropertyDefiner {
  desc: js_sys::Object,
  value_key: JsValue,
}

impl PropertyDefiner {
  fn new() -> Self {
    let desc = js_sys::Object::create(JsValue::NULL.unchecked_ref());
    let _ = js_sys::Reflect::set(
      &desc,
      &JsValue::from_str("writable"),
      &JsValue::TRUE,
    );
    let _ = js_sys::Reflect::set(
      &desc,
      &JsValue::from_str("enumerable"),
      &JsValue::TRUE,
    );
    let _ = js_sys::Reflect::set(
      &desc,
      &JsValue::from_str("configurable"),
      &JsValue::TRUE,
    );
    Self {
      desc,
      value_key: JsValue::from_str("value"),
    }
  }

  fn define(&self, obj: &js_sys::Object, key: &str, value: &JsValue) {
    let _ = js_sys::Reflect::set(&self.desc, &self.value_key, value);
    let _ = js_sys::Reflect::define_property(
      obj,
      &JsValue::from_str(key),
      &self.desc,
    );
  }
}

fn read_array_length(array: &JsValue) -> Result<u32, JsValue> {
  let len_val = js_sys::Reflect::get(array, &JsValue::from_str("length"))?;
  let Some(len_f64) = len_val.as_f64() else {
    return Err(throw_error("Invalid array length"));
  };
  if !len_f64.is_finite()
    || len_f64 < 0.0
    || len_f64 > u32::MAX as f64
    || len_f64.fract() != 0.0
  {
    return Err(throw_error("Invalid array length"));
  }
  Ok(len_f64 as u32)
}

fn enter_container(
  value: &JsValue,
  ancestors: &mut Option<js_sys::Set>,
) -> Result<(), JsValue> {
  let set =
    ancestors.get_or_insert_with(|| js_sys::Set::new(&JsValue::UNDEFINED));
  if set.has(value) {
    return Err(throw_error("Cannot convert circular structure to JSON"));
  }
  set.add(value);
  Ok(())
}

fn is_enumerable_own_property(
  target: &JsValue,
  key: &JsValue,
) -> Result<bool, JsValue> {
  let desc = js_sys::Reflect::get_own_property_descriptor(
    target.unchecked_ref::<js_sys::Object>(),
    key,
  )?;
  if !desc.is_object() {
    return Ok(false);
  }
  let enumerable =
    js_sys::Reflect::get(&desc, &JsValue::from_str("enumerable"))?;
  Ok(enumerable.is_truthy())
}

fn is_unsupported_object(value: &JsValue) -> Result<bool, JsValue> {
  if js_sys::ArrayBuffer::is_view(value) {
    return Ok(true);
  }
  // use Object.prototype.toString so cross-realm built-ins and boxed
  // primitives are rejected without invoking Proxy [[GetPrototypeOf]] traps
  let tag = js_object_to_string(value)?;
  Ok(matches!(
    tag.as_str(),
    "[object Date]"
      | "[object RegExp]"
      | "[object Map]"
      | "[object Set]"
      | "[object WeakMap]"
      | "[object WeakSet]"
      | "[object WeakRef]"
      | "[object ArrayBuffer]"
      | "[object SharedArrayBuffer]"
      | "[object Promise]"
      | "[object Error]"
      | "[object Number]"
      | "[object String]"
      | "[object Boolean]"
      | "[object BigInt]"
      | "[object Symbol]"
  ))
}

fn parse_number_to_f64(raw: &str) -> Option<f64> {
  let (negative, unsigned) = if let Some(rest) = raw.strip_prefix('-') {
    (true, rest)
  } else if let Some(rest) = raw.strip_prefix('+') {
    (false, rest)
  } else {
    (false, raw)
  };

  match unsigned {
    "Infinity" => {
      return Some(if negative {
        f64::NEG_INFINITY
      } else {
        f64::INFINITY
      });
    }
    "NaN" => return Some(f64::NAN),
    _ => {}
  }

  if let Some(hex_digits) = unsigned
    .strip_prefix("0x")
    .or_else(|| unsigned.strip_prefix("0X"))
  {
    return parse_hex_to_f64(hex_digits, negative);
  }

  if !is_valid_decimal_number(unsigned) {
    return None;
  }

  let num_str = if negative { raw } else { unsigned };
  num_str.parse::<f64>().ok()
}

fn parse_hex_to_f64(hex_digits: &str, negative: bool) -> Option<f64> {
  if hex_digits.is_empty()
    || !hex_digits.bytes().all(|b| b.is_ascii_hexdigit())
  {
    return None;
  }

  let trimmed = hex_digits.trim_start_matches('0');
  if trimmed.is_empty() {
    return Some(if negative { -0.0 } else { 0.0 });
  }

  let magnitude = if trimmed.len() <= 16 {
    u64::from_str_radix(trimmed, 16).ok()? as f64
  } else if trimmed.len() <= 32 {
    u128::from_str_radix(trimmed, 16).ok()? as f64
  } else if trimmed.len() > 256 {
    f64::INFINITY
  } else {
    // keep the top 16 hex digits (61..=64 bits) and fold any remaining
    // non-zero bits into the LSB as a sticky bit for IEEE-754 rounding
    let mut top = u64::from_str_radix(&trimmed[..16], 16).ok()?;
    if trimmed[16..].bytes().any(|b| b != b'0') {
      top |= 1;
    }
    let remaining_digits = (trimmed.len() - 16) as i32;
    (top as f64) * 16.0_f64.powi(remaining_digits)
  };

  Some(if negative { -magnitude } else { magnitude })
}

fn is_valid_decimal_number(s: &str) -> bool {
  let bytes = s.as_bytes();
  let mut i = 0;
  let mut has_int_digits = false;

  match bytes.get(i) {
    Some(b'0') => {
      has_int_digits = true;
      i += 1;
      if matches!(bytes.get(i), Some(b'0'..=b'9')) {
        return false;
      }
    }
    Some(b'1'..=b'9') => {
      has_int_digits = true;
      i += 1;
      while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
      }
    }
    _ => {}
  }

  let mut has_frac_digits = false;
  if bytes.get(i) == Some(&b'.') {
    i += 1;
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
      i += 1;
    }
    has_frac_digits = i > start;
  }

  if !has_int_digits && !has_frac_digits {
    return false;
  }

  if matches!(bytes.get(i), Some(b'e' | b'E')) {
    i += 1;
    if matches!(bytes.get(i), Some(b'+' | b'-')) {
      i += 1;
    }
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
      i += 1;
    }
    if i == start {
      return false;
    }
  }

  i == bytes.len()
}

#[cfg(test)]
mod tests {
  use super::parse_number_to_f64;

  #[test]
  fn parses_non_finite_numbers() {
    assert_eq!(parse_number_to_f64("Infinity"), Some(f64::INFINITY));
    assert_eq!(parse_number_to_f64("+Infinity"), Some(f64::INFINITY));
    assert_eq!(parse_number_to_f64("-Infinity"), Some(f64::NEG_INFINITY));
    assert!(parse_number_to_f64("NaN").unwrap().is_nan());
    assert!(parse_number_to_f64("+NaN").unwrap().is_nan());
    assert!(parse_number_to_f64("-NaN").unwrap().is_nan());
  }

  #[test]
  fn parses_decimal_and_special_numbers() {
    assert_eq!(
      parse_number_to_f64("0").map(f64::to_bits),
      Some(0.0_f64.to_bits())
    );
    assert_eq!(
      parse_number_to_f64("+0").map(f64::to_bits),
      Some(0.0_f64.to_bits())
    );
    assert_eq!(
      parse_number_to_f64("-0").map(f64::to_bits),
      Some((-0.0_f64).to_bits())
    );
    assert_eq!(parse_number_to_f64(".5"), Some(0.5));
    assert_eq!(parse_number_to_f64("-.5"), Some(-0.5));
    assert_eq!(parse_number_to_f64("+.5"), Some(0.5));
    assert_eq!(parse_number_to_f64("5."), Some(5.0));
    assert_eq!(parse_number_to_f64("5.e2"), Some(500.0));
    assert_eq!(
      parse_number_to_f64("9007199254740992"),
      Some(9007199254740992.0)
    );
    assert_eq!(
      parse_number_to_f64("-9007199254740992"),
      Some(-9007199254740992.0)
    );
    assert_eq!(parse_number_to_f64("1e400"), Some(f64::INFINITY));
    assert_eq!(parse_number_to_f64("-1e400"), Some(f64::NEG_INFINITY));
    assert_eq!(
      parse_number_to_f64("1e-400").map(f64::to_bits),
      Some(0.0_f64.to_bits())
    );
    assert_eq!(
      parse_number_to_f64("-1e-400").map(f64::to_bits),
      Some((-0.0_f64).to_bits())
    );
  }

  #[test]
  fn parses_hex_numbers_including_large_values() {
    assert_eq!(
      parse_number_to_f64("0x0").map(f64::to_bits),
      Some(0.0_f64.to_bits())
    );
    assert_eq!(
      parse_number_to_f64("-0x0").map(f64::to_bits),
      Some((-0.0_f64).to_bits())
    );
    assert_eq!(parse_number_to_f64("+0xFF"), Some(255.0));
    assert_eq!(
      parse_number_to_f64("0x20000000000000"),
      Some(9007199254740992.0)
    );
    assert_eq!(
      parse_number_to_f64("0x10000000000000000"),
      Some(18446744073709551616.0)
    );
    assert_eq!(
      parse_number_to_f64(&format!("0x{}", "f".repeat(256))),
      Some(f64::INFINITY)
    );
    assert_eq!(
      parse_number_to_f64(&format!("-0x{}", "f".repeat(257))),
      Some(f64::NEG_INFINITY)
    );
    // leading zeros beyond 256 digits do not trigger overflow
    assert_eq!(
      parse_number_to_f64(&format!("0x{}1", "0".repeat(300))),
      Some(1.0)
    );
    // sticky-bit rounding in the 33..=255 digit range (exact tie to even vs tie+1)
    let exact_tie_even = format!("0x1000000000000080{}", "0".repeat(20));
    let above_tie = format!("0x1000000000000080{}1", "0".repeat(19));
    let expected_even = (0x1000_0000_0000_0000_u64 as f64) * 16.0_f64.powi(20);
    let expected_up = (0x1000_0000_0000_0100_u64 as f64) * 16.0_f64.powi(20);
    assert_ne!(expected_even, expected_up);
    assert_eq!(parse_number_to_f64(&exact_tie_even), Some(expected_even));
    assert_eq!(parse_number_to_f64(&above_tie), Some(expected_up));
    // largest hex integer that rounds down to f64::MAX
    let max_below_tie = format!("0xfffffffffffffbff{}", "f".repeat(240));
    assert_eq!(parse_number_to_f64(&max_below_tie), Some(f64::MAX));
    // exact tie above f64::MAX rounds to infinity
    let at_tie = format!("0xfffffffffffffc00{}", "0".repeat(240));
    assert_eq!(parse_number_to_f64(&at_tie), Some(f64::INFINITY));
  }

  #[test]
  fn rejects_invalid_number_strings() {
    for invalid in [
      "", ".", "+.", "-.", ".e1", "00", "01", "-01", "+-1", "--1", "1e",
      "1e+", "0x", "0x+1", "0x1g", "inf", "nan", "1a",
    ] {
      assert_eq!(parse_number_to_f64(invalid), None, "input={invalid:?}");
    }
  }
}
