#!/usr/bin/env node
// Baca render-config.json di root repo, gabungkan dengan override input
// workflow_dispatch (env INPUT_*). Dipakai trigger push (otomatis) dan
// tombol manual. Output: JSON konfigurasi final ke stdout.
// Dengan --github-output, juga menulis key=value ke $GITHUB_OUTPUT.
import {existsSync, readFileSync, appendFileSync} from "node:fs";

const defaults = {
  composition_id: "Demo",
  total_frames: 90,
  chunks: 8,
  zip_path: "inbox/project.zip",
  zip_url: "",
  props_json: "{}",
};

export function resolveConfig(fileConfig, env) {
  const cfg = {...defaults, ...(fileConfig ?? {})};
  const overrides = {
    composition_id: env.INPUT_COMPOSITION_ID,
    total_frames: env.INPUT_TOTAL_FRAMES,
    chunks: env.INPUT_CHUNKS,
    zip_path: env.INPUT_ZIP_PATH,
    zip_url: env.INPUT_ZIP_URL,
    props_json: env.INPUT_PROPS_JSON,
  };
  for (const [key, value] of Object.entries(overrides)) {
    if (value !== undefined && value !== "") cfg[key] = value;
  }
  cfg.total_frames = Number(cfg.total_frames);
  cfg.chunks = Number(cfg.chunks);
  if (!cfg.composition_id || typeof cfg.composition_id !== "string") {
    throw new Error("composition_id wajib diisi di render-config.json / input workflow.");
  }
  if (!Number.isInteger(cfg.total_frames) || cfg.total_frames < 1) {
    throw new Error(`total_frames harus bilangan bulat >= 1, dapat: ${cfg.total_frames}`);
  }
  if (!Number.isInteger(cfg.chunks) || cfg.chunks < 1 || cfg.chunks > 20) {
    throw new Error(`chunks harus 1-20, dapat: ${cfg.chunks}`);
  }
  if (typeof cfg.props_json !== "string") cfg.props_json = JSON.stringify(cfg.props_json);
  JSON.parse(cfg.props_json); // validasi props JSON valid
  return cfg;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const configPath = process.argv.includes("--config")
    ? process.argv[process.argv.indexOf("--config") + 1]
    : "render-config.json";
  let fileConfig = {};
  if (existsSync(configPath)) {
    try {
      fileConfig = JSON.parse(readFileSync(configPath, "utf8"));
    } catch {
      console.error(`ERROR: ${configPath} bukan JSON valid. Perbaiki isinya lalu push lagi.`);
      process.exit(1);
    }
  }
  try {
    const cfg = resolveConfig(fileConfig, process.env);
    if (process.argv.includes("--github-output") && process.env.GITHUB_OUTPUT) {
      for (const [key, value] of Object.entries(cfg)) {
        appendFileSync(process.env.GITHUB_OUTPUT, `${key}=${value}\n`);
      }
    }
    process.stdout.write(JSON.stringify(cfg) + "\n");
  } catch (err) {
    console.error(`ERROR: ${err.message}`);
    process.exit(1);
  }
}
