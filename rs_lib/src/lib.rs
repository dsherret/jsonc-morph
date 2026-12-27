mod js_value;

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;

use js_sys::JsString;
use js_value::cst_node_to_js;
use js_value::js_value_to_cst_input;
use js_value::json_value_to_js;
use jsonc_parser::ParseOptions;
use jsonc_parser::cst;
use jsonc_parser::cst::CstContainerNode;
use jsonc_parser::cst::CstLeafNode;
use jsonc_parser::cst::CstNode as JsoncCstNode;
use wasm_bindgen::prelude::*;

pub(crate) fn throw_error(msg: &str) -> JsValue {
  js_sys::Error::new(msg).into()
}

#[wasm_bindgen]
extern "C" {
  #[wasm_bindgen(typescript_type = "ParseOptions")]
  pub type JsoncParseOptionsObject;

  #[wasm_bindgen(typescript_type = "JsonValue")]
  pub type JsonValue;

  #[wasm_bindgen(typescript_type = "PropertyComparator")]
  pub type PropertyComparator;

  #[wasm_bindgen(typescript_type = "ElementComparator")]
  pub type ElementComparator;

  #[wasm_bindgen(typescript_type = "SortOptions<ObjectProp>")]
  pub type PropertySortOptions;

  #[wasm_bindgen(typescript_type = "SortOptions<Node>")]
  pub type ElementSortOptions;

  #[wasm_bindgen(js_namespace = Math, js_name = sign, catch)]
  fn js_math_sign(value: &JsValue) -> Result<f64, JsValue>;
}

#[wasm_bindgen(typescript_custom_section)]
const TS_APPEND_CONTENT: &'static str = r#"
/**
 * Options for parsing JSONC.
 *
 * When used with `parse`/`parseToValue`, all options default to `true` (permissive).
 * When used with `parseStrict`/`parseToValueStrict`, all options default to `false` (strict).
 */
export interface ParseOptions {
  /** Allow comments. */
  allowComments?: boolean;
  /** Allow trailing commas. */
  allowTrailingCommas?: boolean;
  /** Allow loose object property names (unquoted keys). */
  allowLooseObjectPropertyNames?: boolean;
  /** Allow missing commas between elements. */
  allowMissingCommas?: boolean;
  /** Allow single-quoted strings. */
  allowSingleQuotedStrings?: boolean;
  /** Allow hexadecimal numbers (e.g., 0xFF). */
  allowHexadecimalNumbers?: boolean;
  /** Allow unary plus on numbers (e.g., +42). */
  allowUnaryPlusNumbers?: boolean;
  /** Allow a leading or trailing decimal point on numbers (e.g., .5 or 5.). */
  allowBareDecimalPointNumbers?: boolean;
  /** Allow the numbers Infinity, -Infinity and NaN. */
  allowNonFiniteNumbers?: boolean;
  /** Allow JSON5 string escapes (e.g., \x41, \v and line continuations). */
  allowExtendedStringEscapes?: boolean;
}

export type JsonValue = string | number | boolean | null | JsonValue[] | { [key: string]: JsonValue };

/** Compares two object properties, like the callback `Array.prototype.sort` takes. */
export type PropertyComparator = (a: ObjectProp, b: ObjectProp) => number;

/** Compares two array elements, like the callback `Array.prototype.sort` takes. */
export type ElementComparator = (a: Node, b: Node) => number;

/** Options for sorting an object's properties or an array's elements. */
export interface SortOptions<TMember = Node> {
  /**
   * Leave the comments that head a group where they were written.
   *
   * `true` pins every comment above a member that has a blank line above it, which reads as a
   * heading for the members beneath rather than as a description of the first of them. A comment
   * written flush against its member still travels with that member.
   *
   * Pass a function for finer control: it is handed a member and the comments written above it,
   * and returns how many of them, counting from the top, stay where they were written. The rest
   * travel with the member. Use it when a block is partly a heading and partly a note about the
   * member beneath it. Each comment is a `Node`; read its text with `toString()`.
   *
   * The function must not add or remove members. Doing so leaves the sort with nothing safe to
   * write back, so it gives up and leaves the container as the function left it.
   */
  pinCommentHeaders?: boolean | ((member: TMember, comments: Node[]) => number);
  /**
   * Sort each run of members between blank lines on its own, so that no member crosses one.
   *
   * A blank line, and whatever was written under it, is the boundary between two groups, and a
   * boundary stays where it is.
   */
  withinGroups?: boolean;
}
"#;

/// Parses a JSONC (JSON with Comments) string into a concrete syntax tree.
/// @param text - The JSONC text to parse
/// @param options - Optional parsing options
/// @returns The root node of the parsed CST
#[wasm_bindgen]
pub fn parse(
  text: &str,
  options: Option<JsoncParseOptionsObject>,
) -> Result<RootNode, JsValue> {
  let parse_options = match options {
    Some(opts) => parse_options_from_js(&opts.into()),
    None => ParseOptions::default(),
  };

  let root = cst::CstRootNode::parse(text, &parse_options)
    .map_err(|e| throw_error(&format!("Parse error: {}", e)))?;
  Ok(RootNode { inner: root })
}

/// Parses a JSONC (JSON with Comments) string directly to a JavaScript value.
/// @param text - The JSONC text to parse
/// @param options - Optional parsing options
/// @returns The plain JavaScript value (object, array, string, number, boolean, or null), or undefined if the document is empty
/// @throws If the text cannot be parsed
#[wasm_bindgen(js_name = parseToValue)]
pub fn parse_to_value(
  text: &str,
  options: Option<JsoncParseOptionsObject>,
) -> Result<JsValue, JsValue> {
  let parse_options = match options {
    Some(opts) => parse_options_from_js(&opts.into()),
    None => ParseOptions::default(),
  };

  let value = jsonc_parser::parse_to_value(text, &parse_options)
    .map_err(|e| throw_error(&format!("Parse error: {}", e)))?;

  Ok(match value {
    Some(v) => json_value_to_js(v),
    None => JsValue::UNDEFINED,
  })
}

fn parse_options_from_js(obj: &JsValue) -> ParseOptions {
  let defaults = ParseOptions::default();

  if !obj.is_object() {
    return defaults;
  }

  let allow_comments = js_sys::Reflect::get(obj, &"allowComments".into())
    .ok()
    .and_then(|v| v.as_bool())
    .unwrap_or(defaults.allow_comments);

  let allow_trailing_commas =
    js_sys::Reflect::get(obj, &"allowTrailingCommas".into())
      .ok()
      .and_then(|v| v.as_bool())
      .unwrap_or(defaults.allow_trailing_commas);

  let allow_loose_object_property_names =
    js_sys::Reflect::get(obj, &"allowLooseObjectPropertyNames".into())
      .ok()
      .and_then(|v| v.as_bool())
      .unwrap_or(defaults.allow_loose_object_property_names);

  let allow_missing_commas =
    js_sys::Reflect::get(obj, &"allowMissingCommas".into())
      .ok()
      .and_then(|v| v.as_bool())
      .unwrap_or(defaults.allow_missing_commas);

  let allow_single_quoted_strings =
    js_sys::Reflect::get(obj, &"allowSingleQuotedStrings".into())
      .ok()
      .and_then(|v| v.as_bool())
      .unwrap_or(defaults.allow_single_quoted_strings);

  let allow_hexadecimal_numbers =
    js_sys::Reflect::get(obj, &"allowHexadecimalNumbers".into())
      .ok()
      .and_then(|v| v.as_bool())
      .unwrap_or(defaults.allow_hexadecimal_numbers);

  let allow_unary_plus_numbers =
    js_sys::Reflect::get(obj, &"allowUnaryPlusNumbers".into())
      .ok()
      .and_then(|v| v.as_bool())
      .unwrap_or(defaults.allow_unary_plus_numbers);

  let allow_bare_decimal_point_numbers =
    js_sys::Reflect::get(obj, &"allowBareDecimalPointNumbers".into())
      .ok()
      .and_then(|v| v.as_bool())
      .unwrap_or(defaults.allow_bare_decimal_point_numbers);

  let allow_non_finite_numbers =
    js_sys::Reflect::get(obj, &"allowNonFiniteNumbers".into())
      .ok()
      .and_then(|v| v.as_bool())
      .unwrap_or(defaults.allow_non_finite_numbers);

  let allow_extended_string_escapes =
    js_sys::Reflect::get(obj, &"allowExtendedStringEscapes".into())
      .ok()
      .and_then(|v| v.as_bool())
      .unwrap_or(defaults.allow_extended_string_escapes);

  ParseOptions {
    allow_comments,
    allow_trailing_commas,
    allow_loose_object_property_names,
    allow_missing_commas,
    allow_single_quoted_strings,
    allow_hexadecimal_numbers,
    allow_unary_plus_numbers,
    allow_bare_decimal_point_numbers,
    allow_non_finite_numbers,
    allow_extended_string_escapes,
  }
}

/// Reads a sort option off the options object, if one was given at all.
fn sort_option(options: &JsValue, name: &str) -> Option<JsValue> {
  if options.is_undefined() || options.is_null() {
    return None;
  }
  js_sys::Reflect::get(options, &JsValue::from_str(name))
    .ok()
    .filter(|value| !value.is_undefined() && !value.is_null())
}

/// Whether the sort was asked to sort each run of members between blank lines on its own.
fn sorts_within_groups(options: &JsValue) -> bool {
  sort_option(options, "withinGroups")
    .map(|value| value.is_truthy())
    .unwrap_or(false)
}

/// Asks a JavaScript rule how many of the comments above a member stay where they were written.
///
/// The rule is handed the member and those comments, the same as the Rust API hands them over.
fn pinned_comment_count(
  rule: &JsValue,
  element: &JsValue,
  comments: &[cst::CstComment],
) -> Result<usize, JsValue> {
  let Some(rule) = rule.dyn_ref::<js_sys::Function>() else {
    return Ok(0);
  };
  let js_comments = comments
    .iter()
    .map(|comment| {
      JsValue::from(Node {
        inner: JsoncCstNode::Leaf(CstLeafNode::Comment(comment.clone())),
      })
    })
    .collect::<js_sys::Array>();
  let result = rule.call2(&JsValue::NULL, element, &js_comments)?;
  let count = result
    .as_f64()
    .filter(|count| *count > 0.0)
    .map(|count| count as usize)
    .unwrap_or(0);
  Ok(count)
}

