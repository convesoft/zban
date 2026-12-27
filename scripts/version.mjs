#!/usr/bin/env node
// The version of zban is in two places: Blood reads it from src/package.blood, and the program
// prints the constant in src/command.blood.
//
//   node scripts/version.mjs           prints it, or fails if the two differ
//   node scripts/version.mjs VERSION   writes VERSION to both

import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const places = [
  ["src/package.blood", /^( {4}version: ")([^"]*)(")$/m],
  ["src/command.blood", /^(priv const VERSION: str = ")([^"]*)(")$/m],
];
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const read = (file) => readFileSync(path.join(root, file), "utf8");

export function readVersion() {
  const found = places.map(([file, pattern]) => {
    const version = read(file).match(pattern)?.[2];
    if (!version) throw new Error(`${file} declares no version where scripts/version.mjs looks`);
    return { file, version };
  });
  if (found.some(({ version }) => version !== found[0].version)) {
    const list = found.map(({ file, version }) => `${version} in ${file}`).join(", ");
    throw new Error(`the version of zban differs: ${list}`);
  }
  return found[0].version;
}

function writeVersion(version) {
  if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version)) throw new Error(`not a version: ${version}`);
  for (const [file, pattern] of places) {
    const text = read(file).replace(pattern, (_, before, _old, after) => before + version + after);
    writeFileSync(path.join(root, file), text);
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const [version] = process.argv.slice(2);
    if (version === undefined) console.log(readVersion());
    else writeVersion(version);
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
