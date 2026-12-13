import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { parseKeymapToml, parseRibbonToml } from "../toml_parser.mjs";
import { loadIconMap } from "../icon_map.mjs";
import { loadKnownCommands, loadKnownExcelCommands, validateRibbon } from "../validator.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const CRATE_ROOT = path.resolve(__dirname, "..", "..");

test("parses real config/ribbon_excel.toml and synthetic v2 combo_box/row fields", () => {
  const rawExcel = fs.readFileSync(
    path.join(CRATE_ROOT, "config", "ribbon_excel.toml"),
    "utf8"
  );
  const parsed = parseRibbonToml(rawExcel);
  assert.equal(parsed.app, "excel");
  assert.equal(parsed.tabs.length, 9);
  assert.equal(parsed.tabs[0].id, "home");
  assert.equal(parsed.tabs[8].id, "picture_format");

  const v2Toml = `
app = "excel"

[[tabs]]
id = "home"
label = "Home"
keytip = "H"

[[tabs.groups]]
id = "font"
label = "Font"

[[tabs.groups.controls]]
command_id = "font"
kind = "combo_box"
row = 1
width = 118
show_label = true
display_text = "Aptos Narrow"
`;
  const parsedV2 = parseRibbonToml(v2Toml);
  const ctrl = parsedV2.tabs[0].groups[0].controls[0];
  assert.equal(ctrl.kind, "combo_box");
  assert.equal(ctrl.row, 1);
  assert.equal(ctrl.width, 118);
  assert.equal(ctrl.show_label, true);
  assert.equal(ctrl.display_text, "Aptos Narrow");
});

test("loadIconMap loads >60 mappings with zero missing SVGs", () => {
  const iconMap = loadIconMap(CRATE_ROOT);
  assert.ok(Object.keys(iconMap.mappings).length > 60);
  assert.equal(iconMap.missingSvgs.length, 0);
});

test("validateRibbon passes on real config/ribbon_excel.toml", () => {
  const rawExcel = fs.readFileSync(
    path.join(CRATE_ROOT, "config", "ribbon_excel.toml"),
    "utf8"
  );
  const ribbon = parseRibbonToml(rawExcel);
  const iconMap = loadIconMap(CRATE_ROOT);
  const knownCommands = loadKnownExcelCommands(CRATE_ROOT);

  const result = validateRibbon({ ribbon, iconMap, knownCommands });
  assert.equal(result.ok, true, `Unexpected validation errors: ${result.errors.join("; ")}`);
  assert.equal(result.errors.length, 0);
});

test("validateRibbon rejects unknown command_id, unmapped icon, duplicate keytip, and invalid row", () => {
  const iconMap = loadIconMap(CRATE_ROOT);
  const knownCommands = loadKnownExcelCommands(CRATE_ROOT);

  const badRibbon = {
    app: "excel",
    tabs: [
      {
        id: "home",
        label: "Home",
        groups: [
          {
            id: "grp",
            label: "Group",
            controls: [
              {
                command_id: "fake.nonexistent.cmd",
                kind: "small_button",
                icon: "nonexistent_icon",
                keytip: "B",
                row: 0,
              },
              {
                command_id: "bold",
                kind: "small_button",
                icon: "format_bold",
                keytip: "b",
                row: 4,
              },
            ],
          },
        ],
      },
    ],
  };

  const result = validateRibbon({ ribbon: badRibbon, iconMap, knownCommands });
  assert.equal(result.ok, false);
  assert.ok(result.errors.some((e) => e.includes("fake.nonexistent.cmd")));
  assert.ok(result.errors.some((e) => e.includes("nonexistent_icon")));
  assert.ok(result.errors.some((e) => e.includes('Duplicate keytip "B"')));
  assert.ok(result.errors.some((e) => e.includes('invalid row "0"')));
  assert.ok(result.errors.some((e) => e.includes('invalid row "4"')));
});

test("validateRibbon accepts the 7 new Excel toolbar IDs and combo_box", () => {
  const iconMap = loadIconMap(CRATE_ROOT);
  const knownCommands = loadKnownExcelCommands(CRATE_ROOT);

  const v2Ribbon = {
    app: "excel",
    tabs: [
      {
        id: "home",
        label: "Home",
        groups: [
          {
            id: "font",
            label: "Font",
            controls: [
              { command_id: "font", kind: "combo_box", row: 1, width: 118, display_text: "Aptos Narrow" },
              { command_id: "font-size", kind: "combo_box", row: 1, width: 48, display_text: "11" },
              { command_id: "font-size-increase", kind: "small_button", icon: "text_increase", row: 1 },
              { command_id: "font-size-decrease", kind: "small_button", icon: "text_decrease", row: 1 },
            ],
          },
          {
            id: "alignment",
            label: "Alignment",
            controls: [
              { command_id: "valign-top", kind: "small_button", row: 1 },
              { command_id: "valign-center", kind: "small_button", row: 1 },
              { command_id: "valign-bottom", kind: "small_button", row: 1 },
            ],
          },
        ],
      },
    ],
  };

  const result = validateRibbon({ ribbon: v2Ribbon, iconMap, knownCommands });
  assert.equal(result.ok, true, `Unexpected errors: ${result.errors.join("; ")}`);
  assert.equal(result.errors.length, 0);
});

test("validateRibbon passes on Word and PowerPoint ribbon configs and parses keymaps", () => {
  const iconMap = loadIconMap(CRATE_ROOT);

  for (const [app, ribbonFile, keymapFile] of [
    ["word", "ribbon_word.toml", "keymap_word.toml"],
    ["powerpoint", "ribbon_pptx.toml", "keymap_pptx.toml"],
    ["excel", "ribbon_excel.toml", "keymap_excel.toml"],
  ]) {
    const rawRibbon = fs.readFileSync(path.join(CRATE_ROOT, "config", ribbonFile), "utf8");
    const ribbon = parseRibbonToml(rawRibbon);
    const knownCommands = loadKnownCommands(CRATE_ROOT, app);
    const validation = validateRibbon({ ribbon, iconMap, knownCommands });
    assert.equal(
      validation.ok,
      true,
      `${app} validation errors: ${validation.errors.join("; ")}`
    );

    const rawKeymap = fs.readFileSync(path.join(CRATE_ROOT, "config", keymapFile), "utf8");
    const keymap = parseKeymapToml(rawKeymap);
    assert.ok(keymap.bindings.length >= 15, `${app} should have >=15 keymap bindings`);
  }
});
