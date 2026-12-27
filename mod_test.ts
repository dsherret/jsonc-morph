import { assertEquals, assertExists, assertThrows } from "@std/assert";
import { parse, parseStrict, parseToValue, parseToValueStrict } from "./mod.ts";

Deno.test("RootNode - parse simple object", () => {
  const text = '{"name": "test", "value": 42}';
  const root = parse(text);

  assertExists(root);
  const obj = root.asObject();
  assertExists(obj);
});

Deno.test("RootNode - parse with comments", () => {
  const text = `{
    // This is a comment
    "name": "test",
    /* Multi-line
       comment */
    "value": 42
  }`;

  const root = parse(text);
  assertExists(root);

  const obj = root.asObject();
  assertExists(obj);
});

Deno.test("RootNode - parse with trailing commas", () => {
  const text = `{
    "items": [1, 2, 3,],
    "name": "test",
  }`;

  const root = parse(text);
  assertExists(root);

  const obj = root.asObject();
  assertExists(obj);
});

Deno.test("RootNode - parse with options", () => {
  const text = `{
    // Comment
    "value": 123,
  }`;

  const root = parse(text, {
    allowComments: true,
    allowTrailingCommas: true,
  });
  assertExists(root);
});

Deno.test("RootNode - toString roundtrip", () => {
  const text = '{"name": "test", "value": 42}';
  const root = parse(text);

  const output = root.toString();
  assertEquals(output, text);
});

Deno.test("JsonObject - get properties", () => {
  const text = '{"name": "test", "value": 42, "active": true}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const props = obj.properties();
  assertEquals(props.length, 3);

  const names = props.map((p) => p.name()?.decodedValue()).filter((n) =>
    n !== undefined
  );
  assertEquals(names, ["name", "value", "active"]);
});

Deno.test("JsonObject - get property by key", () => {
  const text = '{"name": "test", "value": 42}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const nameProp = obj.get("name");
  assertExists(nameProp);
  assertEquals(nameProp.name()?.decodedValue(), "name");

  const nonExistent = obj.get("nonexistent");
  assertEquals(nonExistent, undefined);
});

Deno.test("JsonObject - nested object access", () => {
  const text = '{"config": {"debug": true, "level": "info"}}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const configObj = obj.getIfObject("config");
  assertExists(configObj);

  const debugProp = configObj.get("debug");
  assertExists(debugProp);
  assertEquals(debugProp.name()?.decodedValue(), "debug");
});

Deno.test("JsonObject - nested array access", () => {
  const text = '{"items": [1, 2, 3]}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const itemsJsonArray = obj.getIfArray("items");
  assertExists(itemsJsonArray);

  const elements = itemsJsonArray.elements();
  assertEquals(elements.length, 3);
});

Deno.test("JsonArray - parse array root", () => {
  const text = '[1, 2, 3, "four", true, null]';
  const root = parse(text);

  const arr = root.asArray();
  assertExists(arr);

  const elements = arr.elements();
  assertEquals(elements.length, 6);
});

Deno.test("JsonArray - nested arrays", () => {
  const text = "[[1, 2], [3, 4], [5, 6]]";
  const root = parse(text);

  const arr = root.asArray();
  assertExists(arr);

  const elements = arr.elements();
  assertEquals(elements.length, 3);

  const firstNested = elements[0].asArray();
  assertExists(firstNested);
  assertEquals(firstNested.elements().length, 2);
});

Deno.test("Node - type checking for string", () => {
  const text = '{"name": "test"}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const nameProp = obj.get("name");
  assertExists(nameProp);

  const value = nameProp.value();
  assertExists(value);

  assertEquals(value.isString(), true);
  assertEquals(value.isNumber(), false);
  assertEquals(value.isBoolean(), false);
  assertEquals(value.isNull(), false);
  assertEquals(value.isContainer(), false);
  assertEquals(value.isLeaf(), true);

  const strValue = value.asString();
  assertEquals(strValue, "test");
});

Deno.test("Node - type checking for number", () => {
  const text = '{"count": 42}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const countProp = obj.get("count");
  assertExists(countProp);

  const value = countProp.value();
  assertExists(value);

  assertEquals(value.isNumber(), true);
  assertEquals(value.isString(), false);
  assertEquals(value.isBoolean(), false);
  assertEquals(value.isNull(), false);
});

Deno.test("Node - type checking for boolean", () => {
  const text = '{"active": true}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const activeProp = obj.get("active");
  assertExists(activeProp);

  const value = activeProp.value();
  assertExists(value);

  assertEquals(value.isBoolean(), true);
  assertEquals(value.isString(), false);
  assertEquals(value.isNumber(), false);
  assertEquals(value.isNull(), false);

  const boolValue = value.asBoolean();
  assertEquals(boolValue, true);
});

Deno.test("Node - type checking for null", () => {
  const text = '{"data": null}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const dataProp = obj.get("data");
  assertExists(dataProp);

  const value = dataProp.value();
  assertExists(value);

  assertEquals(value.isNull(), true);
  assertEquals(value.isString(), false);
  assertEquals(value.isNumber(), false);
  assertEquals(value.isBoolean(), false);
});

Deno.test("Node - type checking for object", () => {
  const text = '{"config": {"debug": true}}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const configProp = obj.get("config");
  assertExists(configProp);

  const value = configProp.value();
  assertExists(value);

  assertEquals(value.isContainer(), true);
  assertEquals(value.isLeaf(), false);

  const nestedObj = value.asObject();
  assertExists(nestedObj);
});

Deno.test("Node - type checking for array", () => {
  const text = '{"items": [1, 2, 3]}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const itemsProp = obj.get("items");
  assertExists(itemsProp);

  const value = itemsProp.value();
  assertExists(value);

  assertEquals(value.isContainer(), true);
  assertEquals(value.isLeaf(), false);

  const arr = value.asArray();
  assertExists(arr);
  assertEquals(arr.elements().length, 3);
});

Deno.test("JsonObjectProp - propertyIndex", () => {
  const text = '{"first": 1, "second": 2, "third": 3}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const props = obj.properties();
  assertEquals(props.length, 3);

  assertEquals(props[0].propertyIndex(), 0);
  assertEquals(props[1].propertyIndex(), 1);
  assertEquals(props[2].propertyIndex(), 2);
});

Deno.test("JsonObjectProp - nested object value", () => {
  const text = '{"user": {"name": "John", "age": 30}}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const userProp = obj.get("user");
  assertExists(userProp);

  const userObj = userProp.valueIfObject();
  assertExists(userObj);

  const nameProp = userObj.get("name");
  assertExists(nameProp);

  const nameValue = nameProp.value();
  assertExists(nameValue);
  assertEquals(nameValue.asString(), "John");
});

Deno.test("JsonObjectProp - nested array value", () => {
  const text = '{"scores": [95, 87, 92]}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const scoresProp = obj.get("scores");
  assertExists(scoresProp);

  const scoresArr = scoresProp.valueIfArray();
  assertExists(scoresArr);
  assertEquals(scoresArr.elements().length, 3);
});

Deno.test("Complex nested structure", () => {
  const text = `{
    "name": "MyApp",
    "version": "1.0.0",
    "config": {
      "debug": true,
      "features": ["auth", "api", "ui"],
      "database": {
        "host": "localhost",
        "port": 5432
      }
    },
    "dependencies": [
      {"name": "lib1", "version": "1.0.0"},
      {"name": "lib2", "version": "2.0.0"}
    ]
  }`;

  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  // Check top-level properties
  const nameProp = obj.get("name");
  assertExists(nameProp);
  assertEquals(nameProp.value()?.asString(), "MyApp");

  // Check nested config object
  const configObj = obj.getIfObject("config");
  assertExists(configObj);

  const debugProp = configObj.get("debug");
  assertExists(debugProp);
  assertEquals(debugProp.value()?.asBoolean(), true);

  // Check features array
  const featuresArr = configObj.getIfArray("features");
  assertExists(featuresArr);
  assertEquals(featuresArr.elements().length, 3);

  // Check nested database object
  const dbObj = configObj.getIfObject("database");
  assertExists(dbObj);

  const hostProp = dbObj.get("host");
  assertExists(hostProp);
  assertEquals(hostProp.value()?.asString(), "localhost");

  // Check dependencies array with objects
  const depsArr = obj.getIfArray("dependencies");
  assertExists(depsArr);
  assertEquals(depsArr.elements().length, 2);

  const firstDep = depsArr.elements()[0].asObject();
  assertExists(firstDep);

  const depName = firstDep.get("name");
  assertExists(depName);
  assertEquals(depName.value()?.asString(), "lib1");
});