/// Computes the sorted position order for members, sorting each blank-line group
/// independently when `starts_group` is provided so comparators never cross group boundaries.
fn sort_positions(
  compare: &js_sys::Function,
  values: &[JsValue],
  starts_group: Option<&[bool]>,
) -> Result<Vec<usize>, JsValue> {
  let Some(starts_group) = starts_group else {
    return comparator_order(compare, values);
  };
  let mut order = Vec::with_capacity(values.len());
  let mut start = 0;
  while start < values.len() {
    let mut end = start + 1;
    while end < values.len() && !starts_group[end] {
      end += 1;
    }
    let group_order = comparator_order(compare, &values[start..end])?;
    order.extend(group_order.into_iter().map(|pos| start + pos));
    start = end;
  }
  Ok(order)
}

/// Works out the order a JavaScript comparator puts some nodes in.
///
/// The comparing is done up front and on its own, so that a comparator that throws leaves the
/// document exactly as it was rather than half sorted. The caller then applies the order as a key,
/// which keeps the sort itself consistent whatever the comparator answered.
///
/// The merging below is done by hand rather than with [`slice::sort_by`] because a comparator that
/// contradicts itself is ordinary in JavaScript -- `(a, b) => a.name > b.name` is a common way to
/// write one -- and Rust's sort answers that by panicking, which crosses the wasm boundary as a
/// trap that takes the whole module down. A merge leaves such a comparator with an order nobody
/// promised anything about, which is what `Array.prototype.sort` does too.
fn comparator_order(
  compare: &js_sys::Function,
  values: &[JsValue],
) -> Result<Vec<usize>, JsValue> {
  let mut order = (0..values.len()).collect::<Vec<_>>();
  let mut merged = order.clone();
  let mut width = 1;
  while width < order.len() {
    let mut start = 0;
    while start < order.len() {
      let middle = (start + width).min(order.len());
      let end = (start + 2 * width).min(order.len());
      let (mut left, mut right, mut at) = (start, middle, start);
      while left < middle || right < end {
        // the left run wins a tie, which is what keeps the sort stable
        let take_left = if left >= middle {
          false
        } else if right >= end {
          true
        } else {
          compare_values(compare, values, order[left], order[right])?
            != Ordering::Greater
        };
        merged[at] = if take_left {
          left += 1;
          order[left - 1]
        } else {
          right += 1;
          order[right - 1]
        };
        at += 1;
      }
      start = end;
    }
    std::mem::swap(&mut order, &mut merged);
    width *= 2;
  }
  Ok(order)
}

/// Asks the comparator which of two values comes first, reading its answer the way
/// `Array.prototype.sort` does.
fn compare_values(
  compare: &js_sys::Function,
  values: &[JsValue],
  left: usize,
  right: usize,
) -> Result<Ordering, JsValue> {
  let result = compare.call2(&JsValue::NULL, &values[left], &values[right])?;
  let answer = if let Some(n) = result.as_f64() {
    n
  } else {
    // Math.sign applies ECMAScript ToNumber directly, rejecting BigInt and Symbol
    // while coercing booleans, strings, objects, and undefined like Array.prototype.sort
    js_math_sign(&result)?
  };
  // a comparator with no opinion, or none that survived being turned into a number, leaves the
  // two where they were
  Ok(answer.partial_cmp(&0.0).unwrap_or(Ordering::Equal))
}

/// Checks whether a container's direct children are identical to a prior snapshot.
fn children_unchanged(
  before: &[JsoncCstNode],
  after_len: usize,
) -> bool {
  after_len == before.len()
    && before
      .iter()
      .enumerate()
      .all(|(idx, child)| child.parent().is_some() && child.child_index() == idx)
}

/// Turns an order over positions into the rank of each node, looked up by where it sits among its
/// siblings, which is what identifies a node while nothing has moved yet.
fn ranks_by_child_index(
  order: &[usize],
  child_indexes: &[usize],
) -> HashMap<usize, usize> {
  order
    .iter()
    .enumerate()
    .map(|(rank, &position)| (child_indexes[position], rank))
    .collect()
}

thread_local! {
  static LF: JsString = JsString::from("\n");
  static CRLF: JsString = JsString::from("\r\n");
  static CR: JsString = JsString::from("\r");
}

/// Represents the root node of a JSONC document.
/// This is the entry point for manipulating the concrete syntax tree.
#[wasm_bindgen]
pub struct RootNode {
  inner: cst::CstRootNode,
}

#[wasm_bindgen]
impl RootNode {
  /// Returns the root value node.
  /// @returns The root value, or undefined if the document is empty
  #[wasm_bindgen(js_name = value)]
  pub fn value(&self) -> Option<Node> {
    self.inner.value().map(|v| Node { inner: v })
  }

  /// Returns the root value node, throwing if empty.
  /// @returns The root value
  /// @throws If the document is empty
  #[wasm_bindgen(js_name = valueOrThrow)]
  pub fn value_or_throw(&self) -> Result<Node, JsValue> {
    self
      .value()
      .ok_or_else(|| throw_error("Expected a value, but found none"))
  }

  /// Returns the root value as an object if it is one.
  /// @returns The object, or undefined if root is not an object
  #[wasm_bindgen(js_name = asObject)]
  pub fn as_object(&self) -> Option<JsonObject> {
    self.inner.object_value().map(|o| JsonObject { inner: o })
  }

  /// Returns the root value as an object, throwing if it's not an object.
  /// @returns The object
  /// @throws If the root is not an object
  #[wasm_bindgen(js_name = asObjectOrThrow)]
  pub fn as_object_or_throw(&self) -> Result<JsonObject, JsValue> {
    self.as_object().ok_or_else(|| {
      throw_error("Expected an object value, but found a different type")
    })
  }

  /// Returns the root value as an object, creating an empty object if the root is empty.
  /// Returns undefined if the root contains a value of a different type.
  /// @returns The object, or undefined if a non-object value exists
  #[wasm_bindgen(js_name = asObjectOrCreate)]
  pub fn as_object_or_create(&self) -> Option<JsonObject> {
    self
      .inner
      .object_value_or_create()
      .map(|o| JsonObject { inner: o })
  }

  /// Returns the root value as an object, replacing any existing value with an empty object if needed.
  /// Unlike asObjectOrCreate, this always returns an object by replacing non-object values.
  /// @returns The object (always succeeds)
  #[wasm_bindgen(js_name = asObjectOrForce)]
  pub fn as_object_or_force(&self) -> JsonObject {
    JsonObject {
      inner: self.inner.object_value_or_set(),
    }
  }

  /// Returns the root value as an array if it is one.
  /// @returns The array, or undefined if root is not an array
  #[wasm_bindgen(js_name = asArray)]
  pub fn as_array(&self) -> Option<JsonArray> {
    self.inner.array_value().map(|a| JsonArray { inner: a })
  }

  /// Returns the root value as an array, throwing if it's not an array.
  /// @returns The array
  /// @throws If the root is not an array
  #[wasm_bindgen(js_name = asArrayOrThrow)]
  pub fn as_array_or_throw(&self) -> Result<JsonArray, JsValue> {
    self.as_array().ok_or_else(|| {
      throw_error("Expected an array value, but found a different type")
    })
  }

  /// Returns the root value as an array, creating an empty array if the root is empty.
  /// Returns undefined if the root contains a value of a different type.
  /// @returns The array, or undefined if a non-array value exists
  #[wasm_bindgen(js_name = asArrayOrCreate)]
  pub fn as_array_or_create(&self) -> Option<JsonArray> {
    self
      .inner
      .array_value_or_create()
      .map(|a| JsonArray { inner: a })
  }

  /// Returns the root value as an array, replacing any existing value with an empty array if needed.
  /// Unlike asArrayOrCreate, this always returns an array by replacing non-array values.
  /// @returns The array (always succeeds)
  #[wasm_bindgen(js_name = asArrayOrForce)]
  pub fn as_array_or_force(&self) -> JsonArray {
    JsonArray {
      inner: self.inner.array_value_or_set(),
    }
  }

  /// Converts the CST back to a string representation.
  /// @returns The JSONC string
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    self.inner.to_string()
  }

  /// Returns all child nodes including whitespace and punctuation.
  /// @returns Array of all child nodes
  #[wasm_bindgen(js_name = children)]
  pub fn children(&self) -> Vec<Node> {
    self
      .inner
      .children()
      .into_iter()
      .map(|n| Node { inner: n })
      .collect()
  }

  /// Sets the root value of the document.
  /// Accepts any JSON value: string, number, boolean, null, array, or object.
  /// @param value - The new value to set
  #[wasm_bindgen(js_name = setValue)]
  pub fn set_value(&self, value: JsValue) -> Result<(), JsValue> {
    let cst_input = js_value_to_cst_input(&value)?;
    self.inner.set_value(cst_input);
    Ok(())
  }

  /// Configures whether trailing commas should be used throughout the document.
  /// When enabled, trailing commas are added for multiline formatting in objects and arrays.
  /// @param enabled - Whether to enable trailing commas
  #[wasm_bindgen(js_name = setTrailingCommas)]
  pub fn set_trailing_commas(&self, enabled: bool) {
    use jsonc_parser::cst::TrailingCommaMode;
    let mode = if enabled {
      TrailingCommaMode::IfMultiline
    } else {
      TrailingCommaMode::Never
    };
    self.inner.set_trailing_commas(mode);
  }

  /// Clears all children from the root node, leaving an empty document.
  #[wasm_bindgen(js_name = clearChildren)]
  pub fn clear_children(&self) {
    self.inner.clear_children();
  }

  /// Returns the indentation string used for a single level.
  /// @returns The single-level indentation string (e.g., "  " or "\t")
  #[wasm_bindgen(js_name = singleIndentText)]
  pub fn single_indent_text(&self) -> Option<String> {
    self.inner.single_indent_text()
  }

  /// Returns the newline kind used in the document.
  /// @returns One of "\n", "\r\n", or "\r"
  #[wasm_bindgen(js_name = newlineKind)]
  pub fn newline_kind(&self) -> JsString {
    match self.inner.newline_kind() {
      cst::CstNewlineKind::LineFeed => LF.with(|s| s.clone()),
      cst::CstNewlineKind::CarriageReturnLineFeed => CRLF.with(|s| s.clone()),
      cst::CstNewlineKind::CarriageReturn => CR.with(|s| s.clone()),
    }
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }

  /// Returns child nodes excluding whitespace, comments, and punctuation.
  /// @returns Array of significant child nodes
  #[wasm_bindgen(js_name = childrenExcludeTriviaAndTokens)]
  pub fn children_exclude_trivia_and_tokens(&self) -> Vec<Node> {
    self
      .inner
      .children_exclude_trivia_and_tokens()
      .into_iter()
      .map(|n| Node { inner: n })
      .collect()
  }

  /// Returns the child node at the specified index.
  /// @param index - The child index
  /// @returns The child node, or undefined if index is out of bounds
  #[wasm_bindgen(js_name = childAtIndex)]
  pub fn child_at_index(&self, index: usize) -> Option<Node> {
    self.inner.child_at_index(index).map(|n| Node { inner: n })
  }

  /// Converts the CST to a plain JavaScript value, similar to JSON.parse.
  /// This recursively converts the root value to its JavaScript equivalent.
  /// Comments and formatting information are discarded.
  /// @returns The plain JavaScript value (object, array, string, number, boolean, or null), or undefined if the document is empty or cannot be converted
  #[wasm_bindgen(js_name = toValue)]
  pub fn to_value(&self) -> JsValue {
    if let Some(value_node) = self.value() {
      value_node.to_value()
    } else {
      JsValue::UNDEFINED
    }
  }
}

