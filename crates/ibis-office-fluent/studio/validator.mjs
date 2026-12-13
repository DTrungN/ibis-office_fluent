import fs from "node:fs";
import path from "node:path";

const ALLOWED_KINDS = new Set([
  "large_button",
  "small_button",
  "split_button",
  "dropdown",
  "combo_box",
  "gallery",
  "separator",
]);

const SHARED_FONT_TOOLBAR_COMMANDS = [
  "font",
  "font-size",
  "font-size-increase",
  "font-size-decrease",
];

const EXCEL_TOOLBAR_BRIDGE_COMMANDS = [
  ...SHARED_FONT_TOOLBAR_COMMANDS,
  "valign-top",
  "valign-center",
  "valign-bottom",
];

function extractQuotedStringsFromFn(source, fnName) {
  const fnStart = source.indexOf(`fn ${fnName}(`);
  if (fnStart === -1) return [];
  const nextFn = source.indexOf("\nfn ", fnStart + 1);
  const body = nextFn === -1 ? source.slice(fnStart) : source.slice(fnStart, nextFn);
  const results = [];
  const regex = /"([^"]+)"/g;
  let m;
  while ((m = regex.exec(body)) !== null) {
    results.push(m[1]);
  }
  return results;
}

/**
 * Extracts verified command IDs for `app` ("excel" | "word" | "powerpoint")
 * from `tests/ribbon_mapping.rs` plus bridged font/alignment toolbar IDs.
 */
export function loadKnownCommands(crateRoot, app = "excel") {
  const mappingPath = path.join(crateRoot, "tests", "ribbon_mapping.rs");
  const source = fs.readFileSync(mappingPath, "utf8");
  const shared = extractQuotedStringsFromFn(source, "known_shared_commands");

  if (app === "word") {
    return new Set([
      ...shared,
      ...extractQuotedStringsFromFn(source, "known_word_commands"),
      ...SHARED_FONT_TOOLBAR_COMMANDS,
    ]);
  }
  if (app === "powerpoint" || app === "power_point") {
    return new Set([
      ...shared,
      ...extractQuotedStringsFromFn(source, "known_pptx_commands"),
      ...SHARED_FONT_TOOLBAR_COMMANDS,
    ]);
  }
  return new Set([
    ...shared,
    ...extractQuotedStringsFromFn(source, "known_excel_commands"),
    ...EXCEL_TOOLBAR_BRIDGE_COMMANDS,
  ]);
}

export function loadKnownExcelCommands(crateRoot) {
  return loadKnownCommands(crateRoot, "excel");
}

/**
 * Validates a parsed Ribbon layout against `knownCommands`, `iconMap`,
 * keytip uniqueness per tab, and v2 layout invariants (`row` 1..=3, positive `width`).
 */
export function validateRibbon({ ribbon, iconMap, knownCommands }) {
  const errors = [];
  const warnings = [];
  const svgSet = new Set(iconMap.svgFiles || []);
  const mappedCommands = new Set();

  let groupCount = 0;
  let controlCount = 0;

  if (!ribbon || !Array.isArray(ribbon.tabs) || ribbon.tabs.length === 0) {
    errors.push("Ribbon layout must define at least one [[tabs]] entry.");
    return {
      ok: false,
      errors,
      warnings,
      stats: { tabs: 0, groups: 0, controls: 0, mappedCommands: 0 },
    };
  }

  for (const tab of ribbon.tabs) {
    const tabId = tab.id || "<unnamed-tab>";
    const seenKeytips = new Map();

    if (!tab.id) {
      errors.push("Found a tab without an `id`.");
    }
    if (!tab.label) {
      errors.push(`Tab "${tabId}" is missing a \`label\`.`);
    }

    if (tab.keytip) {
      const kt = String(tab.keytip).toUpperCase();
      seenKeytips.set(`tab:${kt}`, tabId);
    }

    const tabControlKeytips = new Map();

    for (const group of tab.groups || []) {
      groupCount += 1;
      const groupId = group.id || "<unnamed-group>";

      if (!group.id) {
        errors.push(`Tab "${tabId}" contains a group without an \`id\`.`);
      }
      if (!group.label) {
        errors.push(`Group "${tabId}/${groupId}" is missing a \`label\`.`);
      }

      if (group.dialog_launcher_command) {
        mappedCommands.add(group.dialog_launcher_command);
        if (!knownCommands.has(group.dialog_launcher_command)) {
          errors.push(
            `Group "${tabId}/${groupId}" dialog_launcher_command "${group.dialog_launcher_command}" is not in known Excel commands.`
          );
        }
      }

      for (const ctrl of group.controls || []) {
        controlCount += 1;
        const kind = ctrl.kind || "small_button";
        const cmdId = ctrl.command_id || "";

        if (!ALLOWED_KINDS.has(kind)) {
          errors.push(
            `Control "${cmdId || "<empty>"}" in "${tabId}/${groupId}" has invalid kind "${kind}".`
          );
        }

        if (kind !== "separator") {
          if (!cmdId) {
            errors.push(`Non-separator control in "${tabId}/${groupId}" is missing \`command_id\`.`);
          } else {
            mappedCommands.add(cmdId);
            if (!knownCommands.has(cmdId)) {
              errors.push(
                `Control "${cmdId}" in "${tabId}/${groupId}" is not in known Excel commands.`
              );
            }
          }
        }

        if (ctrl.icon) {
          const fluentSvg = iconMap.mappings[ctrl.icon];
          if (!fluentSvg) {
            errors.push(
              `Control "${cmdId}" in "${tabId}/${groupId}" references unmapped icon "${ctrl.icon}".`
            );
          } else if (!svgSet.has(fluentSvg)) {
            errors.push(
              `Control "${cmdId}" icon "${ctrl.icon}" maps to missing SVG "${fluentSvg}.svg".`
            );
          }
        }

        if (ctrl.keytip) {
          const kt = String(ctrl.keytip).toUpperCase();
          if (tabControlKeytips.has(kt)) {
            errors.push(
              `Duplicate keytip "${kt}" in tab "${tabId}": "${tabControlKeytips.get(kt)}" and "${cmdId}".`
            );
          } else {
            tabControlKeytips.set(kt, cmdId);
          }
        }

        if (ctrl.row !== undefined) {
          if (!Number.isInteger(ctrl.row) || ctrl.row < 1 || ctrl.row > 3) {
            errors.push(
              `Control "${cmdId}" in "${tabId}/${groupId}" has invalid row "${ctrl.row}" (expected integer 1..=3).`
            );
          }
        }

        if (ctrl.width !== undefined) {
          if (!Number.isInteger(ctrl.width) || ctrl.width <= 0) {
            errors.push(
              `Control "${cmdId}" in "${tabId}/${groupId}" has invalid width "${ctrl.width}" (expected positive integer).`
            );
          }
        }
      }
    }
  }

  for (const missing of iconMap.missingSvgs || []) {
    warnings.push(
      `Icon mapping "${missing.materialName}" -> "${missing.fluentName}.svg" is missing on disk.`
    );
  }

  return {
    ok: errors.length === 0,
    errors,
    warnings,
    stats: {
      tabs: ribbon.tabs.length,
      groups: groupCount,
      controls: controlCount,
      mappedCommands: mappedCommands.size,
    },
  };
}
