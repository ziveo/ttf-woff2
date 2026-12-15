import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  convertFile,
  inspectFont,
  renderGlyphSvg,
  resolveOutputPath,
  ttfToWoff2,
} from "../src/index.mjs";

const PKG_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const BIN_PATH = path.join(PKG_ROOT, "bin/ttf-woff2.mjs");
const JET_PATH = path.join(PKG_ROOT, "demo/samples/JetBrainsMono-Variable.ttf");

test("ttfToWoff2, inspectFont, and renderGlyphSvg work on TTF bytes", () => {
  const ttf = fs.readFileSync(JET_PATH);
  const woff2 = ttfToWoff2(ttf);
  assert.ok(Buffer.isBuffer(woff2));
  assert.equal(woff2.subarray(0, 4).toString("ascii"), "wOF2");
  assert.equal(woff2.length, 70648);

  const info = inspectFont(ttf);
  assert.equal(info.family_name, "JetBrains Mono");
  assert.equal(info.is_variable, true);

  const svg = renderGlyphSvg(ttf, "A");
  assert.ok(svg.svg_path.length > 0);
  assert.ok(svg.advance_width > 0);
});

test("convertFile and CLI convert/pipe/inspect modes produce valid WOFF2", () => {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "ttf-woff2-test-"));
  try {
    assert.equal(resolveOutputPath("a/b/Font.ttf"), path.join("a/b", "Font.woff2"));

    const outApi = path.join(tmpDir, "api.woff2");
    const stats = convertFile(JET_PATH, outApi);
    assert.equal(stats.outputBytes, 70648);
    assert.equal(fs.readFileSync(outApi).subarray(0, 4).toString("ascii"), "wOF2");

    const outCli = path.join(tmpDir, "cli.woff2");
    execFileSync(process.execPath, [BIN_PATH, JET_PATH, "-o", outCli, "--quiet"]);
    assert.equal(fs.readFileSync(outCli).length, 70648);

    const piped = execFileSync(process.execPath, [BIN_PATH, "-", "-", "--quiet"], {
      input: fs.readFileSync(JET_PATH),
    });
    assert.equal(piped.length, 70648);
    assert.equal(piped.subarray(0, 4).toString("ascii"), "wOF2");

    const inspected = execFileSync(
      process.execPath,
      [BIN_PATH, "inspect", JET_PATH, "--json"],
      { encoding: "utf8" },
    );
    assert.equal(JSON.parse(inspected).family_name, "JetBrains Mono");
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});