/// Represents a generic node in the CST.
/// Can be a container node (root, object, array, or property) or a leaf node (literal value, word literal, trivia, or token).
#[wasm_bindgen]
#[derive(Clone)]
pub struct Node {
  inner: JsoncCstNode,
}

#[wasm_bindgen]
impl Node {
  /// Removes this node from its parent.
  /// Works for any node kind, including whitespace, comments, tokens, containers, and leaf values.
  /// After calling this method, the node is detached from the CST and can no longer be used.
  #[wasm_bindgen(js_name = remove)]
  pub fn remove(self) {
    self.inner.remove();
  }

  /// Returns true if this node is a container (root, object, array, or property).
  /// @returns true if this is a container node
  #[wasm_bindgen(js_name = isContainer)]
  pub fn is_container(&self) -> bool {
    matches!(self.inner, JsoncCstNode::Container(_))
  }

  /// Returns true if this node is a leaf node (literal value, word literal, trivia, or token).
  /// @returns true if this is a leaf node
  #[wasm_bindgen(js_name = isLeaf)]
  pub fn is_leaf(&self) -> bool {
    matches!(self.inner, JsoncCstNode::Leaf(_))
  }

  /// Returns true if this node is an object property.
  /// @returns true if this node is an object property
  #[wasm_bindgen(js_name = isObjectProp)]
  pub fn is_object_prop(&self) -> bool {
    matches!(
      self.inner,
      JsoncCstNode::Container(CstContainerNode::ObjectProp(_))
    )
  }

  /// Converts this node to an object property if it is one.
  /// @returns The object property, or undefined if this node is not an object property
  #[wasm_bindgen(js_name = asObjectProp)]
  pub fn as_object_prop(&self) -> Option<ObjectProp> {
    match &self.inner {
      JsoncCstNode::Container(CstContainerNode::ObjectProp(prop)) => {
        Some(ObjectProp {
          inner: prop.clone(),
        })
      }
      _ => None,
    }
  }

  /// Converts this node to an object property, throwing if it's not one.
  /// @returns The object property
  /// @throws If this node is not an object property
  #[wasm_bindgen(js_name = asObjectPropOrThrow)]
  pub fn as_object_prop_or_throw(&self) -> Result<ObjectProp, JsValue> {
    self.as_object_prop().ok_or_else(|| {
      throw_error(
        "Expected an object property node, but found a different type",
      )
    })
  }

  /// Converts this node to an object if it is one.
  /// @returns The object, or undefined if this node is not an object
  #[wasm_bindgen(js_name = asObject)]
  pub fn as_object(&self) -> Option<JsonObject> {
    match &self.inner {
      JsoncCstNode::Container(CstContainerNode::Object(obj)) => {
        Some(JsonObject { inner: obj.clone() })
      }
      _ => None,
    }
  }

  /// Converts this node to an object, throwing if it's not an object.
  /// @returns The object
  /// @throws If this node is not an object
  #[wasm_bindgen(js_name = asObjectOrThrow)]
  pub fn as_object_or_throw(&self) -> Result<JsonObject, JsValue> {
    match &self.inner {
      JsoncCstNode::Container(CstContainerNode::Object(obj)) => {
        Ok(JsonObject { inner: obj.clone() })
      }
      _ => Err(throw_error(
        "Expected an object node, but found a different type",
      )),
    }
  }

  /// Converts this node to an array if it is one.
  /// @returns The array, or undefined if this node is not an array
  #[wasm_bindgen(js_name = asArray)]
  pub fn as_array(&self) -> Option<JsonArray> {
    match &self.inner {
      JsoncCstNode::Container(CstContainerNode::Array(arr)) => {
        Some(JsonArray { inner: arr.clone() })
      }
      _ => None,
    }
  }

  /// Converts this node to an array, throwing if it's not an array.
  /// @returns The array
  /// @throws If this node is not an array
  #[wasm_bindgen(js_name = asArrayOrThrow)]
  pub fn as_array_or_throw(&self) -> Result<JsonArray, JsValue> {
    match &self.inner {
      JsoncCstNode::Container(CstContainerNode::Array(arr)) => {
        Ok(JsonArray { inner: arr.clone() })
      }
      _ => Err(throw_error(
        "Expected an array node, but found a different type",
      )),
    }
  }

  /// Converts this node to the root node if it is one.
  /// @returns The root node, or undefined if this is not a root node
  #[wasm_bindgen(js_name = asRootNode)]
  pub fn as_root_node(&self) -> Option<RootNode> {
    self.inner.as_root_node().map(|r| RootNode { inner: r })
  }

  /// Converts this node to the root node, throwing if it's not a root node.
  /// @returns The root node
  /// @throws If this node is not a root node
  #[wasm_bindgen(js_name = asRootNodeOrThrow)]
  pub fn as_root_node_or_throw(&self) -> Result<RootNode, JsValue> {
    self.as_root_node().ok_or_else(|| {
      throw_error("Expected a root node, but found a different type")
    })
  }

