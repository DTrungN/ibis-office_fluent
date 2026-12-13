import fs from "node:fs";
import path from "node:path";

/**
 * Reads `src/theme/icons.rs` (`MAPPINGS` table) and `assets/icons/fluent/*.svg`
 * directly from disk so Web Studio shares the exact icon registry with Rust.
 */
export function loadIconMap(crateRoot) {
  const iconsRsPath = path.join(crateRoot, "src", "theme", "icons.rs");
  const svgDirPath = path.join(crateRoot, "assets", "icons", "fluent");

  const iconsRs = fs.readFileSync(iconsRsPath, "utf8");
  const mappingsBlockMatch = iconsRs.match(
    /const\s+MAPPINGS\s*:\s*&\[\(&str,\s*&str\)\]\s*=\s*&\[([\s\S]*?)\];/
  );
  const sourceBlock = mappingsBlockMatch ? mappingsBlockMatch[1] : iconsRs;

  const mappings = {};
  const tupleRegex = /\(\s*"([^"]+)"\s*,\s*"([^"]+)"(?:\s*,\s*include_bytes!\([^)]*\))?\s*\)/g;
  let match;
  while ((match = tupleRegex.exec(sourceBlock)) !== null) {
    mappings[match[1]] = match[2];
  }

  const svgFiles = fs
    .readdirSync(svgDirPath)
    .filter((file) => file.endsWith(".svg"))
    .map((file) => file.slice(0, -4))
    .sort();

  const svgSet = new Set(svgFiles);
  const missingSvgs = [];
  for (const [materialName, fluentName] of Object.entries(mappings)) {
    if (!svgSet.has(fluentName)) {
      missingSvgs.push({ materialName, fluentName });
    }
  }

  return {
    mappings,
    svgFiles,
    missingSvgs,
  };
}
