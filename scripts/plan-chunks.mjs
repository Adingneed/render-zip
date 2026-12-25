#!/usr/bin/env node
// Hitung rentang frame inklusif per chunk render.
// Contoh: total 1800, chunks 8 -> 8 rentang yang menutup 0..1799 tanpa celah/tumpang tindih.

export function planChunks(totalFrames, requestedChunks) {
  const total = Number(totalFrames);
  const requested = Number(requestedChunks);
  if (!Number.isInteger(total) || total < 1) {
    throw new Error(`total_frames harus bilangan bulat >= 1, dapat: ${totalFrames}`);
  }
  if (!Number.isInteger(requested) || requested < 1) {
    throw new Error(`chunks harus bilangan bulat >= 1, dapat: ${requestedChunks}`);
  }
  const chunks = Math.min(requested, total);
  const base = Math.floor(total / chunks);
  const remainder = total % chunks;
  const plan = [];
  let start = 0;
  for (let i = 0; i < chunks; i++) {
    const size = base + (i < remainder ? 1 : 0);
    const end = start + size - 1;
    plan.push({ index: i, start, end, frames: size });
    start = end + 1;
  }
  return plan;
}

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

if (import.meta.url === `file://${process.argv[1]}`) {
  const args = parseArgs(process.argv.slice(2));
  try {
    const plan = planChunks(args.total, args.chunks ?? 8);
    // Format matrix GitHub Actions: {"include":[...]}
    process.stdout.write(JSON.stringify({ include: plan }) + "\n");
  } catch (err) {
    console.error(`ERROR: ${err.message}`);
    process.exit(1);
  }
}