  /// Returns the decoded string value if this node is a string literal.
  /// @returns The string value, or undefined if this node is not a string
  #[wasm_bindgen(js_name = asString)]
  pub fn as_string(&self) -> Option<String> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::StringLit(s)) => s.decoded_value().ok(),
      _ => None,
    }
  }

  /// Returns the decoded string value, throwing if not a string.
  /// @returns The string value
  /// @throws If this node is not a string
  #[wasm_bindgen(js_name = asStringOrThrow)]
  pub fn as_string_or_throw(&self) -> Result<String, JsValue> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::StringLit(s)) => s
        .decoded_value()
        .map_err(|e| throw_error(&format!("Failed to decode string: {}", e))),
      _ => Err(throw_error(
        "Expected a string node, but found a different type",
      )),
    }
  }

  /// Returns the raw string representation of a number literal.
  /// Returns a string to preserve the exact formatting (e.g., "1.0" vs "1", "1e10" vs "10000000000").
  /// @returns The number as a string, or undefined if this node is not a number
  #[wasm_bindgen(js_name = numberValue)]
  pub fn number_value(&self) -> Option<String> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::NumberLit(n)) => Some(n.to_string()),
      _ => None,
    }
  }

  /// Returns the raw string representation of a number literal, throwing if not a number.
  /// Returns a string to preserve the exact formatting (e.g., "1.0" vs "1", "1e10" vs "10000000000").
  /// @returns The number as a string
  /// @throws If this node is not a number
  #[wasm_bindgen(js_name = numberValueOrThrow)]
  pub fn number_value_or_throw(&self) -> Result<String, JsValue> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::NumberLit(n)) => Ok(n.to_string()),
      _ => Err(throw_error(
        "Expected a number node, but found a different type",
      )),
    }
  }

  /// Returns the boolean value if this node is a boolean literal.
  /// @returns The boolean value, or undefined if this node is not a boolean
  #[wasm_bindgen(js_name = asBoolean)]
  pub fn as_boolean(&self) -> Option<bool> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::BooleanLit(b)) => Some(b.value()),
      _ => None,
    }
  }

  /// Returns the boolean value, throwing if not a boolean.
  /// @returns The boolean value
  /// @throws If this node is not a boolean
  #[wasm_bindgen(js_name = asBooleanOrThrow)]
  pub fn as_boolean_or_throw(&self) -> Result<bool, JsValue> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::BooleanLit(b)) => Ok(b.value()),
      _ => Err(throw_error(
        "Expected a boolean node, but found a different type",
      )),
    }
  }

  /// Returns true if this node is a null keyword.
  /// @returns true if this node represents null
  #[wasm_bindgen(js_name = isNull)]
  pub fn is_null(&self) -> bool {
    matches!(self.inner, JsoncCstNode::Leaf(CstLeafNode::NullKeyword(_)))
  }

  /// Returns true if this node is a string literal.
  /// @returns true if this node is a string
  #[wasm_bindgen(js_name = isString)]
  pub fn is_string(&self) -> bool {
    matches!(self.inner, JsoncCstNode::Leaf(CstLeafNode::StringLit(_)))
  }

  /// Returns true if this node is a number literal.
  /// @returns true if this node is a number
  #[wasm_bindgen(js_name = isNumber)]
  pub fn is_number(&self) -> bool {
    matches!(self.inner, JsoncCstNode::Leaf(CstLeafNode::NumberLit(_)))
  }

  /// Returns true if this node is a boolean literal.
  /// @returns true if this node is a boolean
  #[wasm_bindgen(js_name = isBoolean)]
  pub fn is_boolean(&self) -> bool {
    matches!(self.inner, JsoncCstNode::Leaf(CstLeafNode::BooleanLit(_)))
  }

  /// Returns this node as a StringLit if it is one.
  /// @returns The StringLit, or undefined if this node is not a string literal
  #[wasm_bindgen(js_name = asStringLit)]
  pub fn as_string_lit(&self) -> Option<StringLit> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::StringLit(s)) => {
        Some(StringLit { inner: s.clone() })
      }
      _ => None,
    }
  }

  /// Returns this node as a StringLit, throwing if it's not a string literal.
  /// @returns The StringLit
  /// @throws If this node is not a string literal
  #[wasm_bindgen(js_name = asStringLitOrThrow)]
  pub fn as_string_lit_or_throw(&self) -> Result<StringLit, JsValue> {
    self.as_string_lit().ok_or_else(|| {
      throw_error("Expected a string literal node, but found a different type")
    })
  }

  /// Returns this node as a NumberLit if it is one.
  /// @returns The NumberLit, or undefined if this node is not a number literal
  #[wasm_bindgen(js_name = asNumberLit)]
  pub fn as_number_lit(&self) -> Option<NumberLit> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::NumberLit(n)) => {
        Some(NumberLit { inner: n.clone() })
      }
      _ => None,
    }
  }

  /// Returns this node as a NumberLit, throwing if it's not a number literal.
  /// @returns The NumberLit
  /// @throws If this node is not a number literal
  #[wasm_bindgen(js_name = asNumberLitOrThrow)]
  pub fn as_number_lit_or_throw(&self) -> Result<NumberLit, JsValue> {
    self.as_number_lit().ok_or_else(|| {
      throw_error("Expected a number literal node, but found a different type")
    })
  }

  /// Returns this node as a BooleanLit if it is one.
  /// @returns The BooleanLit, or undefined if this node is not a boolean literal
  #[wasm_bindgen(js_name = asBooleanLit)]
  pub fn as_boolean_lit(&self) -> Option<BooleanLit> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::BooleanLit(b)) => {
        Some(BooleanLit { inner: b.clone() })
      }
      _ => None,
    }
  }

  /// Returns this node as a BooleanLit, throwing if it's not a boolean literal.
  /// @returns The BooleanLit
  /// @throws If this node is not a boolean literal
  #[wasm_bindgen(js_name = asBooleanLitOrThrow)]
  pub fn as_boolean_lit_or_throw(&self) -> Result<BooleanLit, JsValue> {
    self.as_boolean_lit().ok_or_else(|| {
      throw_error("Expected a boolean literal node, but found a different type")
    })
  }

  /// Returns this node as a NullKeyword if it is one.
  /// @returns The NullKeyword, or undefined if this node is not a null keyword
  #[wasm_bindgen(js_name = asNullKeyword)]
  pub fn as_null_keyword(&self) -> Option<NullKeyword> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::NullKeyword(n)) => {
        Some(NullKeyword { inner: n.clone() })
      }
      _ => None,
    }
  }

  /// Returns this node as a NullKeyword, throwing if it's not a null keyword.
  /// @returns The NullKeyword
  /// @throws If this node is not a null keyword
  #[wasm_bindgen(js_name = asNullKeywordOrThrow)]
  pub fn as_null_keyword_or_throw(&self) -> Result<NullKeyword, JsValue> {
    self.as_null_keyword().ok_or_else(|| {
      throw_error("Expected a null keyword node, but found a different type")
    })
  }

  /// Returns this node as a WordLit if it is one.
  /// @returns The WordLit, or undefined if this node is not a word literal
  #[wasm_bindgen(js_name = asWordLit)]
  pub fn as_word_lit(&self) -> Option<WordLit> {
    match &self.inner {
      JsoncCstNode::Leaf(CstLeafNode::WordLit(w)) => {
        Some(WordLit { inner: w.clone() })
      }
      _ => None,
    }
  }

  /// Returns this node as a WordLit, throwing if it's not a word literal.
  /// @returns The WordLit
  /// @throws If this node is not a word literal
  #[wasm_bindgen(js_name = asWordLitOrThrow)]
  pub fn as_word_lit_or_throw(&self) -> Result<WordLit, JsValue> {
    self.as_word_lit().ok_or_else(|| {
      throw_error("Expected a word literal node, but found a different type")
    })
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns the parent node, throwing if this is the root.
  /// @returns The parent node
  /// @throws If this node has no parent
  #[wasm_bindgen(js_name = parentOrThrow)]
  pub fn parent_or_throw(&self) -> Result<Node, JsValue> {
    self
      .parent()
      .ok_or_else(|| throw_error("Expected a parent node, but found none"))
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the root node of the document.
  /// @returns The root node, or undefined if detached
  #[wasm_bindgen(js_name = rootNode)]
  pub fn root_node(&self) -> Option<RootNode> {
    self.inner.root_node().map(|r| RootNode { inner: r })
  }

  /// Returns the root node, throwing if detached.
  /// @returns The root node
  /// @throws If this node is detached from the CST
  #[wasm_bindgen(js_name = rootNodeOrThrow)]
  pub fn root_node_or_throw(&self) -> Result<RootNode, JsValue> {
    self
      .root_node()
      .ok_or_else(|| throw_error("Expected a root node, but found none"))
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }

  /// Returns true if this node is trivia (whitespace or comments).
  /// @returns true if this node is trivia
  #[wasm_bindgen(js_name = isTrivia)]
  pub fn is_trivia(&self) -> bool {
    self.inner.is_trivia()
  }

  /// Returns true if this node is a newline character.
  /// @returns true if this node is a newline
  #[wasm_bindgen(js_name = isNewline)]
  pub fn is_newline(&self) -> bool {
    self.inner.is_newline()
  }

  /// Returns true if this node is a comma token.
  /// @returns true if this node is a comma
  #[wasm_bindgen(js_name = isComma)]
  pub fn is_comma(&self) -> bool {
    self.inner.is_comma()
  }

  /// Returns true if this node is a comment.
  /// @returns true if this node is a comment
  #[wasm_bindgen(js_name = isComment)]
  pub fn is_comment(&self) -> bool {
    self.inner.is_comment()
  }

  /// Returns true if this node is a punctuation token (bracket, brace, colon, comma).
  /// @returns true if this node is a token
  #[wasm_bindgen(js_name = isToken)]
  pub fn is_token(&self) -> bool {
    self.inner.is_token()
  }

  /// Returns true if this node is whitespace.
  /// @returns true if this node is whitespace
  #[wasm_bindgen(js_name = isWhitespace)]
  pub fn is_whitespace(&self) -> bool {
    self.inner.is_whitespace()
  }

  /// Returns the character if this node is a single-character token.
  /// @returns The token character, or undefined if not a token
  #[wasm_bindgen(js_name = tokenChar)]
  pub fn token_char(&self) -> Option<String> {
    self.inner.token_char().map(|c| c.to_string())
  }

  /// Returns the element index if this node is an array element.
  /// @returns The element index, or undefined if not an array element
  #[wasm_bindgen(js_name = elementIndex)]
  pub fn element_index(&self) -> Option<usize> {
    self.inner.element_index()
  }

  /// Returns all child nodes including whitespace and punctuation.
  /// @returns Array of all child nodes
  #[wasm_bindgen(js_name = children)]
  pub fn children(&self) -> Vec<Node> {
    self
      .inner
      .children()
      .into_iter()
      .map(|n| Node { inner: n })
      .collect()
  }

  /// Returns child nodes excluding whitespace, comments, and punctuation.
  /// @returns Array of significant child nodes
  #[wasm_bindgen(js_name = childrenExcludeTriviaAndTokens)]
  pub fn children_exclude_trivia_and_tokens(&self) -> Vec<Node> {
    self
      .inner
      .children_exclude_trivia_and_tokens()
      .into_iter()
      .map(|n| Node { inner: n })
      .collect()
  }

  /// Returns the child node at the specified index.
  /// @param index - The child index
  /// @returns The child node, or undefined if index is out of bounds
  #[wasm_bindgen(js_name = childAtIndex)]
  pub fn child_at_index(&self, index: usize) -> Option<Node> {
    self.inner.child_at_index(index).map(|n| Node { inner: n })
  }

  /// Returns whether a blank line separates this from whatever was written before it.
  /// @returns true if a blank line precedes it
  #[wasm_bindgen(js_name = hasBlankLineBefore)]
  pub fn has_blank_line_before(&self) -> bool {
    self.inner.has_blank_line_before()
  }

  /// Returns the node exactly as it was written, trivia and all.
  /// @returns The JSONC text of this node
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    self.inner.to_string()
  }

  /// Converts this CST node to a plain JavaScript value.
  /// This recursively converts objects, arrays, and primitives to their JavaScript equivalents.
  /// Comments and formatting information are discarded.
  /// @returns The plain JavaScript value (object, array, string, number, boolean, or null), or undefined if this node cannot be converted
  #[wasm_bindgen(js_name = toValue)]
  pub fn to_value(&self) -> JsValue {
    cst_node_to_js(&self.inner)
  }
}

/// Represents a JSON object node in the CST.
/// Provides methods for manipulating object properties.
#[wasm_bindgen]
#[derive(Clone)]
pub struct JsonObject {
  inner: cst::CstObject,
}

#[wasm_bindgen]
impl JsonObject {
  /// Returns all properties in the object.
  /// @returns Array of object properties
  #[wasm_bindgen(js_name = properties)]
  pub fn properties(&self) -> Vec<ObjectProp> {
    self
      .inner
      .properties()
      .into_iter()
      .map(|p| ObjectProp { inner: p })
      .collect()
  }

  /// Gets a property by name.
  /// @param key - The property name to look up
  /// @returns The property, or undefined if not found
  #[wasm_bindgen(js_name = get)]
  pub fn get(&self, key: &str) -> Option<ObjectProp> {
    self.inner.get(key).map(|p| ObjectProp { inner: p })
  }

  /// Gets a property by name, throwing if not found.
  /// @param key - The property name to look up
  /// @returns The property
  /// @throws If the property is not found
  #[wasm_bindgen(js_name = getOrThrow)]
  pub fn get_or_throw(&self, key: &str) -> Result<ObjectProp, JsValue> {
    self.get(key).ok_or_else(|| {
      throw_error(&format!(
        "Expected property '{}', but it was not found",
        key
      ))
    })
  }

  /// Gets a property value if it's an object.
  /// @param name - The property name to look up
  /// @returns The object value, or undefined if property doesn't exist or is not an object
  #[wasm_bindgen(js_name = getIfObject)]
  pub fn get_if_object(&self, name: &str) -> Option<JsonObject> {
    self
      .inner
      .object_value(name)
      .map(|o| JsonObject { inner: o })
  }

