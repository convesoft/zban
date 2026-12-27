#!/usr/bin/env node

import { chmod, copyFile, cp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { readVersion } from "./version.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

// Matches ADR-BLOOD-BINARY and ADR-NPM-DISTRIBUTION. Linux binaries are
// statically linked with musl and run on both glibc and musl distributions, so
// no `libc` restriction is declared.
const targets = new Map([
  [
    "x86_64-unknown-linux-musl",
    { name: "@convesoft/zban-linux-x64", os: ["linux"], cpu: ["x64"] },
  ],
  [
    "aarch64-unknown-linux-musl",
    { name: "@convesoft/zban-linux-arm64", os: ["linux"], cpu: ["arm64"] },
  ],
  [
    "aarch64-apple-darwin",
    { name: "@convesoft/zban-darwin-arm64", os: ["darwin"], cpu: ["arm64"] },
  ],
  [
    "x86_64-apple-darwin",
    { name: "@convesoft/zban-darwin-x64", os: ["darwin"], cpu: ["x64"] },
  ],
]);

const version = readVersion();
// The version of the root package.json has no meaning.
const { description, license, repository, homepage } = JSON.parse(
  await readFile(path.join(root, "package.json"), "utf8"),
);

if (!description || !license || !repository || !homepage) {
  throw new Error("package.json must declare description, license, repository and homepage");
}

function manifest(name, pkgDescription) {
  return {
    name,
    version,
    description: pkgDescription,
    license,
    repository,
    homepage,
    publishConfig: { access: "public" },
  };
}

async function prepareDir(output, name) {
  const directory = path.join(path.resolve(output), name.replace("@convesoft/", ""));
  await rm(directory, { recursive: true, force: true });
  await mkdir(path.join(directory, "bin"), { recursive: true });
  await Promise.all(
    ["README.md", "LICENSE-MIT", "LICENSE-APACHE"].map((file) =>
      copyFile(path.join(root, file), path.join(directory, file)),
    ),
  );
  return directory;
}

async function writeManifest(directory, value) {
  await writeFile(path.join(directory, "package.json"), `${JSON.stringify(value, null, 2)}\n`);
  process.stdout.write(`${directory}\n`);
}

const [command, ...args] = process.argv.slice(2);

if (command === "main" && args.length === 1) {
  const name = "@convesoft/zban";
  const directory = await prepareDir(args[0], name);
  const binPath = path.join(directory, "bin/zban.cjs");
  await copyFile(path.join(root, "npm/zban.cjs"), binPath);
  await chmod(binPath, 0o755);
  // The documentation of this version ships whole, in the main package only
  // (ADR-NPM-DISTRIBUTION).
  await cp(path.join(root, "docs"), path.join(directory, "docs"), { recursive: true });
  await writeManifest(directory, {
    ...manifest(name, description),
    bin: { zban: "bin/zban.cjs" },
    engines: { node: ">=18" },
    optionalDependencies: Object.fromEntries(
      [...targets.values()].map(({ name: pkgName }) => [pkgName, version]),
    ),
    files: ["bin/zban.cjs", "docs/", "README.md", "LICENSE-MIT", "LICENSE-APACHE"],
  });
} else if (command === "platform" && args.length === 3) {
  const [target, buildDir, output] = args;
  const config = targets.get(target);
  if (!config) {
    throw new Error(`unsupported target: ${target}`);
  }
  const directory = await prepareDir(output, config.name);
  const binPath = path.join(directory, "bin/zban");
  await copyFile(path.join(buildDir, "zban"), binPath);
  await chmod(binPath, 0o755);
  // scripts/build-release.sh writes the notices beside the binary (ADR-BLOOD-BINARY).
  const notices = "THIRD-PARTY-NOTICES.txt";
  await copyFile(path.join(buildDir, notices), path.join(directory, notices));
  await writeManifest(directory, {
    ...manifest(config.name, `zban native binary for ${target}`),
    os: config.os,
    cpu: config.cpu,
    files: ["bin/zban", "README.md", "LICENSE-MIT", "LICENSE-APACHE", notices],
  });
} else {
  console.error(
    "usage: package-npm.mjs main <output-dir> | platform <target> <build-dir> <output-dir>",
  );
  process.exitCode = 2;
}
