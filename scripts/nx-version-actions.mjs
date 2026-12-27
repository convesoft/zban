// Lets `nx release version` bump the version of the Blood package (nx.json). `nx release changelog`
// also needs a class like this one.

import { VersionActions } from "nx/release";
import { readVersion, writeVersion } from "./version.mjs";

export default class BloodVersionActions extends VersionActions {
  validManifestFilenames = ["src/package.blood"];
  excludeManifestsFromFormatting = true;

  async readCurrentVersionFromSourceManifest(tree) {
    return {
      currentVersion: readVersion((file) => tree.read(file, "utf8")),
      manifestPath: "src/package.blood",
    };
  }

  async readCurrentVersionFromRegistry() {
    return null;
  }

  async readCurrentVersionOfDependency() {
    return { currentVersion: null, dependencyCollection: null };
  }

  async updateProjectVersion(tree, version) {
    writeVersion(
      version,
      (file) => tree.read(file, "utf8"),
      (file, text) => tree.write(file, text),
    );
    return [`Wrote version ${version} to src/package.blood and src/command.blood`];
  }

  async updateProjectDependencies() {
    return [];
  }
}
