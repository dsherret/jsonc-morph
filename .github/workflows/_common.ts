import { step } from "gagen";

export const checkout = step({
  uses: "actions/checkout@v7",
});

export const setupDeno = step({
  uses: "denoland/setup-deno@v2",
  with: {
    "deno-version": "canary",
  },
});

export const setupNode = step({
  uses: "actions/setup-node@v7",
  with: {
    "node-version": "24.x",
  },
});

export const build = step.dependsOn(checkout, setupDeno)({
  name: "build",
  run: "deno task build",
});

export const rustChecks = step.dependsOn(checkout)({
  name: "rust checks",
  run: [
    "cargo fmt --check",
    "cargo clippy --target wasm32-unknown-unknown -- -D warnings",
    "cargo test --lib",
  ].join("\n"),
});

export const fmt = step.dependsOn(checkout, setupDeno)({
  name: "fmt",
  run: "deno fmt --check",
});

export const lint = step.dependsOn(checkout, setupDeno)({
  name: "lint",
  run: "deno lint",
});

export const checkScripts = step.dependsOn(checkout, setupDeno)({
  name: "check scripts",
  run: "deno check scripts/*.ts",
});

export const lintCi = step.dependsOn(checkout, setupDeno)({
  name: "lint ci",
  run: "deno run -A gagen --lint",
});

export const test = step.dependsOn(build)({
  name: "test",
  run: "deno test -P",
});

export const npmTypes = step.dependsOn(checkout, setupDeno)({
  name: "npm types",
  run: "deno task check:npm-types",
});
