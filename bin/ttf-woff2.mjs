#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { performance } from "node:perf_hooks";
import { convertFile, inspectFont, ttfToWoff2 } from "../src/index.mjs";

const PKG_JSON = JSON.parse(
  fs.readFileSync(new URL("../package.json", import.meta.url), "utf8"),
);

function printHelp() {
  console.error(`\
ttf-woff2 v${PKG_JSON.version} — Pure-Rust WASM TTF/OTF to WOFF2 converter (Brotli Q11 + SIMD128)

USAGE:
  ttf-woff2 <input.ttf|dir|-> [output.woff2|-] [options]
  ttf-woff2 convert <input.ttf|dir|-> [output.woff2|-] [options]
  ttf-woff2 inspect <input.ttf|-> [--json]

OPTIONS:
  -o, --output <path|->   Output file path (use '-' for stdout)
  -d, --out-dir <dir>     Output directory for single or batch file/directory inputs
      --json              Output metadata as JSON (for 'inspect')
      --quiet             Suppress conversion status output
  -v, --version           Show version
  -h, --help              Show this help message

EXAMPLES:
  ttf-woff2 Lato-Regular.ttf
  ttf-woff2 Lato-Regular.ttf dist/Lato-Regular.woff2
  ttf-woff2 samples/*.ttf -d dist/fonts
  ttf-woff2 samples/ -d dist/fonts
  ttf-woff2 - - < Lato-Regular.ttf > Lato-Regular.woff2
  ttf-woff2 inspect PlayfairDisplay-Variable.ttf --json`);
}

function readAllStdin() {
  return fs.readFileSync(0);
}

