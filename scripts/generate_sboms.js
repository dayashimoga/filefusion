//! Scripts for generating standard CycloneDX v1.5 and SPDX v2.3 SBOMs for FileFusion.
const { execSync } = require("child_process");
const fs = require("fs");
const path = require("path");

const rootDir = path.resolve(__dirname, "..");
const sbomDir = path.join(rootDir, "sbom");

if (!fs.existsSync(sbomDir)) {
  fs.mkdirSync(sbomDir, { recursive: true });
}

console.log("Running cargo metadata...");
const meta = JSON.parse(
  execSync("cargo metadata --format-version 1", {
    cwd: rootDir,
    maxBuffer: 100 * 1024 * 1024,
  }).toString("utf8")
);

const timestamp = new Date().toISOString();
const serialUuid = "a1b2c3d4-e5f6-4789-abcd-ef0123456789";

const workspacePkgNames = new Set(
  meta.workspace_members.map((id) => {
    const pkg = meta.packages.find((p) => p.id === id);
    return pkg ? pkg.name : id;
  })
);

const packages = meta.packages.map((pkg) => ({
  name: pkg.name,
  version: pkg.version,
  license: pkg.license || "NOASSERTION",
  description: pkg.description || "",
  repository: pkg.repository || null,
  authors: pkg.authors || [],
  is_workspace: workspacePkgNames.has(pkg.name),
  purl: `pkg:cargo/${pkg.name}@${pkg.version}`,
}));

console.log(`Processing ${packages.length} packages (${workspacePkgNames.size} workspace, ${packages.length - workspacePkgNames.size} external)...`);

// 1. Build CycloneDX 1.5 JSON
const cyclonedxComponents = packages.map((pkg) => {
  const comp = {
    type: pkg.is_workspace ? "application" : "library",
    name: pkg.name,
    version: pkg.version,
    purl: pkg.purl,
    licenses: [
      {
        expression: pkg.license,
      },
    ],
  };
  if (pkg.description) {
    comp.description = pkg.description;
  }
  if (pkg.repository) {
    comp.externalReferences = [
      {
        type: "vcs",
        url: pkg.repository,
      },
    ];
  }
  return comp;
});

const cyclonedxSbom = {
  $schema: "http://cyclonedx.org/schema/bom-1.5.json",
  bomFormat: "CycloneDX",
  specVersion: "1.5",
  serialNumber: `urn:uuid:${serialUuid}`,
  version: 1,
  metadata: {
    timestamp: timestamp,
    tools: [
      {
        vendor: "FileFusion",
        name: "filefusion-sbom",
        version: "0.1.0-alpha.1",
      },
    ],
    component: {
      type: "application",
      name: "filefusion",
      version: "0.1.0-alpha.1",
      description: "Universal File Intelligence, Transformation & Optimization Platform",
      licenses: [
        {
          expression: "Apache-2.0 OR MIT",
        },
      ],
    },
  },
  components: cyclonedxComponents,
};

const cyclonedxPath = path.join(sbomDir, "filefusion.cyclonedx.json");
fs.writeFileSync(cyclonedxPath, JSON.stringify(cyclonedxSbom, null, 2), "utf8");
console.log(`Wrote CycloneDX 1.5 SBOM to ${cyclonedxPath} (${fs.statSync(cyclonedxPath).size} bytes)`);

// 2. Build SPDX 2.3 JSON
const spdxPackages = [
  {
    name: "filefusion",
    SPDXID: "SPDXRef-Package-filefusion",
    versionInfo: "0.1.0-alpha.1",
    downloadLocation: "https://github.com/dayashimoga/filefusion",
    filesAnalyzed: false,
    licenseConcluded: "Apache-2.0 OR MIT",
    licenseDeclared: "Apache-2.0 OR MIT",
    copyrightText: "Copyright 2026 FileFusion Contributors",
    description: "Universal File Intelligence, Transformation & Optimization Platform",
  },
];

for (const pkg of packages) {
  const safeId = `SPDXRef-Package-${pkg.name.replace(/[^a-zA-Z0-9-]/g, "-")}-${pkg.version.replace(/[^a-zA-Z0-9-]/g, "-")}`;
  const download = pkg.repository || `https://crates.io/crates/${pkg.name}`;
  spdxPackages.push({
    name: pkg.name,
    SPDXID: safeId,
    versionInfo: pkg.version,
    downloadLocation: download,
    filesAnalyzed: false,
    licenseConcluded: pkg.license,
    licenseDeclared: pkg.license,
    copyrightText: "NOASSERTION",
    externalRefs: [
      {
        referenceCategory: "PACKAGE-MANAGER",
        referenceType: "purl",
        referenceLocator: pkg.purl,
      },
    ],
  });
}

const spdxSbom = {
  spdxVersion: "SPDX-2.3",
  dataLicense: "CC0-1.0",
  SPDXID: "SPDXRef-DOCUMENT",
  name: "filefusion-0.1.0-alpha.1",
  documentNamespace: "https://github.com/dayashimoga/filefusion/spdx/0.1.0-alpha.1",
  creationInfo: {
    creators: ["Tool: filefusion-sbom-0.1.0-alpha.1"],
    created: timestamp,
  },
  packages: spdxPackages,
};

const spdxPath = path.join(sbomDir, "filefusion.spdx.json");
fs.writeFileSync(spdxPath, JSON.stringify(spdxSbom, null, 2), "utf8");
console.log(`Wrote SPDX 2.3 SBOM to ${spdxPath} (${fs.statSync(spdxPath).size} bytes)`);

console.log("SBOM generation completed successfully.");
