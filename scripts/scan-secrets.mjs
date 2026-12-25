#!/usr/bin/env node
// Scan zip project sebelum diekstrak/dijalankan: tolak file secret dan pola API key.
// Repo publik = isi zip terlihat siapa saja. Script ini TIDAK mencetak nilai secret,
// hanya nama file dan jenis pola yang ketemu.
// Pemakaian: node scripts/scan-secrets.mjs --zip inbox/project.zip
import {execFileSync} from "node:child_process";
import {existsSync} from "node:fs";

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

const args = parseArgs(process.argv.slice(2));
const zipPath = args.zip;
if (!zipPath || !existsSync(zipPath)) {
  console.error(`ERROR: zip tidak ketemu: ${zipPath ?? "(--zip kosong)"}`);
  process.exit(1);
}

let entries;
try {
  entries = execFileSync("unzip", ["-Z1", zipPath], {encoding: "utf8"})
    .split("\n")
    .filter(Boolean);
} catch {
  console.error(`ERROR: ${zipPath} bukan zip yang valid.`);
  process.exit(1);
}

const findings = [];

// 1. Nama file mencurigakan
const suspiciousName = [
  {re: /(^|\/)\.env(\..*)?$/i, label: "file .env"},
  {re: /\.pem$/i, label: "file kunci .pem"},
  {re: /\.key$/i, label: "file kunci .key"},
  {re: /(^|\/)id_rsa/i, label: "kunci SSH id_rsa"},
  {re: /(^|\/)id_ed25519/i, label: "kunci SSH id_ed25519"},
  {re: /credentials/i, label: "file credentials"},
  {re: /(^|\/)service-account.*\.json$/i, label: "service account JSON"},
  {re: /\.p12$/i, label: "file sertifikat .p12"},
];
const allowedExample = /\.(example|sample|template)$/i;

for (const entry of entries) {
  if (entry.endsWith("/")) continue;
  if (allowedExample.test(entry)) continue; // .env.example aman (tanpa nilai asli)
  for (const {re, label} of suspiciousName) {
    if (re.test(entry)) findings.push(`${entry} (${label})`);
  }
}

// 2. Pola API key umum di file teks kecil (<256KB)
const secretPatterns = [
  {re: /-----BEGIN [A-Z ]*PRIVATE KEY-----/, label: "private key"},
  {re: /\bsk-[A-Za-z0-9_-]{20,}\b/, label: "API key gaya sk-"},
  {re: /\bghp_[A-Za-z0-9]{30,}\b/, label: "token GitHub ghp_"},
  {re: /\bgithub_pat_[A-Za-z0-9_]{30,}\b/, label: "token GitHub PAT"},
  {re: /\bAKIA[0-9A-Z]{16}\b/, label: "AWS access key"},
  {re: /\bAIza[0-9A-Za-z_-]{30,}\b/, label: "Google API key"},
  {re: /\bxox[baprs]-[A-Za-z0-9-]{10,}\b/, label: "token Slack"},
  {re: /\b(api[_-]?key|secret|token|password)\s*[:=]\s*["'][A-Za-z0-9_\-./+]{16,}["']/i, label: "kredensial hardcoded"},
];
const textExt = /\.(ts|tsx|js|jsx|mjs|cjs|json|md|txt|yml|yaml|toml|ini|cfg|sh|py|html|css)$/i;

for (const entry of entries) {
  if (entry.endsWith("/") || !textExt.test(entry)) continue;
  if (entry.includes("node_modules/")) continue;
  let content;
  try {
    content = execFileSync("unzip", ["-p", zipPath, entry], {
      encoding: "utf8",
      maxBuffer: 256 * 1024,
    });
  } catch {
    continue; // file >256KB atau biner: lewati
  }
  for (const {re, label} of secretPatterns) {
    if (re.test(content)) findings.push(`${entry} (pola ${label})`);
  }
}

if (findings.length > 0) {
  console.error("RENDER DIBATALKAN DEMI KEAMANAN.");
  console.error("Di dalam zip ketemu file/pola yang mirip secret:");
  for (const f of findings) console.error(`  - ${f}`);
  console.error(
    "Repo ini PUBLIK: siapa saja bisa melihat isi zip kamu. " +
      "Hapus file secret dari zip (jangan upload .env, API key, token, atau kunci apa pun), " +
      "zip ulang project-nya, lalu upload dan render lagi. " +
      "Kalau secret itu sudah terlanjur ter-upload ke repo publik, anggap bocor: segera ganti/revoke key-nya."
  );
  process.exit(1);
}

console.log(`Scan secret bersih: ${entries.length} entri zip, tidak ada file/pola secret.`);