  /// Gets a property value as an object, throwing if not found or wrong type.
  /// @param name - The property name to look up
  /// @returns The object value
  /// @throws If the property doesn't exist or is not an object
  #[wasm_bindgen(js_name = getIfObjectOrThrow)]
  pub fn get_if_object_or_throw(
    &self,
    name: &str,
  ) -> Result<JsonObject, JsValue> {
    self.get_if_object(name)
      .ok_or_else(|| throw_error(&format!("Expected property '{}' to have an object value, but it was not found or has a different type", name)))
  }

  /// Gets a property value as an object, creating an empty object if the property doesn't exist.
  /// Returns undefined if the property exists but has a non-object value.
  /// @param name - The property name to get
  /// @returns The object value, or undefined if property has a non-object value
  #[wasm_bindgen(js_name = getIfObjectOrCreate)]
  pub fn get_if_object_or_create(&self, name: &str) -> Option<JsonObject> {
    self
      .inner
      .object_value_or_create(name)
      .map(|o| JsonObject { inner: o })
  }

  /// Gets a property value as an object, creating or replacing the value with an empty object if needed.
  /// Unlike getIfObjectOrCreate, this always returns an object by replacing non-object values.
  /// @param name - The property name to get
  /// @returns The object value (always succeeds)
  #[wasm_bindgen(js_name = getIfObjectOrForce)]
  pub fn get_if_object_or_force(&self, name: &str) -> JsonObject {
    JsonObject {
      inner: self.inner.object_value_or_set(name),
    }
  }

  /// Gets a property value if it's an array.
  /// @param name - The property name to look up
  /// @returns The array value, or undefined if property doesn't exist or is not an array
  #[wasm_bindgen(js_name = getIfArray)]
  pub fn get_if_array(&self, name: &str) -> Option<JsonArray> {
    self.inner.array_value(name).map(|a| JsonArray { inner: a })
  }

  /// Gets a property value as an array, throwing if not found or wrong type.
  /// @param name - The property name to look up
  /// @returns The array value
  /// @throws If the property doesn't exist or is not an array
  #[wasm_bindgen(js_name = getIfArrayOrThrow)]
  pub fn get_if_array_or_throw(
    &self,
    name: &str,
  ) -> Result<JsonArray, JsValue> {
    self.get_if_array(name)
      .ok_or_else(|| throw_error(&format!("Expected property '{}' to have an array value, but it was not found or has a different type", name)))
  }

  /// Gets a property value as an array, creating an empty array if the property doesn't exist.
  /// Returns undefined if the property exists but has a non-array value.
  /// @param name - The property name to get
  /// @returns The array value, or undefined if property has a non-array value
  #[wasm_bindgen(js_name = getIfArrayOrCreate)]
  pub fn get_if_array_or_create(&self, name: &str) -> Option<JsonArray> {
    self
      .inner
      .array_value_or_create(name)
      .map(|a| JsonArray { inner: a })
  }

  /// Gets a property value as an array, creating or replacing the value with an empty array if needed.
  /// Unlike getIfArrayOrCreate, this always returns an array by replacing non-array values.
  /// @param name - The property name to get
  /// @returns The array value (always succeeds)
  #[wasm_bindgen(js_name = getIfArrayOrForce)]
  pub fn get_if_array_or_force(&self, name: &str) -> JsonArray {
    JsonArray {
      inner: self.inner.array_value_or_set(name),
    }
  }

  /// Removes this object from its parent.
  /// After calling this method, the object is detached from the CST and can no longer be used.
  #[wasm_bindgen(js_name = remove)]
  pub fn remove(self) {
    self.inner.remove();
  }

  /// Returns all child nodes including whitespace and punctuation.
  /// @returns Array of all child nodes
  #[wasm_bindgen(js_name = children)]
  pub fn children(&self) -> Vec<Node> {
    self
      .inner
      .children()
      .into_iter()
      .map(|n| Node { inner: n })
      .collect()
  }

  /// Appends a new property to the object.
  /// @param key - The name of the property to add
  /// @param value - The value to set for the property
  /// @returns The newly created property
  #[wasm_bindgen(js_name = append)]
  pub fn append(
    &self,
    key: &str,
    value: JsValue,
  ) -> Result<ObjectProp, JsValue> {
    let cst_input = js_value_to_cst_input(&value)?;
    let prop = self.inner.append(key, cst_input);
    Ok(ObjectProp { inner: prop })
  }

  /// Inserts a new property at the specified index.
  /// @param index - The position to insert the property at
  /// @param key - The name of the property to add
  /// @param value - The value to set for the property
  /// @returns The newly created property
  #[wasm_bindgen(js_name = insert)]
  pub fn insert(
    &self,
    index: usize,
    key: &str,
    value: JsValue,
  ) -> Result<ObjectProp, JsValue> {
    let cst_input = js_value_to_cst_input(&value)?;
    let prop = self.inner.insert(index, key, cst_input);
    Ok(ObjectProp { inner: prop })
  }

  fn sort<'a>(
    &'a self,
    options: &'a JsValue,
    within_groups: bool,
    callback_error: &'a RefCell<Option<JsValue>>,
  ) -> cst::PropertySort<'a> {
    let mut sort = self.inner.sort_properties();
    match sort_option(options, "pinCommentHeaders") {
      Some(rule) if rule.is_function() => {
        sort = sort.pin_comment_headers_with(move |prop, comments| {
          if callback_error.borrow().is_some() {
            return 0;
          }
          let element = JsValue::from(ObjectProp {
            inner: prop.clone(),
          });
          match pinned_comment_count(&rule, &element, comments) {
            Ok(count) => count,
            Err(err) => {
              *callback_error.borrow_mut() = Some(err);
              0
            }
          }
        })
      }
      Some(rule) if rule.is_truthy() => sort = sort.pin_comment_headers(),
      _ => {}
    }
    if within_groups {
      sort = sort.within_groups();
    }
    sort
  }

  /// Sorts the properties of the object.
  ///
  /// What was written with a property travels with it: the comments and blank lines above it, and
  /// a comment written after it on the same line. Commas are moved to suit the new order.
  ///
  /// The sort is stable, so properties that compare equal keep the order they were written in.
  /// If the comparator or `pinCommentHeaders` callback throws, the object is left as it was and
  /// the error is rethrown.
  /// @param compare - Compares two properties, like the callback `Array.prototype.sort` takes.
  /// Properties are sorted by name when it is omitted.
  #[wasm_bindgen(js_name = sortProperties)]
  pub fn sort_properties(
    &self,
    compare: Option<PropertyComparator>,
    options: Option<PropertySortOptions>,
  ) -> Result<(), JsValue> {
    let options = options.map(JsValue::from).unwrap_or(JsValue::UNDEFINED);
    let options = &options;
    if let Some(compare) = &compare
      && !JsValue::from(compare).is_function()
    {
      return Err(throw_error(
        "Expected a comparator function; pass sort options as the second argument",
      ));
    }
    let within_groups = sorts_within_groups(options);
    let callback_error: RefCell<Option<JsValue>> = RefCell::new(None);
    let Some(compare) = compare else {
      self
        .sort(options, within_groups, &callback_error)
        .by_key(|prop| {
          if callback_error.borrow().is_some() {
            None
          } else {
            Some(prop.decoded_name())
          }
        });
      if let Some(err) = callback_error.into_inner() {
        return Err(err);
      }
      return Ok(());
    };
    let before_children = self.inner.children();
    let props = self.inner.properties();
    let before_child_indexes =
      props.iter().map(|p| p.child_index()).collect::<Vec<_>>();
    let starts_group = within_groups.then(|| {
      props
        .iter()
        .map(|p| p.has_blank_line_before())
        .collect::<Vec<_>>()
    });
    let values = props
      .iter()
      .map(|prop| {
        JsValue::from(ObjectProp {
          inner: prop.clone(),
        })
      })
      .collect::<Vec<_>>();
    let order = sort_positions(
      compare.unchecked_ref(),
      &values,
      starts_group.as_deref(),
    )?;
    // leave the object as the comparator left it if it mutated this object's children
    if !children_unchanged(&before_children, self.inner.children().len()) {
      return Ok(());
    }
    let ranks = ranks_by_child_index(&order, &before_child_indexes);
    self
      .sort(options, within_groups, &callback_error)
      .by_key(|prop| {
        if callback_error.borrow().is_some() {
          None
        } else {
          ranks.get(&prop.child_index()).copied()
        }
      });
    if let Some(err) = callback_error.into_inner() {
      return Err(err);
    }
    Ok(())
  }

  /// Configures whether trailing commas should be used in this object.
  /// When enabled, trailing commas are added for multiline formatting.
  /// @param enabled - Whether to enable trailing commas
  #[wasm_bindgen(js_name = setTrailingCommas)]
  pub fn set_trailing_commas(&self, enabled: bool) {
    use jsonc_parser::cst::TrailingCommaMode;
    let mode = if enabled {
      TrailingCommaMode::IfMultiline
    } else {
      TrailingCommaMode::Never
    };
    self.inner.set_trailing_commas(mode);
  }

  /// Ensures the object is formatted with each property on its own line.
  #[wasm_bindgen(js_name = ensureMultiline)]
  pub fn ensure_multiline(&self) {
    self.inner.ensure_multiline();
  }

  /// Replaces this object with a new value.
  /// @param replacement - The new value to replace this object with
  /// @returns The new node that replaced this one, or undefined if this node is detached
  #[wasm_bindgen(js_name = replaceWith)]
  pub fn replace_with(
    &self,
    replacement: JsValue,
  ) -> Result<Option<Node>, JsValue> {
    let cst_input = js_value_to_cst_input(&replacement)?;
    Ok(
      self
        .inner
        .clone()
        .replace_with(cst_input)
        .map(|n| Node { inner: n }),
    )
  }

  /// Returns the object exactly as it was written, trivia and all.
  /// @returns The JSONC text of this object
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    self.inner.to_string()
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the root node of the document.
  /// @returns The root node, or undefined if detached
  #[wasm_bindgen(js_name = rootNode)]
  pub fn root_node(&self) -> Option<RootNode> {
    self.inner.root_node().map(|r| RootNode { inner: r })
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }

  /// Returns child nodes excluding whitespace, comments, and punctuation.
  /// @returns Array of significant child nodes
  #[wasm_bindgen(js_name = childrenExcludeTriviaAndTokens)]
  pub fn children_exclude_trivia_and_tokens(&self) -> Vec<Node> {
    self
      .inner
      .children_exclude_trivia_and_tokens()
      .into_iter()
      .map(|n| Node { inner: n })
      .collect()
  }

  /// Returns the child node at the specified index.
  /// @param index - The child index
  /// @returns The child node, or undefined if index is out of bounds
  #[wasm_bindgen(js_name = childAtIndex)]
  pub fn child_at_index(&self, index: usize) -> Option<Node> {
    self.inner.child_at_index(index).map(|n| Node { inner: n })
  }
}

