#!/usr/bin/env node
// Siapkan project dari zip: validasi anti zip-slip, unzip, cari root package.json.
// Pemakaian: node scripts/prepare-project.mjs --zip inbox/project.zip --out work/project
// Output stdout: path root project (baris terakhir). Error bahasa Indonesia, exit 1.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

function parseArgs(argv) {
  const args = {};
  for (let i = 0; i < argv.length; i++) {
    if (argv[i].startsWith("--")) {
      args[argv[i].slice(2)] = argv[i + 1];
      i++;
    }
  }
  return args;
}

function fail(msg) {
  console.error(`ERROR: ${msg}`);
  process.exit(1);
}

const args = parseArgs(process.argv.slice(2));
const zipPath = args.zip;
const outDir = resolve(args.out ?? "work/project");
if (!zipPath) fail("argumen --zip wajib diisi, contoh: --zip inbox/project.zip");
if (!existsSync(zipPath)) {
  fail(
    `file zip tidak ketemu: ${zipPath}. ` +
      `Upload dulu zip project kamu ke folder inbox/ di repo (Add file > Upload files), ` +
      `atau isi input zip_url dengan link publik langsung ke file .zip.`
  );
}

// 1. Daftar isi zip + cek zip-slip (path absolut / ../ yang keluar folder tujuan)
let listing;
try {
  listing = execFileSync("unzip", ["-Z1", zipPath], { encoding: "utf8" });
} catch {
  fail(`file ${zipPath} bukan zip yang valid atau rusak. Zip ulang project kamu lalu upload lagi.`);
}
const entries = listing.split("\n").filter(Boolean);
if (entries.length === 0) fail(`zip ${zipPath} kosong, tidak ada isinya.`);
for (const entry of entries) {
  const normalized = entry.replace(/\\/g, "/");
  if (
    normalized.startsWith("/") ||
    normalized.split("/").includes("..") ||
    /^[a-zA-Z]:/.test(normalized)
  ) {
    fail(`zip ditolak demi keamanan: ada entri path berbahaya "${entry}" (zip-slip).`);
  }
}

// 2. Unzip
mkdirSync(outDir, { recursive: true });
execFileSync("unzip", ["-q", "-o", resolve(zipPath), "-d", outDir], { stdio: "inherit" });

// 3. Cari root project: package.json paling dangkal, abaikan node_modules
function findPackageJson(dir, depth) {
  if (depth > 4) return null;
  let entriesHere;
  try {
    entriesHere = readdirSync(dir);
  } catch {
    return null;
  }
  if (entriesHere.includes("package.json")) return dir;
  const subdirs = entriesHere
    .filter((name) => name !== "node_modules" && !name.startsWith("."))
    .map((name) => join(dir, name))
    .filter((p) => {
      try {
        return statSync(p).isDirectory();
      } catch {
        return false;
      }
    });
  for (const sub of subdirs) {
    const found = findPackageJson(sub, depth + 1);
    if (found) return found;
  }
  return null;
}

const root = findPackageJson(outDir, 0);
if (!root) {
  fail(
    "package.json tidak ketemu di dalam zip. Pastikan zip berisi project Remotion " +
      "(ada package.json di root project atau satu folder di dalamnya), bukan cuma file video/aset."
  );
}

console.error(`Project siap di: ${root}`);
process.stdout.write(root + "\n");