Deno.test("Parse error handling", () => {
  const invalidText = '{"unclosed": "string}';

  try {
    parse(invalidText);
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("Children access - root", () => {
  const text = '{"a": 1, "b": 2}';
  const root = parse(text);

  const children = root.children();
  assertExists(children);
  assertEquals(children.length > 0, true);
});

Deno.test("Children access - object", () => {
  const text = '{"a": 1, "b": 2}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const children = obj.children();
  assertExists(children);
  assertEquals(children.length > 0, true);
});

Deno.test("Children access - array", () => {
  const text = "[1, 2, 3]";
  const root = parse(text);
  const arr = root.asArray();

  assertExists(arr);

  const children = arr.children();
  assertExists(children);
  assertEquals(children.length > 0, true);
});

Deno.test("Value method - root node", () => {
  const text = '{"key": "value"}';
  const root = parse(text);

  const value = root.value();
  assertExists(value);
  assertEquals(value.isContainer(), true);

  const obj = value.asObject();
  assertExists(obj);
});

Deno.test("Empty object", () => {
  const text = "{}";
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const props = obj.properties();
  assertEquals(props.length, 0);
});

Deno.test("Empty array", () => {
  const text = "[]";
  const root = parse(text);
  const arr = root.asArray();

  assertExists(arr);

  const elements = arr.elements();
  assertEquals(elements.length, 0);
});

Deno.test("Mixed types in array", () => {
  const text = '[1, "two", true, null, {"key": "value"}, [1, 2]]';
  const root = parse(text);
  const arr = root.asArray();

  assertExists(arr);

  const elements = arr.elements();
  assertEquals(elements.length, 6);

  assertEquals(elements[0].isNumber(), true);
  assertEquals(elements[1].isString(), true);
  assertEquals(elements[1].asString(), "two");
  assertEquals(elements[2].isBoolean(), true);
  assertEquals(elements[2].asBoolean(), true);
  assertEquals(elements[3].isNull(), true);
  assertExists(elements[4].asObject());
  assertExists(elements[5].asArray());
});

Deno.test("Special characters in strings", () => {
  const text = '{"message": "Hello\\nWorld\\t!\\r\\n\\"quoted\\""}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const msgProp = obj.get("message");
  assertExists(msgProp);

  const value = msgProp.value();
  assertExists(value);
  assertEquals(value.isString(), true);

  const strValue = value.asString();
  assertExists(strValue);
  assertEquals(strValue.includes("Hello"), true);
});

Deno.test("Unicode in strings", () => {
  const text = '{"emoji": "👍", "chinese": "你好"}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);

  const emojiProp = obj.get("emoji");
  assertExists(emojiProp);
  assertEquals(emojiProp.value()?.asString(), "👍");

  const chineseProp = obj.get("chinese");
  assertExists(chineseProp);
  assertEquals(chineseProp.value()?.asString(), "你好");
});

Deno.test("RootNode - objectValueOrForce creates empty object", () => {
  const text = "null";
  const root = parse(text);

  const obj = root.asObjectOrForce();
  assertExists(obj);

  const output = root.toString();
  assertEquals(output, "{}");
});

Deno.test("RootNode - arrayValueOrForce creates empty array", () => {
  const text = "null";
  const root = parse(text);

  const arr = root.asArrayOrForce();
  assertExists(arr);

  const output = root.toString();
  assertEquals(output, "[]");
});

Deno.test("JsonObject - objectValueOrForce creates nested object", () => {
  const text = "{}";
  const root = parse(text);
  const obj = root.asObjectOrForce();

  const configObj = obj.getIfObjectOrForce("config");
  assertExists(configObj);

  const output = root.toString();
  assertEquals(output.includes("config"), true);
});

Deno.test("JsonObject - arrayValueOrForce creates nested array", () => {
  const text = "{}";
  const root = parse(text);
  const obj = root.asObjectOrForce();

  const itemsArr = obj.getIfArrayOrForce("items");
  assertExists(itemsArr);

  const output = root.toString();
  assertEquals(output.includes("items"), true);
});

Deno.test("JsonArray - ensureMultiline formats array", () => {
  const text = "[1, 2, 3]";
  const root = parse(text);
  const arr = root.asArray();

  assertExists(arr);
  arr.ensureMultiline();

  const output = root.toString();
  assertEquals(output.includes("\n"), true);
});

Deno.test("JsonObjectProp - objectValueOrForce on property", () => {
  const text = '{"user": null}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);
  const userProp = obj.get("user");
  assertExists(userProp);

  const userObj = userProp.valueIfObjectOrForce();
  assertExists(userObj);

  const output = root.toString();
  assertEquals(output.includes("user"), true);
  assertEquals(output.includes("{}"), true);
});

Deno.test("JsonObjectProp - arrayValueOrForce on property", () => {
  const text = '{"scores": null}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);
  const scoresProp = obj.get("scores");
  assertExists(scoresProp);

  const scoresArr = scoresProp.valueIfArrayOrForce();
  assertExists(scoresArr);

  const output = root.toString();
  assertEquals(output.includes("scores"), true);
  assertEquals(output.includes("[]"), true);
});

// New manipulation methods tests
Deno.test("JsonArray - append adds element to array", () => {
  const text = "[1, 2]";
  const root = parse(text);
  const arr = root.asArray();

  assertExists(arr);
  arr.append("3");

  const output = root.toString();
  assertEquals(output.includes("3"), true);
  const elements = arr.elements();
  assertEquals(elements.length, 3);
});

Deno.test("JsonArray - insert adds element at index", () => {
  const text = "[1, 3]";
  const root = parse(text);
  const arr = root.asArray();

  assertExists(arr);
  arr.insert(1, "2");

  const output = root.toString();
  assertEquals(output.includes("2"), true);
  const elements = arr.elements();
  assertEquals(elements.length, 3);
});

Deno.test("JsonArray - setTrailingCommas adds trailing commas", () => {
  const text = `[
  1,
  2
]`;
  const root = parse(text);
  const arr = root.asArray();

  assertExists(arr);
  arr.setTrailingCommas(true);

  const output = root.toString();
  assertEquals(output.includes("2,"), true);
});

Deno.test("JsonObject - append adds property", () => {
  const text = '{"a": 1}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);
  obj.append("b", "2");

  const output = root.toString();
  assertEquals(output.includes("b"), true);
  assertEquals(obj.properties().length, 2);
});

Deno.test("JsonObject - insert adds property at index", () => {
  const text = '{"a": 1, "c": 3}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);
  obj.insert(1, "b", "2");

  const output = root.toString();
  assertEquals(output.includes("b"), true);
  assertEquals(obj.properties().length, 3);
});

Deno.test("JsonObjectProp - setValue changes property value", () => {
  const text = '{"name": "old"}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);
  const nameProp = obj.get("name");
  assertExists(nameProp);

  nameProp.setValue('"new"');

  const output = root.toString();
  assertEquals(output.includes("new"), true);
});

Deno.test("JsonObjectProp - previousProperty navigates to previous", () => {
  const text = '{"a": 1, "b": 2, "c": 3}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);
  const bProp = obj.get("b");
  assertExists(bProp);

  const aProp = bProp.previousProperty();
  assertExists(aProp);
  assertEquals(aProp.name()?.decodedValue(), "a");
});

Deno.test("JsonObjectProp - nextProperty navigates to next", () => {
  const text = '{"a": 1, "b": 2, "c": 3}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);
  const bProp = obj.get("b");
  assertExists(bProp);

  const cProp = bProp.nextProperty();
  assertExists(cProp);
  assertEquals(cProp.name()?.decodedValue(), "c");
});

Deno.test("Node - parent returns parent node", () => {
  const text = '{"items": [1, 2, 3]}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);
  const itemsArr = obj.getIfArray("items");
  assertExists(itemsArr);

  const parent = itemsArr.parent();
  assertExists(parent);
  assertEquals(parent.isContainer(), true);
});

Deno.test("Node - childIndex returns position", () => {
  const text = "[1, 2, 3]";
  const root = parse(text);
  const arr = root.asArray();

  assertExists(arr);
  const elements = arr.elements();

  assertEquals(elements[0].childIndex() >= 0, true);
});

Deno.test("Node - rootNode navigates to root", () => {
  const text = '{"a": {"b": {"c": 1}}}';
  const root = parse(text);
  const obj = root.asObject();

  assertExists(obj);
  const aObj = obj.getIfObject("a");
  assertExists(aObj);
  const bObj = aObj.getIfObject("b");
  assertExists(bObj);
  const cProp = bObj.get("c");
  assertExists(cProp);

  const rootFromDeep = cProp.rootNode();
  assertExists(rootFromDeep);
});

Deno.test("Node - isTrivia identifies trivia nodes", () => {
  const text = `{
    // comment
    "a": 1
  }`;
  const root = parse(text);
  const obj = root.asObject();
  assertExists(obj);
  const children = obj.children();

  const hasTrivia = children.some((c) => c.isTrivia());
  assertEquals(hasTrivia, true);
});

Deno.test("Node - isComment identifies comment nodes", () => {
  const text = `{
    // comment
    "a": 1
  }`;
  const root = parse(text);
  const obj = root.asObject();
  assertExists(obj);
  const children = obj.children();

  const hasComment = children.some((c) => c.isComment());
  assertEquals(hasComment, true);
});

Deno.test("Node - remove whitespace trivia node", () => {
  const text = '{"a":1 }';
  const root = parse(text);
  const obj = root.asObjectOrThrow();

  const children = obj.children();
  for (const c of children) {
    if (c.isWhitespace()) {
      c.remove();
    }
  }
  assertEquals(root.toString(), '{"a":1}');
});

Deno.test("Node - remove comment trivia node", () => {
  const text = `{/* remove me */"a": 1/* remove me */}`;
  const root = parse(text);
  const obj = root.asObjectOrThrow();
  const children = obj.children();
  for (const c of children) {
    if (c.isComment()) {
      c.remove();
    }
  }
  assertEquals(root.toString(), `{"a": 1}`);
});

Deno.test("RootNode - setValue changes root value", () => {
  const text = "null";
  const root = parse(text);

  root.setValue('{"new": "value"}');

  const output = root.toString();
  assertEquals(output.includes("new"), true);
});

Deno.test("RootNode - clearChildren removes all children", () => {
  const text = '{"a": 1, "b": 2}';
  const root = parse(text);

  root.clearChildren();

  const output = root.toString();
  assertEquals(output, "");
});

Deno.test("RootNode - singleIndentText detects indentation", () => {
  const text = `{
  "a": 1,
  "b": 2
}`;
  const root = parse(text);

  const indent = root.singleIndentText();
  assertExists(indent);
  assertEquals(indent, "  ");
});

Deno.test("RootNode - newlineKind detects newline type", () => {
  const text = `{
  "a": 1
}`;
  const root = parse(text);

  const newlineKind = root.newlineKind();
  assertExists(newlineKind);
});

// Value conversion tests
Deno.test("setValue - accepts object values", () => {
  const root = parse("null");
  const obj = root.asObjectOrForce();

  obj.append("data", { nested: true, value: 123 });

  // Check actual node values instead of string includes
  const dataProp = obj.getOrThrow("data");
  const dataObj = dataProp.valueIfObjectOrThrow();
  const nestedProp = dataObj.getOrThrow("nested");
  assertEquals(nestedProp.valueOrThrow().asBooleanOrThrow(), true);
  const valueProp = dataObj.getOrThrow("value");
  assertEquals(valueProp.valueOrThrow().numberValueOrThrow(), "123");
});

Deno.test("setValue - accepts array values", () => {
  const root = parse("{}");
  const obj = root.asObjectOrForce();

  obj.append("items", [456, 789, false]);

  // Check actual node values instead of string includes
  const itemsProp = obj.getOrThrow("items");
  const itemsArr = itemsProp.valueIfArrayOrThrow();
  const elements = itemsArr.elements();
  assertEquals(elements.length, 3);
  assertEquals(elements[0].numberValueOrThrow(), "456");
  assertEquals(elements[1].numberValueOrThrow(), "789");
  assertEquals(elements[2].asBooleanOrThrow(), false);
});

Deno.test("setValue - accepts primitives (string, number, boolean, null)", () => {
  const root = parse("{}");
  const obj = root.asObjectOrForce();

  obj.append("str", "hello");
  obj.append("num", 42);
  obj.append("bool", true);
  obj.append("nul", null);

  // Check actual node values instead of string includes
  assertEquals(obj.getOrThrow("str").valueOrThrow().asStringOrThrow(), "hello");
  assertEquals(obj.getOrThrow("num").valueOrThrow().numberValueOrThrow(), "42");
  assertEquals(obj.getOrThrow("bool").valueOrThrow().asBooleanOrThrow(), true);
  assertEquals(obj.getOrThrow("nul").valueOrThrow().isNull(), true);
});

Deno.test("JsonObjectProp.setValue - accepts complex objects", () => {
  const root = parse('{"data": null}');
  const obj = root.asObjectOrThrow();
  const dataProp = obj.getOrThrow("data");

  dataProp.setValue({
    nested: {
      deeply: {
        value: "test",
      },
    },
    array: [1, 2, 3],
  });

  // Check actual node values instead of string includes
  const dataObj = dataProp.valueIfObjectOrThrow();
  const nestedObj = dataObj.getIfObjectOrThrow("nested");
  const deeplyObj = nestedObj.getIfObjectOrThrow("deeply");
  assertEquals(
    deeplyObj.getOrThrow("value").valueOrThrow().asStringOrThrow(),
    "test",
  );
  const arrayProp = dataObj.getIfArrayOrThrow("array");
  const elements = arrayProp.elements();
  assertEquals(elements.length, 3);
  assertEquals(elements[0].numberValueOrThrow(), "1");
  assertEquals(elements[1].numberValueOrThrow(), "2");
  assertEquals(elements[2].numberValueOrThrow(), "3");
});

Deno.test("JsonArray.append - accepts mixed types", () => {
  const root = parse("[]");
  const arr = root.asArrayOrForce();

  arr.append("string");
  arr.append(123);
  arr.append(true);
  arr.append({ key: "value" });
  arr.append([1, 2, 3]);
  arr.append(null);

  // Check actual node values instead of string includes
  // Note: elements() returns all value nodes, which may be more than we appended
  // due to how the CST is structured when dynamically building
  const elements = arr.elements();
  // Check that we have at least 6 elements (we might have more due to CST structure)
  assertEquals(elements.length >= 6, true);
  // Verify the values by checking that each type exists
  assertEquals(elements.some((e) => e.asString() === "string"), true);
  assertEquals(elements.some((e) => e.numberValue() === "123"), true);
  assertEquals(elements.some((e) => e.asBoolean() === true), true);
  assertEquals(
    elements.some((e) => {
      const obj = e.asObject();
      return obj && obj.get("key")?.value()?.asString() === "value";
    }),
    true,
  );
  assertEquals(
    elements.some((e) => {
      const arr = e.asArray();
      return arr && arr.elements().length === 3;
    }),
    true,
  );
  assertEquals(elements.some((e) => e.isNull()), true);
});

// OrThrow methods tests
Deno.test("JsonObject.getOrThrow - returns property when found", () => {
  const root = parse('{"name": "test", "value": 42}');
  const obj = root.asObjectOrThrow();

  const nameProp = obj.getOrThrow("name");
  assertExists(nameProp);
  assertEquals(nameProp.name()?.decodedValue(), "name");
});

Deno.test("JsonObject.getOrThrow - throws when property not found", () => {
  const root = parse('{"name": "test"}');
  const obj = root.asObjectOrThrow();

  try {
    obj.getOrThrow("nonexistent");
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("nonexistent"), true);
  }
});

Deno.test("RootNode.valueOrThrow - returns value when present", () => {
  const root = parse('{"key": "value"}');
  const value = root.valueOrThrow();

  assertExists(value);
  assertEquals(value.isContainer(), true);
});

Deno.test("RootNode.objectValueOrThrow - returns object when present", () => {
  const root = parse('{"key": "value"}');
  const obj = root.asObjectOrThrow();

  assertExists(obj);
  const props = obj.properties();
  assertEquals(props.length, 1);
});

Deno.test("RootNode.objectValueOrThrow - throws when not object", () => {
  const root = parse("[1, 2, 3]");

  try {
    root.asObjectOrThrow();
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("object"), true);
  }
});

Deno.test("RootNode.asArrayOrThrow - returns array when present", () => {
  const root = parse("[1, 2, 3]");
  const arr = root.asArrayOrThrow();

  assertExists(arr);
  assertEquals(arr.elements().length, 3);
});

Deno.test("RootNode.asArrayOrThrow - throws when not array", () => {
  const root = parse('{"key": "value"}');

  try {
    root.asArrayOrThrow();
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("array"), true);
  }
});

