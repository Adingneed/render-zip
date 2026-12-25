import assert from "node:assert";
import { planChunks } from "./plan-chunks.mjs";

function checkCoverage(total, chunks) {
  const plan = planChunks(total, chunks);
  assert.equal(plan[0].start, 0, "mulai dari 0");
  assert.equal(plan[plan.length - 1].end, total - 1, "berakhir di total-1");
  let sum = 0;
  for (let i = 0; i < plan.length; i++) {
    assert.equal(plan[i].frames, plan[i].end - plan[i].start + 1);
    if (i > 0) assert.equal(plan[i].start, plan[i - 1].end + 1, "tanpa celah");
    sum += plan[i].frames;
  }
  assert.equal(sum, total, "total frame tertutup semua");
  return plan;
}

// 1800 frame / 8 chunk = 225 rata
let p = checkCoverage(1800, 8);
assert.equal(p.length, 8);
assert.ok(p.every((c) => c.frames === 225));

// 90 / 8 = 12,12,11,11,11,11,11,11
p = checkCoverage(90, 8);
assert.deepEqual(p.map((c) => c.frames), [12, 12, 11, 11, 11, 11, 11, 11]);

// total < chunks: chunk dibatasi total, tiap chunk 1 frame
p = checkCoverage(3, 8);
assert.equal(p.length, 3);
assert.ok(p.every((c) => c.frames === 1));

// total = 1
p = checkCoverage(1, 8);
assert.deepEqual(p, [{ index: 0, start: 0, end: 0, frames: 1 }]);

// chunks = 1
p = checkCoverage(1800, 1);
assert.equal(p.length, 1);
assert.equal(p[0].end, 1799);

// input tidak valid harus error
assert.throws(() => planChunks(0, 8));
assert.throws(() => planChunks(90, 0));
assert.throws(() => planChunks("abc", 8));

console.log("plan-chunks: semua test PASS");