/// Represents the name part of an object property in the CST.
/// Can be either a quoted string or an unquoted word literal (when allowLooseObjectPropertyNames is enabled).
#[wasm_bindgen]
#[derive(Clone)]
pub struct ObjectPropName {
  inner: cst::ObjectPropName,
}

#[wasm_bindgen]
impl ObjectPropName {
  /// Returns the decoded property name (unquoted and unescaped).
  /// @returns The decoded property name
  #[wasm_bindgen(js_name = decodedValue)]
  pub fn decoded_value(&self) -> Result<String, JsValue> {
    self.inner.decoded_value().map_err(|e| {
      throw_error(&format!("Failed to decode property name: {}", e))
    })
  }

  /// Returns the property name exactly as it was written.
  /// @returns The JSONC text of this property name
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    match &self.inner {
      cst::ObjectPropName::String(s) => s.to_string(),
      cst::ObjectPropName::Word(w) => w.to_string(),
    }
  }

  /// Returns this property name as a StringLit if it is quoted.
  /// @returns The StringLit, or undefined if this property name is unquoted
  #[wasm_bindgen(js_name = asStringLit)]
  pub fn as_string_lit(&self) -> Option<StringLit> {
    self.inner.as_string_lit().map(|s| StringLit { inner: s })
  }

  /// Returns this property name as a StringLit, throwing if it is unquoted.
  /// @returns The StringLit
  /// @throws If this property name is not a string literal
  #[wasm_bindgen(js_name = asStringLitOrThrow)]
  pub fn as_string_lit_or_throw(&self) -> Result<StringLit, JsValue> {
    self.as_string_lit().ok_or_else(|| {
      throw_error(
        "Expected a string literal property name, but found a word literal",
      )
    })
  }

  /// Returns this property name as a WordLit if it is unquoted.
  /// @returns The WordLit, or undefined if this property name is quoted
  #[wasm_bindgen(js_name = asWordLit)]
  pub fn as_word_lit(&self) -> Option<WordLit> {
    self.inner.as_word_lit().map(|w| WordLit { inner: w })
  }

  /// Returns this property name as a WordLit, throwing if it is quoted.
  /// @returns The WordLit
  /// @throws If this property name is not a word literal
  #[wasm_bindgen(js_name = asWordLitOrThrow)]
  pub fn as_word_lit_or_throw(&self) -> Result<WordLit, JsValue> {
    self.as_word_lit().ok_or_else(|| {
      throw_error(
        "Expected a word literal property name, but found a string literal",
      )
    })
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns the root node of the document.
  /// @returns The root node, or undefined if detached
  #[wasm_bindgen(js_name = rootNode)]
  pub fn root_node(&self) -> Option<RootNode> {
    self.inner.root_node().map(|r| RootNode { inner: r })
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }
}

/// Represents an object property (key-value pair) in the CST.
/// Provides methods for accessing and manipulating both the property name and its value.
#[wasm_bindgen]
#[derive(Clone)]
pub struct ObjectProp {
  inner: cst::CstObjectProp,
}

#[wasm_bindgen]
impl ObjectProp {
  /// Returns the property name.
  /// @returns The property name, or undefined if malformed
  #[wasm_bindgen(js_name = name)]
  pub fn name(&self) -> Option<ObjectPropName> {
    self.inner.name().map(|n| ObjectPropName { inner: n })
  }

  /// Returns the property name, throwing if malformed.
  /// @returns The property name
  /// @throws If the property name is malformed
  #[wasm_bindgen(js_name = nameOrThrow)]
  pub fn name_or_throw(&self) -> Result<ObjectPropName, JsValue> {
    self
      .name()
      .ok_or_else(|| throw_error("Expected a property name, but found none"))
  }

  /// Returns whether a blank line separates this from whatever was written before it.
  /// @returns true if a blank line precedes it
  #[wasm_bindgen(js_name = hasBlankLineBefore)]
  pub fn has_blank_line_before(&self) -> bool {
    self.inner.has_blank_line_before()
  }

  /// Returns the property exactly as it was written, trivia and all.
  /// @returns The JSONC text of this property
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    self.inner.to_string()
  }

  /// Returns the property name with any escapes in it resolved.
  /// This is the name to sort or look a property up by.
  /// @returns The decoded name, or undefined if the name is malformed or cannot be decoded
  #[wasm_bindgen(js_name = decodedName)]
  pub fn decoded_name(&self) -> Option<String> {
    self.inner.decoded_name()
  }

  /// Returns the property value.
  /// @returns The property value, or undefined if malformed
  #[wasm_bindgen(js_name = value)]
  pub fn value(&self) -> Option<Node> {
    self.inner.value().map(|v| Node { inner: v })
  }

  /// Returns the property value, throwing if malformed.
  /// @returns The property value
  /// @throws If the property value is malformed
  #[wasm_bindgen(js_name = valueOrThrow)]
  pub fn value_or_throw(&self) -> Result<Node, JsValue> {
    self
      .value()
      .ok_or_else(|| throw_error("Expected a property value, but found none"))
  }

  /// Returns the property value if it's an object.
  /// @returns The object value, or undefined if not an object
  #[wasm_bindgen(js_name = valueIfObject)]
  pub fn value_if_object(&self) -> Option<JsonObject> {
    self.inner.object_value().map(|o| JsonObject { inner: o })
  }

  /// Returns the property value as an object, throwing if not an object.
  /// @returns The object value
  /// @throws If the property value is not an object
  #[wasm_bindgen(js_name = valueIfObjectOrThrow)]
  pub fn value_if_object_or_throw(&self) -> Result<JsonObject, JsValue> {
    self.value_if_object()
      .ok_or_else(|| throw_error("Expected property to have an object value, but it has a different type"))
  }

  /// Gets the property value as an object, replacing the value with an empty object if needed.
  /// Always returns an object by replacing non-object values.
  /// @returns The object value (always succeeds)
  #[wasm_bindgen(js_name = valueIfObjectOrForce)]
  pub fn value_if_object_or_force(&self) -> JsonObject {
    JsonObject {
      inner: self.inner.object_value_or_set(),
    }
  }

  /// Returns the property value if it's an array.
  /// @returns The array value, or undefined if not an array
  #[wasm_bindgen(js_name = valueIfArray)]
  pub fn value_if_array(&self) -> Option<JsonArray> {
    self.inner.array_value().map(|a| JsonArray { inner: a })
  }

  /// Returns the property value as an array, throwing if not an array.
  /// @returns The array value
  /// @throws If the property value is not an array
  #[wasm_bindgen(js_name = valueIfArrayOrThrow)]
  pub fn value_if_array_or_throw(&self) -> Result<JsonArray, JsValue> {
    self.value_if_array().ok_or_else(|| {
      throw_error(
        "Expected property to have an array value, but it has a different type",
      )
    })
  }

  /// Gets the property value as an array, replacing the value with an empty array if needed.
  /// Always returns an array by replacing non-array values.
  /// @returns The array value (always succeeds)
  #[wasm_bindgen(js_name = valueIfArrayOrForce)]
  pub fn value_if_array_or_force(&self) -> JsonArray {
    JsonArray {
      inner: self.inner.array_value_or_set(),
    }
  }

  /// Removes this property from its parent object.
  /// After calling this method, the property is detached from the CST and can no longer be used.
  #[wasm_bindgen(js_name = remove)]
  pub fn remove(self) {
    self.inner.remove();
  }

  /// Returns the index of this property within its parent object.
  /// @returns The property index
  #[wasm_bindgen(js_name = propertyIndex)]
  pub fn property_index(&self) -> usize {
    self.inner.property_index()
  }

  /// Sets the value of this property.
  /// @param value - The new value to set
  #[wasm_bindgen(js_name = setValue)]
  pub fn set_value(&self, value: JsValue) -> Result<(), JsValue> {
    let cst_input = js_value_to_cst_input(&value)?;
    self.inner.set_value(cst_input);
    Ok(())
  }

  /// Replaces this property with a new property.
  /// This allows changing both the property name and its value.
  /// @param key - The new property name
  /// @param replacement - The new value for the property
  /// @returns The new node that replaced this property, or undefined if this node is detached
  #[wasm_bindgen(js_name = replaceWith)]
  pub fn replace_with(
    &self,
    key: &str,
    replacement: JsValue,
  ) -> Result<Option<Node>, JsValue> {
    let cst_input = js_value_to_cst_input(&replacement)?;
    Ok(
      self
        .inner
        .clone()
        .replace_with(key, cst_input)
        .map(|n| Node { inner: n }),
    )
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the previous property in the same object.
  /// @returns The previous property, or undefined if this is the first property
  #[wasm_bindgen(js_name = previousProperty)]
  pub fn previous_property(&self) -> Option<ObjectProp> {
    self
      .inner
      .previous_property()
      .map(|p| ObjectProp { inner: p })
  }

  /// Returns the next property in the same object.
  /// @returns The next property, or undefined if this is the last property
  #[wasm_bindgen(js_name = nextProperty)]
  pub fn next_property(&self) -> Option<ObjectProp> {
    self.inner.next_property().map(|p| ObjectProp { inner: p })
  }

  /// Returns the root node of the document.
  /// @returns The root node, or undefined if detached
  #[wasm_bindgen(js_name = rootNode)]
  pub fn root_node(&self) -> Option<RootNode> {
    self.inner.root_node().map(|r| RootNode { inner: r })
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }

  /// Returns all child nodes including whitespace and punctuation.
  /// @returns Array of all child nodes
  #[wasm_bindgen(js_name = children)]
  pub fn children(&self) -> Vec<Node> {
    self
      .inner
      .children()
      .into_iter()
      .map(|n| Node { inner: n })
      .collect()
  }

  /// Returns child nodes excluding whitespace, comments, and punctuation.
  /// @returns Array of significant child nodes
  #[wasm_bindgen(js_name = childrenExcludeTriviaAndTokens)]
  pub fn children_exclude_trivia_and_tokens(&self) -> Vec<Node> {
    self
      .inner
      .children_exclude_trivia_and_tokens()
      .into_iter()
      .map(|n| Node { inner: n })
      .collect()
  }

  /// Returns the child node at the specified index.
  /// @param index - The child index
  /// @returns The child node, or undefined if index is out of bounds
  #[wasm_bindgen(js_name = childAtIndex)]
  pub fn child_at_index(&self, index: usize) -> Option<Node> {
    self.inner.child_at_index(index).map(|n| Node { inner: n })
  }
}