function formatBytes(n) {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KiB`;
  return `${(n / (1024 * 1024)).toFixed(2)} MiB`;
}

function isFontFile(filePath) {
  const ext = path.extname(filePath).toLowerCase();
  return ext === ".ttf" || ext === ".otf";
}

function parseArgs(argv) {
  let command = "convert";
  const rest = [...argv];
  if (rest[0] === "convert" || rest[0] === "inspect") {
    command = rest.shift();
  }

  let output = null;
  let outDir = null;
  let json = false;
  let quiet = false;
  let help = false;
  let version = false;
  const positional = [];

  for (let i = 0; i < rest.length; i++) {
    const arg = rest[i];
    if (arg === "-h" || arg === "--help") {
      help = true;
    } else if (arg === "-v" || arg === "--version") {
      version = true;
    } else if (arg === "--json") {
      json = true;
    } else if (arg === "--quiet") {
      quiet = true;
    } else if (arg === "-o" || arg === "--output") {
      if (i + 1 >= rest.length) throw new Error(`Missing value after ${arg}`);
      output = rest[++i];
    } else if (arg.startsWith("--output=")) {
      output = arg.slice("--output=".length);
    } else if (arg === "-d" || arg === "--out-dir") {
      if (i + 1 >= rest.length) throw new Error(`Missing value after ${arg}`);
      outDir = rest[++i];
    } else if (arg.startsWith("--out-dir=")) {
      outDir = arg.slice("--out-dir=".length);
    } else if (arg !== "-" && arg.startsWith("-")) {
      throw new Error(`Unknown option: ${arg}`);
    } else {
      positional.push(arg);
    }
  }

  return { command, output, outDir, json, quiet, help, version, positional };
}

function runInspect(opts) {
  if (opts.positional.length !== 1) {
    throw new Error("Usage: ttf-woff2 inspect <input.ttf|-> [--json]");
  }
  const inputArg = opts.positional[0];
  const bytes = inputArg === "-" ? readAllStdin() : fs.readFileSync(inputArg);
  const info = inspectFont(bytes);

  if (opts.json) {
    process.stdout.write(`${JSON.stringify(info, null, 2)}\n`);
    return;
  }

  const flags = [];
  if (info.is_variable) flags.push("Variable");
  if (info.is_monospaced) flags.push("Monospace");
  if (info.is_bold) flags.push("Bold");
  if (info.is_italic) flags.push("Italic");
  if (flags.length === 0) flags.push("Regular");

  console.log(`Family:       ${info.family_name}`);
  console.log(`Subfamily:    ${info.subfamily_name}`);
  console.log(`Full Name:    ${info.full_name}`);
  console.log(`Format:       ${info.format}`);
  console.log(`Version:      ${info.version}`);
  console.log(`File Size:    ${info.file_size} B (${formatBytes(info.file_size)})`);
  console.log(`Glyphs:       ${info.glyph_count}`);
  console.log(`UPEM:         ${info.units_per_em}`);
  console.log(`Metrics:      asc=${info.ascender}, desc=${info.descender}, gap=${info.line_gap}`);
  console.log(`Weight/Flags: ${info.weight} (${flags.join(", ")})`);
  if (info.variation_axes?.length) {
    const axes = info.variation_axes
      .map((a) => `${a.tag} [${a.min_value}..${a.default_value}..${a.max_value}]`)
      .join(", ");
    console.log(`Axes:         ${axes}`);
  }
}

function runConvert(opts) {
  if (opts.positional.length === 0) {
    throw new Error("No input files provided. Run with --help for usage.");
  }

  let inputs = opts.positional;
  let explicitOutput = opts.output;

  if (
    !explicitOutput &&
    !opts.outDir &&
    inputs.length === 2 &&
    (inputs[1] === "-" || inputs[1].toLowerCase().endsWith(".woff2"))
  ) {
    explicitOutput = inputs[1];
    inputs = [inputs[0]];
  }

  // Handle stdin ('-') mode
  if (inputs.length === 1 && inputs[0] === "-") {
    if (opts.outDir) {
      throw new Error("--out-dir cannot be used with stdin ('-') unless -o is specified");
    }
    const inputBuf = readAllStdin();
    const t0 = performance.now();
    const woff2 = ttfToWoff2(inputBuf);
    const elapsedMs = performance.now() - t0;
    const outTarget = explicitOutput || "-";
    const savedBytes = inputBuf.length - woff2.length;
    const savedPct = inputBuf.length > 0 ? (savedBytes / inputBuf.length) * 100 : 0;

    if (outTarget === "-") {
      fs.writeFileSync(1, woff2);
      if (!opts.quiet) {
        console.error(
          `stdin -> stdout: ${inputBuf.length} B -> ${woff2.length} B (${savedPct.toFixed(1)}% saved, ${elapsedMs.toFixed(1)} ms)`,
        );
      }
    } else {
      const parent = path.dirname(outTarget);
      if (parent && parent !== ".") fs.mkdirSync(parent, { recursive: true });
      fs.writeFileSync(outTarget, woff2);
      if (!opts.quiet) {
        console.log(
          `stdin -> ${outTarget}: ${inputBuf.length} B -> ${woff2.length} B (${savedPct.toFixed(1)}% saved, ${elapsedMs.toFixed(1)} ms)`,
        );
      }
    }
    return;
  }

  // Expand directory arguments into .ttf/.otf files
  const files = [];
  for (const target of inputs) {
    if (target === "-") {
      throw new Error("Stdin ('-') cannot be combined with multiple inputs");
    }
    const st = fs.statSync(target);
    if (st.isDirectory()) {
      const entries = fs.readdirSync(target, { withFileTypes: true });
      const dirFonts = entries
        .filter((e) => e.isFile() && isFontFile(e.name))
        .map((e) => path.join(target, e.name))
        .sort();
      files.push(...dirFonts);
    } else {
      files.push(target);
    }
  }

  if (files.length === 0) {
    throw new Error("No .ttf or .otf files found to convert.");
  }

  if (explicitOutput && files.length > 1) {
    throw new Error("-o/--output applies to a single input file; use -d/--out-dir for batch conversion.");
  }

  if (explicitOutput === "-") {
    const inputBuf = fs.readFileSync(files[0]);
    const t0 = performance.now();
    const woff2 = ttfToWoff2(inputBuf);
    const elapsedMs = performance.now() - t0;
    const savedPct = inputBuf.length > 0 ? ((inputBuf.length - woff2.length) / inputBuf.length) * 100 : 0;
    fs.writeFileSync(1, woff2);
    if (!opts.quiet) {
      console.error(
        `${files[0]} -> stdout: ${inputBuf.length} B -> ${woff2.length} B (${savedPct.toFixed(1)}% saved, ${elapsedMs.toFixed(1)} ms)`,
      );
    }
    return;
  }

  let totalIn = 0;
  let totalOut = 0;
  let totalMs = 0;

  for (const file of files) {
    let dest = explicitOutput;
    if (!dest && opts.outDir) {
      const stem = path.parse(file).name;
      dest = path.join(opts.outDir, `${stem}.woff2`);
    }
    const res = convertFile(file, dest);
    totalIn += res.inputBytes;
    totalOut += res.outputBytes;
    totalMs += res.elapsedMs;
    if (!opts.quiet) {
      console.log(
        `${res.inputPath} -> ${res.outputPath} (${res.inputBytes} B -> ${res.outputBytes} B, ${res.savedPercent.toFixed(1)}% saved, ${res.elapsedMs.toFixed(1)} ms)`,
      );
    }
  }

  if (files.length > 1 && !opts.quiet) {
    const totalSavedPct = totalIn > 0 ? ((totalIn - totalOut) / totalIn) * 100 : 0;
    console.log(
      `Done: ${files.length} files (${formatBytes(totalIn)} -> ${formatBytes(totalOut)}, ${totalSavedPct.toFixed(1)}% saved, ${totalMs.toFixed(1)} ms total)`,
    );
  }
}

try {
  const opts = parseArgs(process.argv.slice(2));
  if (opts.version) {
    console.log(PKG_JSON.version);
    process.exit(0);
  }
  if (opts.help || (opts.command === "convert" && opts.positional.length === 0)) {
    printHelp();
    process.exit(opts.help ? 0 : 1);
  }

  if (opts.command === "inspect") {
    runInspect(opts);
  } else {
    runConvert(opts);
  }
} catch (err) {
  console.error(`Error: ${err?.message || err}`);
  process.exit(1);
}