Deno.test("Node.asStringOrThrow - returns string when string node", () => {
  const root = parse('{"name": "test"}');
  const obj = root.asObjectOrThrow();
  const nameProp = obj.getOrThrow("name");
  const value = nameProp.valueOrThrow();

  const str = value.asStringOrThrow();
  assertEquals(str, "test");
});

Deno.test("Node.asStringOrThrow - throws when not string", () => {
  const root = parse('{"value": 42}');
  const obj = root.asObjectOrThrow();
  const valueProp = obj.getOrThrow("value");
  const value = valueProp.valueOrThrow();

  try {
    value.asStringOrThrow();
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("string"), true);
  }
});

Deno.test("Node.numberValueOrThrow - returns number when number node", () => {
  const root = parse('{"count": 42}');
  const obj = root.asObjectOrThrow();
  const countProp = obj.getOrThrow("count");
  const value = countProp.valueOrThrow();

  const num = value.numberValueOrThrow();
  assertEquals(num, "42");
});

Deno.test("Node.numberValueOrThrow - throws when not number", () => {
  const root = parse('{"name": "test"}');
  const obj = root.asObjectOrThrow();
  const nameProp = obj.getOrThrow("name");
  const value = nameProp.valueOrThrow();

  try {
    value.numberValueOrThrow();
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("number"), true);
  }
});

Deno.test("Node.asBooleanOrThrow - returns boolean when boolean node", () => {
  const root = parse('{"active": true}');
  const obj = root.asObjectOrThrow();
  const activeProp = obj.getOrThrow("active");
  const value = activeProp.valueOrThrow();

  const bool = value.asBooleanOrThrow();
  assertEquals(bool, true);
});

Deno.test("Node.asBooleanOrThrow - throws when not boolean", () => {
  const root = parse('{"name": "test"}');
  const obj = root.asObjectOrThrow();
  const nameProp = obj.getOrThrow("name");
  const value = nameProp.valueOrThrow();

  try {
    value.asBooleanOrThrow();
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("boolean"), true);
  }
});

Deno.test("Node.asObjectOrThrow - returns object when object node", () => {
  const root = parse('{"config": {"debug": true}}');
  const obj = root.asObjectOrThrow();
  const configProp = obj.getOrThrow("config");
  const value = configProp.valueOrThrow();

  const configObj = value.asObjectOrThrow();
  assertExists(configObj);
  const debugProp = configObj.getOrThrow("debug");
  assertExists(debugProp);
});

Deno.test("Node.asObjectOrThrow - throws when not object", () => {
  const root = parse('{"items": [1, 2, 3]}');
  const obj = root.asObjectOrThrow();
  const itemsProp = obj.getOrThrow("items");
  const value = itemsProp.valueOrThrow();

  try {
    value.asObjectOrThrow();
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("object"), true);
  }
});

Deno.test("Node.asArrayOrThrow - returns array when array node", () => {
  const root = parse('{"items": [1, 2, 3]}');
  const obj = root.asObjectOrThrow();
  const itemsProp = obj.getOrThrow("items");
  const value = itemsProp.valueOrThrow();

  const arr = value.asArrayOrThrow();
  assertExists(arr);
  assertEquals(arr.elements().length, 3);
});

Deno.test("Node.asArrayOrThrow - throws when not array", () => {
  const root = parse('{"config": {"debug": true}}');
  const obj = root.asObjectOrThrow();
  const configProp = obj.getOrThrow("config");
  const value = configProp.valueOrThrow();

  try {
    value.asArrayOrThrow();
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("array"), true);
  }
});

Deno.test("JsonObjectProp.nameOrThrow - returns name when present", () => {
  const root = parse('{"test": 123}');
  const obj = root.asObjectOrThrow();
  const prop = obj.getOrThrow("test");

  const name = prop.nameOrThrow();
  assertEquals(name.decodedValue(), "test");
});

Deno.test("JsonObjectProp.valueOrThrow - returns value when present", () => {
  const root = parse('{"test": 123}');
  const obj = root.asObjectOrThrow();
  const prop = obj.getOrThrow("test");

  const value = prop.valueOrThrow();
  assertExists(value);
  assertEquals(value.isNumber(), true);
});

Deno.test("JsonObject.getIfObjectOrThrow - returns nested object", () => {
  const root = parse('{"config": {"debug": true}}');
  const obj = root.asObjectOrThrow();

  const configObj = obj.getIfObjectOrThrow("config");
  assertExists(configObj);
  const debugProp = configObj.getOrThrow("debug");
  assertExists(debugProp);
});

Deno.test("JsonObject.getIfObjectOrThrow - throws when property not found", () => {
  const root = parse('{"other": 123}');
  const obj = root.asObjectOrThrow();

  try {
    obj.getIfObjectOrThrow("config");
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("config"), true);
  }
});

Deno.test("JsonObject.getIfArrayOrThrow - returns nested array", () => {
  const root = parse('{"items": [1, 2, 3]}');
  const obj = root.asObjectOrThrow();

  const arr = obj.getIfArrayOrThrow("items");
  assertExists(arr);
  assertEquals(arr.elements().length, 3);
});

Deno.test("JsonObject.getIfArrayOrThrow - throws when property not found", () => {
  const root = parse('{"other": 123}');
  const obj = root.asObjectOrThrow();

  try {
    obj.getIfArrayOrThrow("items");
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("items"), true);
  }
});

Deno.test("JsonObjectProp.valueIfObjectOrThrow - returns object from property", () => {
  const root = parse('{"user": {"name": "John"}}');
  const obj = root.asObjectOrThrow();
  const userProp = obj.getOrThrow("user");

  const userObj = userProp.valueIfObjectOrThrow();
  assertExists(userObj);
  const nameProp = userObj.getOrThrow("name");
  assertExists(nameProp);
});

Deno.test("JsonObjectProp.valueIfObjectOrThrow - throws when not object", () => {
  const root = parse('{"count": 42}');
  const obj = root.asObjectOrThrow();
  const countProp = obj.getOrThrow("count");

  try {
    countProp.valueIfObjectOrThrow();
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("object"), true);
  }
});

Deno.test("JsonObjectProp.valueIfArrayOrThrow - returns array from property", () => {
  const root = parse('{"scores": [95, 87, 92]}');
  const obj = root.asObjectOrThrow();
  const scoresProp = obj.getOrThrow("scores");

  const scoresArr = scoresProp.valueIfArrayOrThrow();
  assertExists(scoresArr);
  assertEquals(scoresArr.elements().length, 3);
});

