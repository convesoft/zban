#!/usr/bin/env node
// The version of zban is in two places: Blood reads it from src/package.blood, and the program
// prints the constant in src/command.blood. Prints it, or fails if the two differ.

import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const places = [
  ["src/package.blood", /^( {4}version: ")([^"]*)(")$/m],
  ["src/command.blood", /^(priv const VERSION: str = ")([^"]*)(")$/m],
];
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const readFromDisk = (file) => readFileSync(path.join(root, file), "utf8");

// `read` returns the text of a path from the root of the repository.
export function readVersion(read = readFromDisk) {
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

export function writeVersion(version, read, write) {
  for (const [file, pattern] of places) {
    write(file, read(file).replace(pattern, (_, before, _old, after) => before + version + after));
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    console.log(readVersion());
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
