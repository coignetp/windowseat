// Run after build-wasm.sh with Node 22. Exercise the built page and real WASM.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";
const html = readFileSync("target/wasm/windowseat.html", "utf8");
const catalog = JSON.parse(readFileSync("target/catalog.json", "utf8"));
const listeners = {},
  controls = {};
for (const [id, names] of Object.entries({
  region: ["Komorebi", "Alpine", "Nordlys", "Cyberpunk"],
  camera: ["Window", "Carriage", "Driver", "Exterior", "Landscape", "Director"],
})) {
  const select = html.split('id="' + id + '">')[1].split("</select>")[0];
  const options = [
    ...select.matchAll(/<option value="(\d+)">(.*?)<\/option>/g),
  ].map((m) => [+m[1], m[2]]);
  assert.deepEqual(
    options.slice(0, names.length),
    names.map((n, i) => [i, n]),
  );
  assert.deepEqual(
    options,
    catalog[id].map((x) => [x.id, x.label]),
  );
  controls[id] = {
    options,
    selectedIndex: 0,
    get value() {
      return options[this.selectedIndex][0];
    },
  };
}
let draw, pixels;
controls.scene = {
  width: 480,
  height: 270,
  getContext: () => ({
    createImageData: (w, h) => ({ data: new Uint8ClampedArray(w * h * 4) }),
    putImageData: (image) => (pixels = image.data.slice()),
  }),
};
controls.pause = { addEventListener: (_, fn) => (listeners.pause = fn) };
controls.status = {};
controls.seed = { value: 1984 };
const events = { addEventListener: (key, fn) => (listeners[key] = fn) };
const context = vm.createContext({
  window: events,
  document: { ...events, querySelector: (id) => controls[id.slice(1)] },
  HTMLInputElement: class {},
  performance: { now: () => 539900 },
  console,
  ImageData: class {
    constructor(bytes) {
      this.bytes = bytes;
    }
  },
  requestAnimationFrame: (fn) => (draw = fn),
  fetch: async (url) =>
    new Response(
      readFileSync(new URL("../target/wasm/" + url, import.meta.url)),
      { headers: { "Content-Type": "application/wasm" } },
    ),
});
await vm.runInContext(
  "(async()=>{" +
    html.split('<script type="module">')[1].split("</script>")[0] +
    ";globalThis.memory=wasm.memory;})()",
  context,
);
controls.region.selectedIndex = 3;
draw(539500);
const beforePause = pixels;
listeners.pause();
listeners.change();
draw(0);
const first = pixels;
assert.deepEqual(first, beforePause);
const count = controls.region.options.length;
let size;
for (let i = 0; i < count * 5; i++) {
  if (i === count * 2) size = context.memory.buffer.byteLength;
  listeners.keydown({ key: "g", preventDefault() {} });
  draw(900000 + i);
  assert.equal(controls.region.value, (i + 4) % count);
  if ((i + 4) % count === 3) assert.deepEqual(pixels, first);
  else assert.notDeepEqual(pixels, first);
}
assert.equal(context.memory.buffer.byteLength, size);
controls.seed.value = 1985;
const previous = pixels;
listeners.change();
draw(0);
assert.notDeepEqual(previous, pixels);
for (let i = 1; i < controls.camera.options.length; i++) {
  const prev = pixels;
  controls.camera.selectedIndex = i;
  listeners.change();
  draw(0);
  assert.notEqual(prev, pixels); // Director may select the preceding camera.
  if (i < 5) assert.notDeepEqual(prev, pixels);
}

// A second pause before the next animation frame must freeze the displayed instant.
context.performance.now = () => 910000;
listeners.pause();
context.performance.now = () => 910005;
listeners.pause();
listeners.change();
const frozen = pixels;
draw(910010);
assert.ok(Buffer.from(frozen).equals(Buffer.from(pixels)), "rapid pause rewound the ride");