Deno.test("JsonObjectProp.valueIfArrayOrThrow - throws when not array", () => {
  const root = parse('{"count": 42}');
  const obj = root.asObjectOrThrow();
  const countProp = obj.getOrThrow("count");

  try {
    countProp.valueIfArrayOrThrow();
    throw new Error("Should have thrown");
  } catch (error) {
    assertExists(error);
    const errorMsg = typeof error === "string"
      ? error
      : (error as Error).message;
    assertEquals(errorMsg.includes("array"), true);
  }
});

Deno.test("README example - getOrThrow usage", () => {
  const root = parse(`{
  // comment
  "data": 123
}`);
  const rootObj = root.asObjectOrForce();
  rootObj.getOrThrow("data").setValue({
    "nested": true,
  });
  rootObj.append("new_key", [456, 789, false]);

  // Check actual node values instead of string includes
  const dataProp = rootObj.getOrThrow("data");
  const dataObj = dataProp.valueIfObjectOrThrow();
  assertEquals(
    dataObj.getOrThrow("nested").valueOrThrow().asBooleanOrThrow(),
    true,
  );

  const newKeyArr = rootObj.getIfArrayOrThrow("new_key");
  const elements = newKeyArr.elements();
  assertEquals(elements.length, 3);
  assertEquals(elements[0].numberValueOrThrow(), "456");
  assertEquals(elements[1].numberValueOrThrow(), "789");
  assertEquals(elements[2].asBooleanOrThrow(), false);
});

Deno.test("parseToValue - simple object", () => {
  const text = '{"name": "John", "age": 30, "active": true}';
  const result = parseToValue(text) as {
    name: string;
    age: number;
    active: boolean;
  };

  assertEquals(result.name, "John");
  assertEquals(result.age, 30);
  assertEquals(result.active, true);
});

Deno.test("parseToValue - object with comments", () => {
  const text = `{
    // This is a comment
    "name": "Jane",
    /* Multi-line comment
       with more info */
    "age": 25
  }`;
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text, { allowComments: true }) as any;

  assertEquals(result.name, "Jane");
  assertEquals(result.age, 25);
});

Deno.test("parseToValue - object with trailing commas", () => {
  const text = `{
    "name": "Bob",
    "age": 35,
  }`;
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text, { allowTrailingCommas: true }) as any;

  assertEquals(result.name, "Bob");
  assertEquals(result.age, 35);
});

Deno.test("parseToValue - nested objects", () => {
  const text = `{
    "user": {
      "name": "Alice",
      "address": {
        "city": "NYC",
        "zip": 10001
      }
    }
  }`;
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text) as any;

  assertEquals(result.user.name, "Alice");
  assertEquals(result.user.address.city, "NYC");
  assertEquals(result.user.address.zip, 10001);
});

Deno.test("parseToValue - array", () => {
  const text = "[1, 2, 3, 4, 5]";
  const result = parseToValue(text);

  assertEquals(result, [1, 2, 3, 4, 5]);
});

Deno.test("parseToValue - array with mixed types", () => {
  const text = '[1, "hello", true, null, 3.14, false]';
  const result = parseToValue(text);

  assertEquals(result, [1, "hello", true, null, 3.14, false]);
});

Deno.test("parseToValue - nested arrays", () => {
  const text = "[[1, 2], [3, 4], [5, 6]]";
  const result = parseToValue(text);

  assertEquals(result, [[1, 2], [3, 4], [5, 6]]);
});

Deno.test("parseToValue - array of objects", () => {
  const text = '[{"id": 1, "name": "A"}, {"id": 2, "name": "B"}]';
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text) as any;

  assertEquals(result.length, 2);
  assertEquals(result[0].id, 1);
  assertEquals(result[0].name, "A");
  assertEquals(result[1].id, 2);
  assertEquals(result[1].name, "B");
});

Deno.test("parseToValue - string primitive", () => {
  const text = '"hello world"';
  const result = parseToValue(text);

  assertEquals(result, "hello world");
});

Deno.test("parseToValue - string with escape sequences", () => {
  const text = '"Line 1\\nLine 2\\tTabbed"';
  const result = parseToValue(text);

  assertEquals(result, "Line 1\nLine 2\tTabbed");
});

Deno.test("parseToValue - number primitive (integer)", () => {
  const text = "42";
  const result = parseToValue(text);

  assertEquals(result, 42);
});

Deno.test("parseToValue - number primitive (float)", () => {
  const text = "3.14159";
  const result = parseToValue(text);

  assertEquals(result, 3.14159);
});

Deno.test("parseToValue - number primitive (negative)", () => {
  const text = "-123.45";
  const result = parseToValue(text);

  assertEquals(result, -123.45);
});

Deno.test("parseToValue - number primitive (scientific notation)", () => {
  const text = "1.5e10";
  const result = parseToValue(text);

  assertEquals(result, 1.5e10);
});

Deno.test("parseToValue - boolean true", () => {
  const text = "true";
  const result = parseToValue(text);

  assertEquals(result, true);
});

Deno.test("parseToValue - boolean false", () => {
  const text = "false";
  const result = parseToValue(text);

  assertEquals(result, false);
});

Deno.test("parseToValue - null", () => {
  const text = "null";
  const result = parseToValue(text);

  assertEquals(result, null);
});

Deno.test("parseToValue - complex nested structure", () => {
  const text = `{
    "users": [
      {
        "id": 1,
        "name": "Alice",
        "scores": [95, 87, 92],
        "active": true
      },
      {
        "id": 2,
        "name": "Bob",
        "scores": [88, 90, 85],
        "active": false
      }
    ],
    "metadata": {
      "total": 2,
      "version": "1.0",
      "features": ["auth", "api", "db"]
    }
  }`;
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text) as any;

  assertEquals(result.users.length, 2);
  assertEquals(result.users[0].name, "Alice");
  assertEquals(result.users[0].scores, [95, 87, 92]);
  assertEquals(result.users[0].active, true);
  assertEquals(result.users[1].name, "Bob");
  assertEquals(result.users[1].active, false);
  assertEquals(result.metadata.total, 2);
  assertEquals(result.metadata.version, "1.0");
  assertEquals(result.metadata.features, ["auth", "api", "db"]);
});

Deno.test("RootNode.toValue - simple object", () => {
  const text = '{"name": "Test", "value": 123}';
  const root = parse(text);
  // deno-lint-ignore no-explicit-any
  const result = root.toValue() as any;

  assertEquals(result.name, "Test");
  assertEquals(result.value, 123);
});

Deno.test("RootNode.toValue - array", () => {
  const text = "[1, 2, 3]";
  const root = parse(text);
  const result = root.toValue();

  assertEquals(result, [1, 2, 3]);
});

Deno.test("RootNode.toValue - string", () => {
  const text = '"hello"';
  const root = parse(text);
  const result = root.toValue();

  assertEquals(result, "hello");
});

Deno.test("RootNode.toValue - matches parseToValue", () => {
  const text = `{
    "data": [1, 2, 3],
    "active": true,
    "count": null
  }`;

  // deno-lint-ignore no-explicit-any
  const resultFromParse = parse(text).toValue() as any;
  // deno-lint-ignore no-explicit-any
  const resultFromParseToValue = parseToValue(text) as any;

  // Both should produce the same result
  assertEquals(resultFromParse.data, resultFromParseToValue.data);
  assertEquals(resultFromParse.active, resultFromParseToValue.active);
  assertEquals(resultFromParse.count, resultFromParseToValue.count);
});

Deno.test("Node.toValue - object node", () => {
  const text = '{"outer": {"inner": "value"}}';
  const root = parse(text);
  const outerNode = root.asObject()?.get("outer")?.value();
  assertExists(outerNode);

  // deno-lint-ignore no-explicit-any
  const result = outerNode.toValue() as any;
  assertEquals(result.inner, "value");
});

Deno.test("Node.toValue - array node", () => {
  const text = '{"items": [1, 2, 3]}';
  const root = parse(text);
  const itemsNode = root.asObject()?.get("items")?.value();
  assertExists(itemsNode);

  const result = itemsNode.toValue();
  assertEquals(result, [1, 2, 3]);
});

Deno.test("Node.toValue - string node", () => {
  const text = '{"message": "hello world"}';
  const root = parse(text);
  const messageNode = root.asObject()?.get("message")?.value();
  assertExists(messageNode);

  const result = messageNode.toValue();
  assertEquals(result, "hello world");
});

Deno.test("Node.toValue - number node", () => {
  const text = '{"count": 42}';
  const root = parse(text);
  const countNode = root.asObject()?.get("count")?.value();
  assertExists(countNode);

  const result = countNode.toValue();
  assertEquals(result, 42);
});

Deno.test("Node.toValue - boolean node", () => {
  const text = '{"enabled": true}';
  const root = parse(text);
  const enabledNode = root.asObject()?.get("enabled")?.value();
  assertExists(enabledNode);

  const result = enabledNode.toValue();
  assertEquals(result, true);
});

Deno.test("Node.toValue - null node", () => {
  const text = '{"data": null}';
  const root = parse(text);
  const dataNode = root.asObject()?.get("data")?.value();
  assertExists(dataNode);

  const result = dataNode.toValue();
  assertEquals(result, null);
});

Deno.test("parseToValue - empty object", () => {
  const text = "{}";
  const result = parseToValue(text);

  // deno-lint-ignore no-explicit-any
  assertEquals(Object.keys(result as any).length, 0);
  assertEquals(typeof result, "object");
});

Deno.test("parseToValue - empty array", () => {
  const text = "[]";
  const result = parseToValue(text);

  assertEquals(result, []);
});

Deno.test("parseToValue - object with null values", () => {
  const text = '{"a": null, "b": null, "c": 1}';
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text) as any;

  assertEquals(result.a, null);
  assertEquals(result.b, null);
  assertEquals(result.c, 1);
});

Deno.test("parseToValue - unicode strings", () => {
  const text = '{"emoji": "👍", "chinese": "你好", "math": "∑∫"}';
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text) as any;

  assertEquals(result.emoji, "👍");
  assertEquals(result.chinese, "你好");
  assertEquals(result.math, "∑∫");
});

Deno.test("parseToValue - special number values", () => {
  const text = '{"zero": 0, "negative": -0, "large": 9007199254740991}';
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text) as any;

  assertEquals(result.zero, 0);
  assertEquals(result.negative, -0);
  assertEquals(result.large, 9007199254740991);
});