/// Represents a JSON array node in the CST.
/// Provides methods for manipulating array elements.
#[wasm_bindgen]
#[derive(Clone)]
pub struct JsonArray {
  inner: cst::CstArray,
}

#[wasm_bindgen]
impl JsonArray {
  /// Returns all element nodes in the array.
  /// @returns Array of element nodes
  #[wasm_bindgen(js_name = elements)]
  pub fn elements(&self) -> Vec<Node> {
    self
      .inner
      .elements()
      .into_iter()
      .map(|e| Node { inner: e })
      .collect()
  }

  /// Removes this array from its parent.
  /// After calling this method, the array is detached from the CST and can no longer be used.
  #[wasm_bindgen(js_name = remove)]
  pub fn remove(self) {
    self.inner.remove();
  }

  /// Ensures the array is formatted with each element on its own line.
  #[wasm_bindgen(js_name = ensureMultiline)]
  pub fn ensure_multiline(&self) {
    self.inner.ensure_multiline();
  }

  /// Returns all child nodes including whitespace and punctuation.
  /// @returns Array of all child nodes
  #[wasm_bindgen(js_name = children)]
  pub fn children(&self) -> Vec<Node> {
    self
      .inner
      .children()
      .into_iter()
      .map(|n| Node { inner: n })
      .collect()
  }

  /// Appends a new element to the end of the array.
  /// @param value - The value to append
  /// @returns The newly created element node
  #[wasm_bindgen(js_name = append)]
  pub fn append(&self, value: JsValue) -> Result<Node, JsValue> {
    let cst_input = js_value_to_cst_input(&value)?;
    let node = self.inner.append(cst_input);
    Ok(Node { inner: node })
  }

  /// Inserts a new element at the specified index.
  /// @param index - The position to insert at
  /// @param value - The value to insert
  /// @returns The newly created element node
  #[wasm_bindgen(js_name = insert)]
  pub fn insert(&self, index: usize, value: JsValue) -> Result<Node, JsValue> {
    let cst_input = js_value_to_cst_input(&value)?;
    let node = self.inner.insert(index, cst_input);
    Ok(Node { inner: node })
  }

  fn sort<'a>(
    &'a self,
    options: &'a JsValue,
    within_groups: bool,
    callback_error: &'a RefCell<Option<JsValue>>,
  ) -> cst::ElementSort<'a> {
    let mut sort = self.inner.sort_elements();
    match sort_option(options, "pinCommentHeaders") {
      Some(rule) if rule.is_function() => {
        sort = sort.pin_comment_headers_with(move |element, comments| {
          if callback_error.borrow().is_some() {
            return 0;
          }
          let element = JsValue::from(Node {
            inner: element.clone(),
          });
          match pinned_comment_count(&rule, &element, comments) {
            Ok(count) => count,
            Err(err) => {
              *callback_error.borrow_mut() = Some(err);
              0
            }
          }
        })
      }
      Some(rule) if rule.is_truthy() => sort = sort.pin_comment_headers(),
      _ => {}
    }
    if within_groups {
      sort = sort.within_groups();
    }
    sort
  }

  /// Sorts the elements of the array.
  ///
  /// What was written with an element travels with it: the comments and blank lines above it, and
  /// a comment written after it on the same line. Commas are moved to suit the new order.
  ///
  /// The sort is stable, so elements that compare equal keep the order they were written in.
  /// If the comparator or `pinCommentHeaders` callback throws, the array is left as it was and
  /// the error is rethrown.
  /// @param compare - Compares two elements, like the callback `Array.prototype.sort` takes.
  /// Elements are sorted by their text when it is omitted.
  #[wasm_bindgen(js_name = sortElements)]
  pub fn sort_elements(
    &self,
    compare: Option<ElementComparator>,
    options: Option<ElementSortOptions>,
  ) -> Result<(), JsValue> {
    let options = options.map(JsValue::from).unwrap_or(JsValue::UNDEFINED);
    let options = &options;
    if let Some(compare) = &compare
      && !JsValue::from(compare).is_function()
    {
      return Err(throw_error(
        "Expected a comparator function; pass sort options as the second argument",
      ));
    }
    let within_groups = sorts_within_groups(options);
    let callback_error: RefCell<Option<JsValue>> = RefCell::new(None);
    let Some(compare) = compare else {
      self
        .sort(options, within_groups, &callback_error)
        .by_key(|element| {
          if callback_error.borrow().is_some() {
            None
          } else {
            Some(element.to_string())
          }
        });
      if let Some(err) = callback_error.into_inner() {
        return Err(err);
      }
      return Ok(());
    };
    let before_children = self.inner.children();
    let elements = self.inner.elements();
    let before_child_indexes = elements
      .iter()
      .map(|element| element.child_index())
      .collect::<Vec<_>>();
    let starts_group = within_groups.then(|| {
      elements
        .iter()
        .map(|element| element.has_blank_line_before())
        .collect::<Vec<_>>()
    });
    let values = elements
      .iter()
      .map(|element| {
        JsValue::from(Node {
          inner: element.clone(),
        })
      })
      .collect::<Vec<_>>();
    let order = sort_positions(
      compare.unchecked_ref(),
      &values,
      starts_group.as_deref(),
    )?;
    // leave the array as the comparator left it if it mutated this array's children
    if !children_unchanged(&before_children, self.inner.children().len()) {
      return Ok(());
    }
    let ranks = ranks_by_child_index(&order, &before_child_indexes);
    self
      .sort(options, within_groups, &callback_error)
      .by_key(|element| {
        if callback_error.borrow().is_some() {
          None
        } else {
          ranks.get(&element.child_index()).copied()
        }
      });
    if let Some(err) = callback_error.into_inner() {
      return Err(err);
    }
    Ok(())
  }

  /// Configures whether trailing commas should be used in this array.
  /// When enabled, trailing commas are added for multiline formatting.
  /// @param enabled - Whether to enable trailing commas
  #[wasm_bindgen(js_name = setTrailingCommas)]
  pub fn set_trailing_commas(&self, enabled: bool) {
    use jsonc_parser::cst::TrailingCommaMode;
    let mode = if enabled {
      TrailingCommaMode::IfMultiline
    } else {
      TrailingCommaMode::Never
    };
    self.inner.set_trailing_commas(mode);
  }

  /// Replaces this array with a new value.
  /// @param value - The new value to replace this array with
  /// @returns The new node that replaced this one, or undefined if this node is detached
  #[wasm_bindgen(js_name = replaceWith)]
  pub fn replace_with(&self, value: JsValue) -> Result<Option<Node>, JsValue> {
    let cst_input = js_value_to_cst_input(&value)?;
    Ok(
      self
        .inner
        .clone()
        .replace_with(cst_input)
        .map(|n| Node { inner: n }),
    )
  }

  /// Returns the array exactly as it was written, trivia and all.
  /// @returns The JSONC text of this array
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    self.inner.to_string()
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the root node of the document.
  /// @returns The root node, or undefined if detached
  #[wasm_bindgen(js_name = rootNode)]
  pub fn root_node(&self) -> Option<RootNode> {
    self.inner.root_node().map(|r| RootNode { inner: r })
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }

  /// Returns child nodes excluding whitespace, comments, and punctuation.
  /// @returns Array of significant child nodes
  #[wasm_bindgen(js_name = childrenExcludeTriviaAndTokens)]
  pub fn children_exclude_trivia_and_tokens(&self) -> Vec<Node> {
    self
      .inner
      .children_exclude_trivia_and_tokens()
      .into_iter()
      .map(|n| Node { inner: n })
      .collect()
  }

  /// Returns the child node at the specified index.
  /// @param index - The child index
  /// @returns The child node, or undefined if index is out of bounds
  #[wasm_bindgen(js_name = childAtIndex)]
  pub fn child_at_index(&self, index: usize) -> Option<Node> {
    self.inner.child_at_index(index).map(|n| Node { inner: n })
  }
}

/// Represents a string literal node in the CST.
/// Provides methods for manipulating string values and their formatting.
#[wasm_bindgen]
#[derive(Clone)]
pub struct StringLit {
  inner: cst::CstStringLit,
}

#[wasm_bindgen]
impl StringLit {
  /// Returns the decoded string value (without quotes and with escape sequences processed).
  /// @returns The decoded string value
  #[wasm_bindgen(js_name = decodedValue)]
  pub fn decoded_value(&self) -> Result<String, JsValue> {
    self
      .inner
      .decoded_value()
      .map_err(|e| throw_error(&format!("Failed to decode string: {}", e)))
  }

  /// Returns the raw string value including quotes and escape sequences.
  /// @returns The raw string representation
  #[wasm_bindgen(js_name = rawValue)]
  pub fn raw_value(&self) -> String {
    self.inner.raw_value().to_string()
  }

  /// Sets the raw string value (should include quotes).
  /// @param value - The new raw string value
  #[wasm_bindgen(js_name = setRawValue)]
  pub fn set_raw_value(&self, value: String) {
    self.inner.set_raw_value(value);
  }

  /// Replaces this string literal with a new value.
  /// @param replacement - The new value to replace this string with
  /// @returns The new node that replaced this one, or undefined if this node is detached
  #[wasm_bindgen(js_name = replaceWith)]
  pub fn replace_with(
    &self,
    replacement: JsValue,
  ) -> Result<Option<Node>, JsValue> {
    let cst_input = js_value_to_cst_input(&replacement)?;
    Ok(
      self
        .inner
        .clone()
        .replace_with(cst_input)
        .map(|n| Node { inner: n }),
    )
  }

