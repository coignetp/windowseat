// Run after build-wasm.sh with Node 22. Exercise the built page and real WASM.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";
const html = readFileSync("target/wasm/windowseat.html", "utf8");
const catalog = JSON.parse(readFileSync("target/catalog.json", "utf8"));
const listeners = {},
  controls = {};
for (const [id, names] of Object.entries({
  mode: ["Train", "Walk", "Drive", "Sail", "Cycle", "Lookout"],
  landscape: ["Corridor", "Shore"],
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
    id,
    parentElement: {},
    add(option) {
      this.options.push(option);
      options.push([Number(option.value), option.label]);
    },
    options: options.map(([value]) => ({ value: String(value) })),
    set value(value) { this.selectedIndex = this.options.findIndex(o => o.value === value); },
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
controls.recording = {addEventListener: (_, fn) => (listeners.file = fn)};
controls.seed = { parentElement: {}, max: "4294967295", addEventListener: (_, fn) => (listeners.input = fn) };
controls["seed-label"] = {};
controls["speed-label"] = {};
for (const id of ["share", "fullscreen"]) {
  controls[id] = { addEventListener: (_, fn) => (listeners[id] = fn) };
}
let shared;
const classes = new Set();
controls.scene.classList = { add: name => classes.add(name), remove: name => classes.delete(name) };
const events = { addEventListener: (key, fn) => (listeners[key] = fn) };
const context = vm.createContext({
  window: events,
  URL, URLSearchParams,
  location: new URL("https://example.test/"),
  crypto: { getRandomValues: bytes => bytes.fill(12345) },
  navigator: { clipboard: { writeText: url => (shared = url) } },
  document: { ...events, querySelector: (id) => controls[id.slice(1)] },
  HTMLInputElement: class {},
  Option: class { constructor(label, value) { Object.assign(this, {label, value}); } },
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
const load = () => vm.runInContext(
  "(async()=>{" +
    html.split('<script type="module">')[1].split("</script>")[0] +
    ";globalThis.memory=wasm.memory;})()",
  context,
);
await load();
assert.equal(controls.seed.value, 12345);
draw(2500);
const opening = pixels;
await load();
draw(0);
assert.deepEqual(pixels, opening, "load time advanced the ride");
controls.seed.value = 1984;
listeners.input();
controls.region.selectedIndex = 3;
await listeners.share();
assert.equal(shared, "https://example.test/?seed=1984&region=3&camera=0");
context.location = new URL(shared);
controls.region.selectedIndex = 0;
controls.camera.selectedIndex = 2;
await load();
assert.equal(controls.seed.value, "1984");
assert.equal(controls.region.value, 3);
assert.equal(controls.camera.value, 0);
await listeners.fullscreen();
assert.ok(classes.has("expanded"));
listeners.keydown({ key: "Escape" });
assert.ok(!classes.has("expanded"));
draw(0);
assert.notDeepEqual(opening, pixels);
draw(539500);
const beforePause = pixels;
listeners.pause();
listeners.change();
draw(539520);
const first = pixels;
assert.deepEqual(first, beforePause);
const count = controls.region.options.length;
let size;
for (let i = 0; i < count * 5; i++) {
  if (i === count * 2) size = context.memory.buffer.byteLength;
  listeners.keydown({ key: "g", preventDefault() {} });
  draw(900000 + i * 20);
  assert.equal(controls.region.value, (i + 4) % count);
  if ((i + 4) % count === 3) assert.deepEqual(pixels, first);
  else assert.notDeepEqual(pixels, first);
}
assert.equal(context.memory.buffer.byteLength, size);
controls.seed.value = 1985;
const previous = pixels;
listeners.change();
draw(901000);
assert.notDeepEqual(previous, pixels);
for (let i = 1; i < controls.camera.options.length; i++) {
  const prev = pixels;
  controls.camera.selectedIndex = i;
  listeners.change();
  draw(901000 + i * 20);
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

// Review mode measures completed draws and excludes intentional pauses.
const reports = [];
context.console = { ...console, info: (_, report) => reports.push(report) };
context.location = new URL(shared + "&pacing=3");
await load();
const tick = now => {
  context.performance.now = () => now;
  draw(now);
};
tick(0);
tick(17);
listeners.pause();
context.performance.now = () => 1016;
listeners.pause();
tick(1032);
tick(1082);
tick(1099);
tick(1116);
assert.equal(reports.length, 1);
assert.deepEqual({ ...reports[0] }, {
  count: 3, p50Ms: 17, p95Ms: 50, maxMs: 50, journeySeconds: 0.083,
});
await listeners.share();
assert.ok(!new URL(shared).searchParams.has("pacing"));

// Full width seeds, new presets and loading a native replay without JS number conversion.
context.location = new URL("https://example.test/?seed=18446744073709551615&mode=5&landscape=1&camera=4");
await load();
tick(0);
const lookout = pixels;
assert.equal(controls.mode.value, 5);
assert.ok(controls.mode.options[0].disabled);
await listeners.share();
assert.equal(new URL(shared).searchParams.get("seed"), "18446744073709551615");
tick(30000);
assert.notDeepEqual(lookout, pixels);
controls.mode.selectedIndex = 4;
listeners.change({target: controls.mode});
tick(30017);
assert.equal(controls.camera.value, 2);
const cycling = pixels;
const bytes = Buffer.from(JSON.stringify({
  schema: 1, generation: 3, inputs: [],
  initial: {seed: 0, region: "cyberpunk", landscape: "shore", mode: "cycle",
    minutes: 1050, weather: "auto", camera: "driver", elapsed: 30.017, still: false}
}).replace('"seed":0', '"seed":18446744073709551615'));
controls.recording.files = [{name: "cycle.json", size: bytes.length, arrayBuffer: async () => bytes}];
await listeners.file();
tick(31000);
assert.deepEqual(pixels, cycling);

// Count completed canvas writes, including input-driven redraw requests.
for (const hz of [60, 120, 144, 240]) {
  context.location = new URL("https://example.test/");
  await load();
  let writes = 0;
  for (let i = 0; i < hz; i++) {
    const previous = pixels;
    listeners.change();
    tick(i * 1000 / hz);
    if (pixels !== previous) writes++;
  }
  assert.equal(writes, 60, hz + " Hz display");
}