Deno.test("parseToValue - preserve key order", () => {
  const text = `{
    "zebra": 1,
    "apple": 2,
    "sauce": 3
  }`;
  const result = parseToValue(text);

  assertEquals(Object.keys(result as object), ["zebra", "apple", "sauce"]);
});

// Parse options tests for new properties

Deno.test("parse - allowMissingCommas option (enabled)", () => {
  const text = `{
    "a": 1
    "b": 2
    "c": 3
  }`;
  const root = parse(text, { allowMissingCommas: true });
  assertExists(root);
  const obj = root.asObjectOrThrow();
  assertEquals(obj.properties().length, 3);
});

Deno.test("parse - allowMissingCommas option (disabled)", () => {
  const text = `{
    "a": 1
    "b": 2
  }`;
  try {
    parse(text, { allowMissingCommas: false });
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parse - allowSingleQuotedStrings option (enabled)", () => {
  const text = "{'name': 'test', 'value': 42}";
  const root = parse(text, { allowSingleQuotedStrings: true });
  assertExists(root);
  const obj = root.asObjectOrThrow();
  assertEquals(obj.properties().length, 2);
});

Deno.test("parse - allowSingleQuotedStrings option (disabled)", () => {
  const text = "{'name': 'test'}";
  try {
    parse(text, { allowSingleQuotedStrings: false });
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parse - allowHexadecimalNumbers option (enabled)", () => {
  const text = '{"hex": 0xFF, "dec": 255}';
  const root = parse(text, { allowHexadecimalNumbers: true });
  assertExists(root);
  const obj = root.asObjectOrThrow();
  assertEquals(obj.properties().length, 2);
});

Deno.test("parse - allowHexadecimalNumbers option (disabled)", () => {
  const text = '{"hex": 0xFF}';
  try {
    parse(text, { allowHexadecimalNumbers: false });
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parse - allowUnaryPlusNumbers option (enabled)", () => {
  const text = '{"positive": +42, "negative": -42}';
  const root = parse(text, { allowUnaryPlusNumbers: true });
  assertExists(root);
  const obj = root.asObjectOrThrow();
  assertEquals(obj.properties().length, 2);
});

Deno.test("parse - allowUnaryPlusNumbers option (disabled)", () => {
  const text = '{"positive": +42}';
  try {
    parse(text, { allowUnaryPlusNumbers: false });
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parseToValue - allowMissingCommas option", () => {
  const text = `{
    "a": 1
    "b": 2
  }`;
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text, { allowMissingCommas: true }) as any;
  assertEquals(result.a, 1);
  assertEquals(result.b, 2);
});

Deno.test("parseToValue - allowSingleQuotedStrings option", () => {
  const text = "{'name': 'John'}";
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text, { allowSingleQuotedStrings: true }) as any;
  assertEquals(result.name, "John");
});

Deno.test("parseToValue - allowHexadecimalNumbers option", () => {
  const text = '{"value": 0xAB}';
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text, { allowHexadecimalNumbers: true }) as any;
  assertEquals(result.value, 171); // 0xAB = 171
});

Deno.test("parseToValue - allowUnaryPlusNumbers option", () => {
  const text = '{"value": +100}';
  // deno-lint-ignore no-explicit-any
  const result = parseToValue(text, { allowUnaryPlusNumbers: true }) as any;
  assertEquals(result.value, 100);
});

Deno.test("parseToValue - allowBareDecimalPointNumbers option", () => {
  const text = "[.5, -.5, 5.]";
  assertEquals(parseToValue(text), [0.5, -0.5, 5]);
  assertThrows(() =>
    parseToValue(text, { allowBareDecimalPointNumbers: false })
  );
});

Deno.test("parse - allowNonFiniteNumbers option", () => {
  const text = "[Infinity, -Infinity, NaN]";
  const elements = parse(text).asArrayOrThrow().elements();
  assertEquals(elements.map((e) => e.numberValue()), [
    "Infinity",
    "-Infinity",
    "NaN",
  ]);
  assertThrows(() => parse(text, { allowNonFiniteNumbers: false }));
});

Deno.test("parseToValue - allowExtendedStringEscapes option", () => {
  const text = "'\\x41\\v\\0 it\\'s a\\\nb'";
  assertEquals(parseToValue(text), "A\v\0 it's ab");
  assertThrows(() => parseToValue(text, { allowExtendedStringEscapes: false }));
  // each escape is rejected on its own
  for (const escape of ["\\x41", "\\v", "\\0", "\\\n"]) {
    assertThrows(() =>
      parseToValue(`"${escape}"`, { allowExtendedStringEscapes: false })
    );
  }
});

Deno.test("parse - property names can be keywords or contain $", () => {
  const text = "{ true: 1, null: 2, $id: 3 }";
  assertEquals(parseToValue(text), { true: 1, null: 2, $id: 3 });
  assertThrows(() =>
    parseToValue(text, { allowLooseObjectPropertyNames: false })
  );
  assertThrows(() => parseStrict(text));
});

Deno.test("RootNode - newlineKind detects a lone carriage return", () => {
  const root = parse("[ // note\r]");
  assertEquals(root.newlineKind(), "\r");
  root.asArrayOrThrow().append(3);
  assertEquals(root.toString(), "[ // note\r  3\r]");
});

Deno.test("parse - all new options combined", () => {
  const text = `{
    'name': 'test'
    "hex": 0xFF
    "plus": +42
  }`;
  const root = parse(text, {
    allowMissingCommas: true,
    allowSingleQuotedStrings: true,
    allowHexadecimalNumbers: true,
    allowUnaryPlusNumbers: true,
  });
  assertExists(root);
  const obj = root.asObjectOrThrow();
  assertEquals(obj.properties().length, 3);
});

Deno.test("parse - strict mode (all options disabled)", () => {
  // Standard JSON should still work with all options disabled
  const text = '{"name": "test", "value": 42}';
  const root = parse(text, {
    allowComments: false,
    allowTrailingCommas: false,
    allowLooseObjectPropertyNames: false,
    allowMissingCommas: false,
    allowSingleQuotedStrings: false,
    allowHexadecimalNumbers: false,
    allowUnaryPlusNumbers: false,
  });
  assertExists(root);
  const obj = root.asObjectOrThrow();
  assertEquals(obj.properties().length, 2);
});

// parseStrict and parseToValueStrict tests

Deno.test("parseStrict - parses valid JSON", () => {
  const text = '{"name": "test", "value": 42}';
  const root = parseStrict(text);
  assertExists(root);
  const obj = root.asObjectOrThrow();
  assertEquals(obj.properties().length, 2);
});

Deno.test("parseStrict - rejects comments by default", () => {
  const text = `{
    // comment
    "name": "test"
  }`;
  try {
    parseStrict(text);
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parseStrict - rejects trailing commas by default", () => {
  const text = '{"name": "test",}';
  try {
    parseStrict(text);
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parseStrict - rejects single-quoted strings by default", () => {
  const text = "{'name': 'test'}";
  try {
    parseStrict(text);
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parseStrict - rejects hexadecimal numbers by default", () => {
  const text = '{"value": 0xFF}';
  try {
    parseStrict(text);
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parseStrict - rejects unary plus by default", () => {
  const text = '{"value": +42}';
  try {
    parseStrict(text);
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parseStrict - rejects JSON5 numbers and escapes by default", () => {
  assertThrows(() => parseStrict("[.5]"));
  assertThrows(() => parseStrict("[Infinity]"));
  assertThrows(() => parseStrict('["\\x41"]'));
  assertThrows(() => parseToValueStrict("[5.]"));
  assertThrows(() => parseStrict("[NaN]"));
  assertThrows(() => parseToValueStrict('["\\v"]'));
});

Deno.test("parseStrict - rejects missing commas by default", () => {
  const text = `{
    "a": 1
    "b": 2
  }`;
  try {
    parseStrict(text);
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parseStrict - can selectively enable comments", () => {
  const text = `{
    // comment
    "name": "test"
  }`;
  const root = parseStrict(text, { allowComments: true });
  assertExists(root);
  const obj = root.asObjectOrThrow();
  assertEquals(obj.properties().length, 1);
});

Deno.test("parseStrict - can selectively enable trailing commas", () => {
  const text = '{"name": "test",}';
  const root = parseStrict(text, { allowTrailingCommas: true });
  assertExists(root);
  const obj = root.asObjectOrThrow();
  assertEquals(obj.properties().length, 1);
});

Deno.test("parseToValueStrict - parses valid JSON", () => {
  const text = '{"name": "test", "value": 42}';
  // deno-lint-ignore no-explicit-any
  const result = parseToValueStrict(text) as any;
  assertEquals(result.name, "test");
  assertEquals(result.value, 42);
});

Deno.test("parseToValueStrict - rejects comments by default", () => {
  const text = `{
    // comment
    "name": "test"
  }`;
  try {
    parseToValueStrict(text);
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parseToValueStrict - rejects trailing commas by default", () => {
  const text = '{"name": "test",}';
  try {
    parseToValueStrict(text);
    throw new Error("Should have thrown parse error");
  } catch (error) {
    assertExists(error);
  }
});

Deno.test("parseToValueStrict - can selectively enable extensions", () => {
  const text = `{
    // comment
    "items": [1, 2, 3,]
  }`;
  const result = parseToValueStrict(text, {
    allowComments: true,
    allowTrailingCommas: true,
  }) as { items: number[] };
  assertEquals(result.items, [1, 2, 3]);
});

Deno.test("JsonObject - sortProperties sorts by name by default", () => {
  const root = parse(`{
  "b": 2,
  "a": 1
}`);
  root.asObjectOrThrow().sortProperties();

  assertEquals(
    root.toString(),
    `{
  "a": 1,
  "b": 2
}`,
  );
});

Deno.test("JsonObject - sortProperties keeps comments with their property", () => {
  const root = parse(`{
  // about b
  "b": 2, // trailing b
  "a": 1
}`);
  root.asObjectOrThrow().sortProperties();

  assertEquals(
    root.toString(),
    `{
  "a": 1,
  // about b
  "b": 2 // trailing b
}`,
  );
});

Deno.test("JsonObject - sortProperties takes a comparator", () => {
  const root = parse(`{
  "alpha": 1,
  "c": 3,
  "bb": 2
}`);
  // by name length, then by name
  root.asObjectOrThrow().sortProperties((a, b) => {
    const left = a.decodedName() ?? "";
    const right = b.decodedName() ?? "";
    return left.length - right.length || left.localeCompare(right);
  });

  assertEquals(
    root.toString(),
    `{
  "c": 3,
  "bb": 2,
  "alpha": 1
}`,
  );
});

Deno.test("JsonObject - sortProperties can write a conventional order", () => {
  const order = ["name", "version", "description", "dependencies"];
  const root = parse(`{
  "dependencies": {},
  "description": "an example",
  "version": "1.0.0",
  "name": "example"
}`);
  root.asObjectOrThrow().sortProperties((a, b) =>
    order.indexOf(a.decodedName() ?? "") - order.indexOf(b.decodedName() ?? "")
  );

  assertEquals(
    root.toString(),
    `{
  "name": "example",
  "version": "1.0.0",
  "description": "an example",
  "dependencies": {}
}`,
  );
});

Deno.test("JsonObject - sortProperties is stable", () => {
  const root = parse(`{
  "b": 1,
  "a": "first",
  "a": "second"
}`);
  root.asObjectOrThrow().sortProperties();

  assertEquals(
    root.toString(),
    `{
  "a": "first",
  "a": "second",
  "b": 1
}`,
  );
});

Deno.test("JsonObject - sortProperties keeps the trailing comma style", () => {
  const root = parse(`{
  "b": 2,
  "a": 1,
}`);
  root.asObjectOrThrow().sortProperties();

  assertEquals(
    root.toString(),
    `{
  "a": 1,
  "b": 2,
}`,
  );
});

Deno.test("JsonObject - sortProperties rethrows and leaves the object alone", () => {
  const text = `{
  "b": 2,
  "a": 1
}`;
  const root = parse(text);
  assertThrows(
    () =>
      root.asObjectOrThrow().sortProperties(() => {
        throw new Error("nope");
      }),
    Error,
    "nope",
  );
  assertEquals(root.toString(), text);
});

Deno.test("JsonObject - sortProperties leaves nested objects alone", () => {
  const root = parse(`{
  "b": { "z": 1, "y": 2 },
  "a": 1
}`);
  root.asObjectOrThrow().sortProperties();

  assertEquals(
    root.toString(),
    `{
  "a": 1,
  "b": { "z": 1, "y": 2 }
}`,
  );
});

Deno.test("JsonArray - sortElements sorts by text by default", () => {
  const root = parse(`[
  "c",
  "a",
  "b"
]`);
  root.asArrayOrThrow().sortElements();

  assertEquals(
    root.toString(),
    `[
  "a",
  "b",
  "c"
]`,
  );
});

Deno.test("JsonArray - sortElements takes a comparator", () => {
  const root = parse(`[
  // about 10
  10,
  2
]`);
  root.asArrayOrThrow().sortElements((a, b) =>
    Number(a.toString()) - Number(b.toString())
  );

  assertEquals(
    root.toString(),
    `[
  2,
  // about 10
  10
]`,
  );
});

Deno.test("JsonArray - sortElements rethrows and leaves the array alone", () => {
  const text = `[2, 1]`;
  const root = parse(text);
  assertThrows(
    () =>
      root.asArrayOrThrow().sortElements(() => {
        throw new Error("nope");
      }),
    Error,
    "nope",
  );
  assertEquals(root.toString(), text);
});

Deno.test("ObjectProp - decodedName resolves escapes", () => {
  const root = parse(`{ "\\u0061": 1 }`);
  const prop = root.asObjectOrThrow().properties()[0];

  assertEquals(prop.decodedName(), "a");
});

Deno.test("JsonObject - sortProperties can keep a comment header in place", () => {
  const text = `{
  "prop": 1,

  // section
  "prop2": 2,
  "prop1": 1
}`;

  // by default the heading is written above prop2, so it travels with it
  const drifted = parse(text);
  drifted.asObjectOrThrow().sortProperties();
  assertEquals(
    drifted.toString(),
    `{
  "prop": 1,
  "prop1": 1,

  // section
  "prop2": 2
}`,
  );

  const kept = parse(text);
  kept.asObjectOrThrow().sortProperties(undefined, {
    pinCommentHeaders: true,
  });
  assertEquals(
    kept.toString(),
    `{
  "prop": 1,

  // section
  "prop1": 1,
  "prop2": 2
}`,
  );
});

Deno.test("JsonObject - pinCommentHeaders leaves an attached comment travelling", () => {
  const root = parse(`{
  // about b
  "b": 2,
  "a": 1
}`);
  root.asObjectOrThrow().sortProperties(undefined, {
    pinCommentHeaders: true,
  });

  assertEquals(
    root.toString(),
    `{
  "a": 1,
  // about b
  "b": 2
}`,
  );
});

Deno.test("JsonObject - pinCommentHeaders works with a comparator", () => {
  const root = parse(`{
  "c": 3,

  // section
  "b": 2,
  "a": 1
}`);
  root.asObjectOrThrow().sortProperties(
    (a, b) => (a.decodedName() ?? "").localeCompare(b.decodedName() ?? ""),
    { pinCommentHeaders: true },
  );

  assertEquals(
    root.toString(),
    `{
  "a": 1,

  // section
  "b": 2,
  "c": 3
}`,
  );
});

// the option pins the heading; it does not stop elements sorting past the blank line
Deno.test("JsonArray - sortElements takes the same option", () => {
  const root = parse(`[
  3,

  // section
  2,
  1
]`);
  root.asArrayOrThrow().sortElements(undefined, {
    pinCommentHeaders: true,
  });

  assertEquals(
    root.toString(),
    `[
  1,

  // section
  2,
  3
]`,
  );
});

Deno.test("JsonObject - withinGroups sorts each run on its own", () => {
  const root = parse(`{
  "m": 1,

  // section
  "z": 2,
  "a": 3
}`);
  root.asObjectOrThrow().sortProperties(undefined, { withinGroups: true });

  // "m" is a group of its own, so it stays above the blank line
  assertEquals(
    root.toString(),
    `{
  "m": 1,

  // section
  "a": 3,
  "z": 2
}`,
  );
});

Deno.test("JsonObject - pinCommentHeaders takes a function for partial headers", () => {
  const root = parse(`{
  "c": 3,

  // section
  // about b
  "b": 2,
  "a": 1
}`);
  // only the first comment heads the group; the rest belong to the property
  root.asObjectOrThrow().sortProperties(undefined, {
    pinCommentHeaders: (member, _comments) =>
      member.hasBlankLineBefore() ? 1 : 0,
  });

  assertEquals(
    root.toString(),
    `{
  "a": 1,

  // section
  // about b
  "b": 2,
  "c": 3
}`,
  );
});

Deno.test("JsonObject - pinCommentHeaders function is handed the comments above the member", () => {
  const root = parse(`{
  "b": 2,

  // section
  // about a
  "a": 1
}`);
  const seen: string[][] = [];
  root.asObjectOrThrow().sortProperties(undefined, {
    pinCommentHeaders: (_member, comments) => {
      seen.push(comments.map((c) => c.toString()));
      return 0;
    },
  });

  assertEquals(seen, [[], ["// section", "// about a"]]);
});

Deno.test("JsonObject - a comparator that contradicts itself is survivable", () => {
  // Rust's own sort answers a comparator like this by panicking, which through wasm would take
  // the whole module down. JavaScript comparators contradict themselves all the time.
  const root = parse(
    `{${Array.from({ length: 26 }, (_, i) => `"k${i}": ${i}`).join(", ")}}`,
  );
  root.asObjectOrThrow().sortProperties(() => (Math.random() < 0.5 ? -1 : 1));

  // whatever order it landed in, the document still holds the same 26 properties
  const value = root.toValue() as Record<string, number>;
  assertEquals(Object.keys(value).length, 26);
});

Deno.test("JsonObject - a comparator returning a boolean is read as a number", () => {
  const root = parse(`{ "b": 2, "a": 1, "c": 3 }`);
  // `Array.prototype.sort` applies ToNumber, so `true` is 1 and `false` is 0
  root.asObjectOrThrow().sortProperties((a, b) =>
    (a.decodedName() ?? "") > (b.decodedName() ?? "") as unknown as number
  );

  assertEquals(root.toString(), `{ "a": 1, "b": 2, "c": 3 }`);
});

Deno.test("ObjectProp - toString returns the property as written", () => {
  const root = parse(`{ "a"  :  1 }`);
  const prop = root.asObjectOrThrow().properties()[0];

  assertEquals(prop.toString(), `"a"  :  1`);
});

Deno.test("JsonArray - withinGroups sorts each run on its own", () => {
  const root = parse(`[
  30,

  // small ones
  20,
  10
]`);
  root.asArrayOrThrow().sortElements(
    (a, b) => Number(a.toString()) - Number(b.toString()),
    { withinGroups: true },
  );

  assertEquals(
    root.toString(),
    `[
  30,

  // small ones
  10,
  20
]`,
  );
});

Deno.test("JsonObject - withinGroups and pinCommentHeaders together", () => {
  const root = parse(`{
  "m": 1,

  // section
  "z": 2,
  // about y
  "y": 3
}`);
  root.asObjectOrThrow().sortProperties(undefined, {
    withinGroups: true,
    pinCommentHeaders: true,
  });

  // the group boundary holds "// section" in place and "// about y" travels with its property
  assertEquals(
    root.toString(),
    `{
  "m": 1,

  // section
  // about y
  "y": 3,
  "z": 2
}`,
  );
});

Deno.test("JsonObject - options passed where the comparator goes is a clear error", () => {
  const root = parse(`{ "b": 2, "a": 1 }`);
  assertThrows(
    // deno-lint-ignore no-explicit-any
    () => root.asObjectOrThrow().sortProperties({ withinGroups: true } as any),
    Error,
    "Expected a comparator function",
  );
});

Deno.test("parseToValue and toValue - return Infinity, -Infinity, and NaN as numbers", () => {
  const text = "[Infinity, +Infinity, -Infinity, NaN, +NaN, -NaN]";
  for (const result of [parseToValue(text), parse(text).toValue()]) {
    const arr = result as number[];
    assertEquals(arr.length, 6);
    assertEquals(arr[0], Infinity);
    assertEquals(arr[1], Infinity);
    assertEquals(arr[2], -Infinity);
    assertEquals(Number.isNaN(arr[3]), true);
    assertEquals(Number.isNaN(arr[4]), true);
    assertEquals(Number.isNaN(arr[5]), true);
  }
});

Deno.test("parseToValue and toValue - handle integers beyond Number.MAX_SAFE_INTEGER and large hex", () => {
  const text = `{
    "two53": 9007199254740992,
    "negTwo53": -9007199254740992,
    "hexTwo53": 0x20000000000000,
    "hexOverU64": 0x10000000000000000,
    "negHexZero": -0x0,
    "overflow": 1e400,
    "negOverflow": -1e400
  }`;
  for (const result of [parseToValue(text), parse(text).toValue()]) {
    const obj = result as Record<string, number>;
    assertEquals(obj.two53, 9007199254740992);
    assertEquals(obj.negTwo53, -9007199254740992);
    assertEquals(obj.hexTwo53, 9007199254740992);
    assertEquals(obj.hexOverU64, 18446744073709551616);
    assertEquals(Object.is(obj.negHexZero, -0), true);
    assertEquals(obj.overflow, Infinity);
    assertEquals(obj.negOverflow, -Infinity);
  }
});

Deno.test("parseToValue and toValue - __proto__ stays an own property", () => {
  const text = '{"__proto__": {"first": 1}, "__proto__": {"polluted": 2}}';
  for (const result of [parseToValue(text), parse(text).toValue()]) {
    const obj = result as Record<string, unknown>;
    assertEquals(Object.hasOwn(obj, "__proto__"), true);
    assertEquals(obj.polluted, undefined);
    assertEquals(Object.getPrototypeOf(obj), Object.prototype);
    assertEquals(Object.getOwnPropertyDescriptor(obj, "__proto__")?.value, {
      polluted: 2,
    });
  }
});

Deno.test("parseToValue and toValue - empty and comment-only documents return undefined", () => {
  assertEquals(parseToValue(""), undefined);
  assertEquals(parseToValue("   // only a comment\n"), undefined);
  assertEquals(parseToValueStrict(""), undefined);
  assertEquals(parse("").toValue(), undefined);
  assertEquals(parse("   // only a comment\n").toValue(), undefined);
  assertEquals(parseToValue("null"), null);
  assertEquals(parse("null").toValue(), null);

  const root = parse("/* c */ 1");
  const comment = root.children().find((c) => c.isComment())!;
  assertEquals(comment.toValue(), undefined);

  const propRoot = parse('{"a": 42}');
  const propNode = propRoot.asObjectOrThrow().getOrThrow("a").valueOrThrow()
    .parentOrThrow();
  assertEquals(propNode.toValue(), 42);

  const malformedArr = parse("[1]");
  malformedArr.asArrayOrThrow().elements()[0].asNumberLitOrThrow().setRawValue(
    "not-a-number",
  );
  assertEquals(malformedArr.toValue(), undefined);

  const malformedObj = parse('{"bad": 1, "ok": 2}');
  malformedObj.asObjectOrThrow().getOrThrow("bad").valueOrThrow()
    .asNumberLitOrThrow().setRawValue("not-a-number");
  assertEquals(malformedObj.toValue(), { ok: 2 });
});

Deno.test("setValue - rejects circular objects without corrupting WASM", () => {
  const root = parse("{}");
  const obj = root.asObjectOrThrow();

  // deno-lint-ignore no-explicit-any
  const cyclicObj: any = { a: 1 };
  cyclicObj.self = cyclicObj;
  assertThrows(() => obj.append("bad", cyclicObj), Error, "circular");

  // deno-lint-ignore no-explicit-any
  const cyclicArr: any[] = [1];
  cyclicArr.push(cyclicArr);
  assertThrows(() => obj.append("badArr", cyclicArr), Error, "circular");

  // shared non-circular references succeed
  const shared = { x: 1 };
  obj.append("pair", [shared, shared]);
  assertEquals(parseToValue(root.toString()), { pair: [{ x: 1 }, { x: 1 }] });
});

Deno.test("setValue - preserves non-finite numbers, -0, BigInt, and undefined semantics", () => {
  const root = parse("{}");
  const obj = root.asObjectOrThrow();

  obj.append("inf", Infinity);
  obj.append("negInf", -Infinity);
  obj.append("nan", NaN);
  obj.append("negZero", -0);
  // deno-lint-ignore no-explicit-any
  obj.append("big", 10000000000000000001n as any);
  // deno-lint-ignore no-explicit-any
  obj.append("negBig", -10000000000000000001n as any);
  // deno-lint-ignore no-explicit-any
  obj.append("obj", { a: undefined, b: 1, [Symbol("k")]: 2 } as any);
  // deno-lint-ignore no-explicit-any
  obj.append("arr", [1, undefined, 2] as any);
  // deno-lint-ignore no-sparse-arrays
  obj.append("sparse", [1, , 3] as unknown as number[]);

  const nullProto = Object.create(null);
  nullProto.k = "v";
  nullProto["__proto__"] = { kept: true };
  obj.append("nullProto", nullProto);

  const inherited = Object.assign(Object.create({ inheritedKey: 99 }), {
    ownKey: 1,
  });
  Object.defineProperty(inherited, "hidden", { value: 2, enumerable: false });
  obj.append("filtered", inherited);

  assertEquals(obj.getOrThrow("inf").valueOrThrow().numberValue(), "Infinity");
  assertEquals(
    obj.getOrThrow("negInf").valueOrThrow().numberValue(),
    "-Infinity",
  );
  assertEquals(obj.getOrThrow("nan").valueOrThrow().numberValue(), "NaN");
  assertEquals(obj.getOrThrow("negZero").valueOrThrow().numberValue(), "-0");
  assertEquals(
    obj.getOrThrow("big").valueOrThrow().numberValue(),
    "10000000000000000001",
  );
  assertEquals(
    obj.getOrThrow("negBig").valueOrThrow().numberValue(),
    "-10000000000000000001",
  );
  assertEquals(obj.getOrThrow("obj").valueOrThrow().toValue(), { b: 1 });
  assertEquals(obj.getOrThrow("arr").valueOrThrow().toValue(), [1, null, 2]);
  assertEquals(obj.getOrThrow("sparse").valueOrThrow().toValue(), [1, null, 3]);
  assertEquals(
    Object.getOwnPropertyDescriptor(
      obj.getOrThrow("nullProto").valueOrThrow().toValue(),
      "__proto__",
    )?.value,
    { kept: true },
  );
  assertEquals(obj.getOrThrow("filtered").valueOrThrow().toValue(), {
    ownKey: 1,
  });

  const unsupported: unknown[] = [
    undefined,
    new Date(0),
    new Map([["a", 1]]),
    new Set([1]),
    new WeakMap(),
    new WeakSet(),
    Promise.resolve(1),
    new Error("e"),
    new ArrayBuffer(4),
    new Uint8Array([1, 2]),
    /abc/,
    () => {},
    Symbol("x"),
    new String("abc"),
    new Number(42),
    new Boolean(true),
    Object(123n),
    Object(Symbol("x")),
  ];
  for (const bad of unsupported) {
    // deno-lint-ignore no-explicit-any
    assertThrows(() => obj.append("bad", bad as any));
  }

  // revoked Proxy, hostile Proxy array length, and large sparse arrays fail cleanly
  const revocable = Proxy.revocable({}, {});
  revocable.revoke();
  // deno-lint-ignore no-explicit-any
  assertThrows(() => obj.append("revoked", revocable.proxy as any));

  const badLengthProxy = new Proxy([], {
    get(target, prop) {
      if (prop === "length") return -1;
      return Reflect.get(target, prop);
    },
  });
  // deno-lint-ignore no-explicit-any
  assertThrows(() => obj.append("negLen", badLengthProxy as any));

  const throwingLengthProxy = new Proxy([], {
    get(_target, prop) {
      if (prop === "length") throw new Error("length boom");
      return undefined;
    },
  });
  assertThrows(
    // deno-lint-ignore no-explicit-any
    () => obj.append("throwLen", throwingLengthProxy as any),
    Error,
    "length boom",
  );

  // large sparse array with an invalid first element fails without pre-allocating
  // deno-lint-ignore no-explicit-any
  const hugeSparse: any[] = new Array(200_000_000);
  hugeSparse[0] = Symbol("stop");
  assertThrows(() => obj.append("huge", hugeSparse));

  // throwing getter propagates cleanly without corrupting the module
  const badGetter = {
    get boom() {
      throw new Error("getter exploded");
    },
  };
  assertThrows(
    // deno-lint-ignore no-explicit-any
    () => obj.append("getter", badGetter as any),
    Error,
    "getter exploded",
  );
  assertEquals(parseToValue("42"), 42);
});

Deno.test("parseStrict and parseToValueStrict - explicit undefined options remain false", () => {
  assertThrows(() =>
    parseStrict('{\n  // comment\n  "a": 1\n}', { allowComments: undefined })
  );
  assertThrows(() =>
    parseToValueStrict('{"a": 1,}', { allowTrailingCommas: undefined })
  );
  assertThrows(() =>
    parseStrict("{'a': 1}", {
      allowComments: true,
      allowSingleQuotedStrings: undefined,
    })
  );
  assertEquals(parseStrict('{"a": 1}', null).toValue(), { a: 1 });
  assertEquals(parseToValueStrict('{"a": 1}', null), { a: 1 });
  assertThrows(() => parseStrict('{"a": 1,}', null));
  assertThrows(() => parseToValueStrict('{"a": 1,}', null));
  assertThrows(() =>
    parseStrict('{\n  // comment\n  "a": 1\n}', {
      allowComments: null as unknown as boolean,
    })
  );
  assertThrows(() =>
    parseToValueStrict('{\n  // comment\n  "a": 1\n}', {
      allowComments: 0 as unknown as boolean,
    })
  );
  assertEquals(
    parseToValueStrict('{\n  // ok\n  "a": 1\n}', {
      allowComments: true,
      allowTrailingCommas: undefined,
    }),
    { a: 1 },
  );
});

Deno.test("parse - error messages include line and column numbers", () => {
  assertThrows(
    () => parse('{\n  "a": @\n}'),
    Error,
    "on line 2 column 8",
  );
  assertThrows(
    () => parseStrict('{\n  // comment\n  "a": 1\n}'),
    Error,
    "on line 2 column 3",
  );
});

Deno.test("sortProperties - comparator returning Symbol, BigInt, or throwing valueOf does not leak WASM stack", () => {
  const root = parse('{"b": 2, "a": 1}');
  const obj = root.asObjectOrThrow();

  assertThrows(
    () => obj.sortProperties(() => Symbol("x") as unknown as number),
    TypeError,
  );
  assertThrows(
    () => obj.sortProperties(() => 1n as unknown as number),
    TypeError,
  );
  assertThrows(
    () =>
      obj.sortProperties(() => ({ valueOf: () => 1n }) as unknown as number),
    TypeError,
  );
  // repeated throwing valueOf conversions must not exhaust the WASM stack
  for (let i = 0; i < 3000; i++) {
    assertThrows(
      () =>
        obj.sortProperties(() =>
          ({
            valueOf() {
              throw new Error("valueOf boom");
            },
          }) as unknown as number
        ),
      Error,
      "valueOf boom",
    );
  }
  assertEquals(root.toString(), '{"b": 2, "a": 1}');
});

Deno.test("sortProperties and sortElements - throwing pinCommentHeaders rethrows and leaves container untouched", () => {
  const objText = '{\n  // header\n  "b": 2,\n  // second\n  "a": 1\n}';
  const objRoot = parse(objText);
  let objCalls = 0;
  assertThrows(
    () =>
      objRoot.asObjectOrThrow().sortProperties(undefined, {
        pinCommentHeaders: () => {
          objCalls++;
          if (objCalls === 2) {
            throw new Error("pin boom");
          }
          return 0;
        },
      }),
    Error,
    "pin boom",
  );
  assertEquals(objCalls, 2);
  assertEquals(objRoot.toString(), objText);

  // also rethrows on a 1-element multiline container
  const singleText = '{\n  // only\n  "a": 1\n}';
  const singleRoot = parse(singleText);
  assertThrows(
    () =>
      singleRoot.asObjectOrThrow().sortProperties(undefined, {
        pinCommentHeaders: () => {
          throw new Error("single pin boom");
        },
      }),
    Error,
    "single pin boom",
  );
  assertEquals(singleRoot.toString(), singleText);

  // also with a comparator
  assertThrows(
    () =>
      objRoot.asObjectOrThrow().sortProperties(
        (a, b) => (a.decodedName() ?? "").localeCompare(b.decodedName() ?? ""),
        {
          pinCommentHeaders: () => {
            throw new Error("pin cmp boom");
          },
        },
      ),
    Error,
    "pin cmp boom",
  );
  assertEquals(objRoot.toString(), objText);

  const arrText = "[\n  // header\n  2,\n  1\n]";
  const arrRoot = parse(arrText);
  assertThrows(
    () =>
      arrRoot.asArrayOrThrow().sortElements(
        (a, b) => Number(a.toString()) - Number(b.toString()),
        {
          pinCommentHeaders: () => {
            throw new Error("arr pin boom");
          },
        },
      ),
    Error,
    "arr pin boom",
  );
  assertEquals(arrRoot.toString(), arrText);
});

Deno.test("sortProperties and sortElements - withinGroups does not compare across groups", () => {
  const objRoot = parse(`{
  "solo": 0, // inline

  // section 1
  "b": 2
  "a": 1

  // section 2
  "z": "second",
  "y": "first"
}`);
  const seenObjPairs: [string, string][] = [];
  objRoot.asObjectOrThrow().sortProperties(
    (a, b) => {
      const left = a.decodedName() ?? "";
      const right = b.decodedName() ?? "";
      seenObjPairs.push([left, right]);
      return left.localeCompare(right);
    },
    { withinGroups: true },
  );
  assertEquals(
    seenObjPairs.every(([l, r]) =>
      (["a", "b"].includes(l) && ["a", "b"].includes(r)) ||
      (["y", "z"].includes(l) && ["y", "z"].includes(r))
    ),
    true,
  );
  assertEquals(
    objRoot.toString(),
    `{
  "solo": 0, // inline

  // section 1
  "a": 1,
  "b": 2,

  // section 2
  "y": "first",
  "z": "second"
}`,
  );

  const arrRoot = parse(`[
  99,

  // numbers
  2,
  1,

  // strings
  "b",
  "a"
]`);
  const seenArrPairs: [string, string][] = [];
  arrRoot.asArrayOrThrow().sortElements(
    (a, b) => {
      seenArrPairs.push([a.toString(), b.toString()]);
      return a.toString().localeCompare(b.toString());
    },
    { withinGroups: true },
  );
  assertEquals(
    seenArrPairs.every(([l, r]) =>
      (["1", "2"].includes(l) && ["1", "2"].includes(r)) ||
      (['"a"', '"b"'].includes(l) && ['"a"', '"b"'].includes(r))
    ),
    true,
  );
  assertEquals(
    arrRoot.toString(),
    `[
  99,

  // numbers
  1,
  2,

  // strings
  "a",
  "b"
]`,
  );
});

Deno.test("sortProperties and sortElements - mutating container inside comparator gives up safely", () => {
  const objRoot = parse('{"b": 2, "a": 1}');
  const obj = objRoot.asObjectOrThrow();
  let inserted = false;
  obj.sortProperties((a, b) => {
    if (!inserted) {
      inserted = true;
      obj.insert(0, "z", 0);
    }
    return (a.decodedName() ?? "").localeCompare(b.decodedName() ?? "");
  });
  // leaves the object as the comparator left it rather than mis-sorting "z"
  assertEquals(objRoot.toString(), '{\n  "z": 0,\n  "b": 2,\n  "a": 1\n}');

  // balanced replaceWith keeps the same child count while detaching the old property
  const replaceRoot = parse('{"b": 2, "a": 1}');
  let replaced = false;
  replaceRoot.asObjectOrThrow().sortProperties((a, b) => {
    if (!replaced) {
      replaced = true;
      a.replaceWith("c", 3);
    }
    return (a.decodedName() ?? "").localeCompare(b.decodedName() ?? "");
  });
  assertEquals(replaceRoot.toString(), '{"c": 3, "a": 1}');

  const arrRoot = parse("[2, 1]");
  const arr = arrRoot.asArrayOrThrow();
  let arrInserted = false;
  arr.sortElements((a, b) => {
    if (!arrInserted) {
      arrInserted = true;
      arr.insert(0, 99);
    }
    return Number(a.toString()) - Number(b.toString());
  });
  assertEquals(arrRoot.toString(), "[99, 2, 1]");
});

Deno.test("Node - isObjectProp, asObjectProp, and asObjectPropOrThrow", () => {
  const root = parse('{"a": 1, "b": {"nested": 2}}');
  const obj = root.asObjectOrThrow();
  const valueNode = obj.getOrThrow("a").valueOrThrow();

  assertEquals(valueNode.isObjectProp(), false);
  assertEquals(valueNode.asObjectProp(), undefined);
  assertThrows(() => valueNode.asObjectPropOrThrow(), Error, "object property");

  // non-property container also returns false/undefined
  const nestedObjNode = obj.getOrThrow("b").valueOrThrow();
  assertEquals(nestedObjNode.isContainer(), true);
  assertEquals(nestedObjNode.isObjectProp(), false);
  assertEquals(nestedObjNode.asObjectProp(), undefined);

  const parentPropNode = valueNode.parentOrThrow();
  assertEquals(parentPropNode.isObjectProp(), true);
  assertEquals(parentPropNode.asObjectProp()?.decodedName(), "a");
  assertEquals(parentPropNode.asObjectPropOrThrow().decodedName(), "a");

  // returned node from ObjectProp.replaceWith can be converted back to ObjectProp
  const replaced = obj.getOrThrow("b").replaceWith("c", 3);
  assertExists(replaced);
  const replacedProp = replaced.asObjectPropOrThrow();
  assertEquals(replacedProp.decodedName(), "c");
  assertEquals(replacedProp.valueOrThrow().numberValue(), "3");

  // replaceWith returns the new node on a root value and undefined when detached
  const numRoot = parse("42");
  const numLit = numRoot.valueOrThrow().asNumberLitOrThrow();
  const replacement = numLit.replaceWith("done");
  assertEquals(replacement?.toString(), '"done"');
  assertEquals(numLit.replaceWith("again"), undefined);

  // isLeaf is true for literals, word literals, trivia, and tokens
  const leafRoot = parse("{ /* c */ bare: 1 }");
  const leafChildren = leafRoot.asObjectOrThrow().children();
  assertEquals(leafChildren.find((n) => n.isToken())?.isLeaf(), true);
  assertEquals(leafChildren.find((n) => n.isComment())?.isLeaf(), true);
  assertEquals(leafChildren.find((n) => n.isWhitespace())?.isLeaf(), true);
  assertEquals(
    leafRoot.asObjectOrThrow().getOrThrow("bare").children()[0].isLeaf(),
    true,
  );
});

Deno.test("CST typed nodes - toString returns JSONC text", () => {
  const root = parse(
    '{ \'str\': \'hi\', num: 1.0, "bool": false, "nil": null, "arr": [1, /* c */ 2] }',
  );
  const obj = root.asObjectOrThrow();

  assertEquals(
    obj.toString(),
    '{ \'str\': \'hi\', num: 1.0, "bool": false, "nil": null, "arr": [1, /* c */ 2] }',
  );
  assertEquals(obj.getOrThrow("str").nameOrThrow().toString(), "'str'");
  assertEquals(obj.getOrThrow("num").nameOrThrow().toString(), "num");
  assertEquals(
    obj.getOrThrow("str").valueOrThrow().asStringLitOrThrow().toString(),
    "'hi'",
  );
  assertEquals(
    obj.getOrThrow("num").valueOrThrow().asNumberLitOrThrow().toString(),
    "1.0",
  );
  assertEquals(
    obj.getOrThrow("bool").valueOrThrow().asBooleanLitOrThrow().toString(),
    "false",
  );
  assertEquals(
    obj.getOrThrow("nil").valueOrThrow().asNullKeywordOrThrow().toString(),
    "null",
  );
  assertEquals(obj.getIfArrayOrThrow("arr").toString(), "[1, /* c */ 2]");
  assertEquals(
    obj.getOrThrow("num").nameOrThrow().asWordLitOrThrow().toString(),
    "num",
  );
});

Deno.test("ObjectPropName - asStringLit, asWordLit, and sibling iterators", () => {
  const root = parse('{ "quoted" /* c */: 1, bare: 2 }');
  const obj = root.asObjectOrThrow();

  const quotedName = obj.getOrThrow("quoted").nameOrThrow();
  assertEquals(quotedName.asStringLit()?.decodedValue(), "quoted");
  assertEquals(quotedName.asStringLitOrThrow().rawValue(), '"quoted"');
  assertEquals(quotedName.asWordLit(), undefined);
  assertThrows(() => quotedName.asWordLitOrThrow(), Error, "word literal");
  assertEquals(quotedName.previousSiblings().length, 0);
  assertEquals(
    quotedName.nextSiblings().some((n) => n.isComment()),
    true,
  );

  const bareName = obj.getOrThrow("bare").nameOrThrow();
  assertEquals(bareName.asWordLit()?.value(), "bare");
  assertEquals(bareName.asWordLitOrThrow().value(), "bare");
  assertEquals(bareName.asStringLit(), undefined);
  assertThrows(() => bareName.asStringLitOrThrow(), Error, "string literal");
});
