// Reads the data packs of data/ the same way the command line does (core: read_dir_texts):
// every folder with a pack.toml; its files LICENSE, *.csv, *.toml and *.md as text.
// Result: { "<pack id>": { "<file name>": "<text>" } }. Order does not matter – the engine sorts.
// Used by web/build.mjs (packs built into the page) and crates/wasm/check.mjs (equality check).

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import path from "node:path";

export function readPacks(dataDir) {
  const packs = {};
  if (!existsSync(dataDir)) return packs;
  for (const folder of readdirSync(dataDir)) {
    const dir = path.join(dataDir, folder);
    if (!statSync(dir).isDirectory() || !existsSync(path.join(dir, "pack.toml"))) continue;
    const files = {};
    for (const name of readdirSync(dir)) {
      const wanted = name === "LICENSE" || /\.(csv|toml|md)$/.test(name);
      if (wanted && statSync(path.join(dir, name)).isFile()) files[name] = readFileSync(path.join(dir, name), "utf8");
    }
    packs[folder] = files;
  }
  return packs;
}

// Reads the model files of models/ the same way the command line does (core: models::read_dir):
// every *.toml file. Result: { "<name without .toml>": "<text>" } (docs/model_files.md).
export function readModels(modelsDir) {
  const models = {};
  if (!existsSync(modelsDir)) return models;
  for (const name of readdirSync(modelsDir)) {
    const file = path.join(modelsDir, name);
    if (name.endsWith(".toml") && statSync(file).isFile()) models[name.slice(0, -5)] = readFileSync(file, "utf8");
  }
  return models;
}
