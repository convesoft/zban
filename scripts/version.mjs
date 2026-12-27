#!/usr/bin/env node
// The version of zban is in two places: Blood reads it from src/package.blood, and the program
// prints the constant in src/command.blood.
//
//   node scripts/version.mjs           prints it, or fails if the two differ or it is invalid
//   node scripts/version.mjs VERSION   writes VERSION to both, if it is valid

import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const places = [
  ["src/package.blood", /^( {4}version: ")([^"]*)(")$/m],
  ["src/command.blood", /^(priv const VERSION: str = ")([^"]*)(")$/m],
];
// A semantic version without build metadata.
const number = "(0|[1-9][0-9]*)";
const word = `(${number}|[0-9]*[A-Za-z-][0-9A-Za-z-]*)`;
const valid = new RegExp(`^${number}\\.${number}\\.${number}(-${word}(\\.${word})*)?$`);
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
  return check(found[0].version);
}

function check(version) {
  if (!valid.test(version)) throw new Error(`not a version: ${version}`);
  return version;
}

function writeVersion(version) {
  check(version);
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