  /// Returns the string literal exactly as it was written.
  /// @returns The raw JSONC text of this string literal
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    self.inner.to_string()
  }

  /// Removes this string literal from its parent.
  /// After calling this method, the node is detached from the CST and can no longer be used.
  #[wasm_bindgen(js_name = remove)]
  pub fn remove(self) {
    self.inner.remove();
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the root node of the document.
  /// @returns The root node, or undefined if detached
  #[wasm_bindgen(js_name = rootNode)]
  pub fn root_node(&self) -> Option<RootNode> {
    self.inner.root_node().map(|r| RootNode { inner: r })
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }
}

/// Represents a number literal node in the CST.
/// Provides methods for manipulating number values.
#[wasm_bindgen]
#[derive(Clone)]
pub struct NumberLit {
  inner: cst::CstNumberLit,
}

#[wasm_bindgen]
impl NumberLit {
  /// Returns the raw string representation of the number.
  /// Returns a string to preserve the exact formatting (e.g., "1.0" vs "1", "1e10" vs "10000000000").
  /// @returns The number as a string
  #[wasm_bindgen(js_name = value)]
  pub fn value(&self) -> String {
    self.inner.to_string()
  }

  /// Sets the raw number value.
  /// The value should be a valid JSON number string (e.g., "42", "3.14", "1e10").
  /// @param value - The raw number string to set
  #[wasm_bindgen(js_name = setRawValue)]
  pub fn set_raw_value(&self, value: String) {
    self.inner.set_raw_value(value);
  }

  /// Replaces this number literal with a new value.
  /// @param replacement - The new value to replace this number with
  /// @returns The new node that replaced this one, or undefined if this node is detached
  #[wasm_bindgen(js_name = replaceWith)]
  pub fn replace_with(
    &self,
    replacement: JsValue,
  ) -> Result<Option<Node>, JsValue> {
    let cst_input = js_value_to_cst_input(&replacement)?;
    Ok(
      self
        .inner
        .clone()
        .replace_with(cst_input)
        .map(|n| Node { inner: n }),
    )
  }

  /// Returns the number literal exactly as it was written.
  /// @returns The raw JSONC text of this number literal
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    self.inner.to_string()
  }

  /// Removes this node from its parent.
  /// After calling this method, the node is detached from the CST and can no longer be used.
  #[wasm_bindgen(js_name = remove)]
  pub fn remove(self) {
    self.inner.remove();
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the root node of the document.
  /// @returns The root node, or undefined if detached
  #[wasm_bindgen(js_name = rootNode)]
  pub fn root_node(&self) -> Option<RootNode> {
    self.inner.root_node().map(|r| RootNode { inner: r })
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }
}

/// Represents a boolean literal node in the CST.
/// Provides methods for manipulating boolean values.
#[wasm_bindgen]
#[derive(Clone)]
pub struct BooleanLit {
  inner: cst::CstBooleanLit,
}

#[wasm_bindgen]
impl BooleanLit {
  /// Returns the boolean value (true or false).
  /// @returns The boolean value
  #[wasm_bindgen(js_name = value)]
  pub fn value(&self) -> bool {
    self.inner.value()
  }

  /// Sets the boolean value.
  /// @param value - The new boolean value (true or false)
  #[wasm_bindgen(js_name = setValue)]
  pub fn set_value(&self, value: bool) {
    self.inner.set_value(value);
  }

  /// Replaces this boolean literal with a new value.
  /// @param replacement - The new value to replace this boolean with
  /// @returns The new node that replaced this one, or undefined if this node is detached
  #[wasm_bindgen(js_name = replaceWith)]
  pub fn replace_with(
    &self,
    replacement: JsValue,
  ) -> Result<Option<Node>, JsValue> {
    let cst_input = js_value_to_cst_input(&replacement)?;
    Ok(
      self
        .inner
        .clone()
        .replace_with(cst_input)
        .map(|n| Node { inner: n }),
    )
  }

  /// Returns the boolean literal as text ("true" or "false").
  /// @returns The JSONC text of this boolean literal
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    self.inner.to_string()
  }

  /// Removes this node from its parent.
  /// After calling this method, the node is detached from the CST and can no longer be used.
  #[wasm_bindgen(js_name = remove)]
  pub fn remove(self) {
    self.inner.remove();
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the root node of the document.
  /// @returns The root node, or undefined if detached
  #[wasm_bindgen(js_name = rootNode)]
  pub fn root_node(&self) -> Option<RootNode> {
    self.inner.root_node().map(|r| RootNode { inner: r })
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }
}

/// Represents a null keyword node in the CST.
#[wasm_bindgen]
#[derive(Clone)]
pub struct NullKeyword {
  inner: cst::CstNullKeyword,
}

#[wasm_bindgen]
impl NullKeyword {
  /// Replaces this null keyword with a new value.
  /// @param replacement - The new value to replace this null with
  /// @returns The new node that replaced this one, or undefined if this node is detached
  #[wasm_bindgen(js_name = replaceWith)]
  pub fn replace_with(
    &self,
    replacement: JsValue,
  ) -> Result<Option<Node>, JsValue> {
    let cst_input = js_value_to_cst_input(&replacement)?;
    Ok(
      self
        .inner
        .clone()
        .replace_with(cst_input)
        .map(|n| Node { inner: n }),
    )
  }

  /// Returns the null keyword as text ("null").
  /// @returns The JSONC text of this null keyword
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    self.inner.to_string()
  }

  /// Removes this node from its parent.
  /// After calling this method, the node is detached from the CST and can no longer be used.
  #[wasm_bindgen(js_name = remove)]
  pub fn remove(self) {
    self.inner.remove();
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the root node of the document.
  /// @returns The root node, or undefined if detached
  #[wasm_bindgen(js_name = rootNode)]
  pub fn root_node(&self) -> Option<RootNode> {
    self.inner.root_node().map(|r| RootNode { inner: r })
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }
}

/// Represents an unquoted word literal node in the CST.
/// Used for unquoted property names when `allowLooseObjectPropertyNames` is enabled.
#[wasm_bindgen]
#[derive(Clone)]
pub struct WordLit {
  inner: cst::CstWordLit,
}

#[wasm_bindgen]
impl WordLit {
  /// Returns the unquoted word value.
  /// @returns The word literal as a string
  #[wasm_bindgen(js_name = value)]
  pub fn value(&self) -> String {
    self.inner.to_string()
  }

  /// Sets the raw word value.
  /// The value should be a valid unquoted identifier (alphanumeric and underscores).
  /// @param value - The raw word string to set
  #[wasm_bindgen(js_name = setRawValue)]
  pub fn set_raw_value(&self, value: String) {
    self.inner.set_raw_value(value);
  }

  /// Replaces this word literal with a new value.
  /// @param replacement - The new value to replace this word with
  /// @returns The new node that replaced this one, or undefined if this node is detached
  #[wasm_bindgen(js_name = replaceWith)]
  pub fn replace_with(
    &self,
    replacement: JsValue,
  ) -> Result<Option<Node>, JsValue> {
    let cst_input = js_value_to_cst_input(&replacement)?;
    Ok(
      self
        .inner
        .clone()
        .replace_with(cst_input)
        .map(|n| Node { inner: n }),
    )
  }

  /// Returns the word literal exactly as it was written.
  /// @returns The raw JSONC text of this word literal
  #[wasm_bindgen(js_name = toString)]
  pub fn to_string_output(&self) -> String {
    self.inner.to_string()
  }

  /// Removes this node from its parent.
  /// After calling this method, the node is detached from the CST and can no longer be used.
  #[wasm_bindgen(js_name = remove)]
  pub fn remove(self) {
    self.inner.remove();
  }

  /// Returns the parent node in the CST.
  /// @returns The parent node, or undefined if this is the root
  #[wasm_bindgen(js_name = parent)]
  pub fn parent(&self) -> Option<Node> {
    self.inner.parent().map(|p| Node {
      inner: JsoncCstNode::Container(p),
    })
  }

  /// Returns all ancestor nodes from parent to root.
  /// @returns Array of ancestor nodes
  #[wasm_bindgen(js_name = ancestors)]
  pub fn ancestors(&self) -> Vec<Node> {
    self
      .inner
      .ancestors()
      .map(|a| Node {
        inner: JsoncCstNode::Container(a),
      })
      .collect()
  }

  /// Returns the index of this node within its parent's children.
  /// @returns The child index
  #[wasm_bindgen(js_name = childIndex)]
  pub fn child_index(&self) -> usize {
    self.inner.child_index()
  }

  /// Returns the previous sibling node.
  /// @returns The previous sibling, or undefined if this is the first child
  #[wasm_bindgen(js_name = previousSibling)]
  pub fn previous_sibling(&self) -> Option<Node> {
    self.inner.previous_sibling().map(|s| Node { inner: s })
  }

  /// Returns all previous sibling nodes.
  /// @returns Array of previous siblings
  #[wasm_bindgen(js_name = previousSiblings)]
  pub fn previous_siblings(&self) -> Vec<Node> {
    self
      .inner
      .previous_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the next sibling node.
  /// @returns The next sibling, or undefined if this is the last child
  #[wasm_bindgen(js_name = nextSibling)]
  pub fn next_sibling(&self) -> Option<Node> {
    self.inner.next_sibling().map(|s| Node { inner: s })
  }

  /// Returns all next sibling nodes.
  /// @returns Array of next siblings
  #[wasm_bindgen(js_name = nextSiblings)]
  pub fn next_siblings(&self) -> Vec<Node> {
    self
      .inner
      .next_siblings()
      .map(|s| Node { inner: s })
      .collect()
  }

  /// Returns the root node of the document.
  /// @returns The root node, or undefined if detached
  #[wasm_bindgen(js_name = rootNode)]
  pub fn root_node(&self) -> Option<RootNode> {
    self.inner.root_node().map(|r| RootNode { inner: r })
  }

  /// Returns the indentation string used at this node's depth.
  /// @returns The indentation string, or undefined if not applicable
  #[wasm_bindgen(js_name = indentText)]
  pub fn indent_text(&self) -> Option<String> {
    self.inner.indent_text().map(|s| s.to_string())
  }

  /// Returns whether this node's container uses trailing commas.
  /// @returns true if trailing commas are used
  #[wasm_bindgen(js_name = usesTrailingCommas)]
  pub fn uses_trailing_commas(&self) -> bool {
    self.inner.uses_trailing_commas()
  }
}
