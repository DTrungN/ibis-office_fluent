/**
 * Lightweight zero-dependency TOML parser tailored for `ribbon_*.toml` layouts.
 * Supports top-level key-value pairs, `[[tabs]]`, `[[tabs.groups]]`,
 * `[[tabs.groups.controls]]`, comments, strings, booleans, and numbers.
 */

function stripComment(line) {
  let inString = false;
  let escaped = false;
  for (let i = 0; i < line.length; i += 1) {
    const ch = line[i];
    if (inString) {
      if (escaped) {
        escaped = false;
      } else if (ch === "\\") {
        escaped = true;
      } else if (ch === "\"") {
        inString = false;
      }
    } else if (ch === "\"") {
      inString = true;
    } else if (ch === "#") {
      return line.slice(0, i);
    }
  }
  return line;
}

function parseValue(rawValue) {
  const val = rawValue.trim();
  if (val.startsWith("\"") && val.endsWith("\"") && val.length >= 2) {
    return val
      .slice(1, -1)
      .replace(/\\n/g, "\n")
      .replace(/\\t/g, "\t")
      .replace(/\\"/g, "\"")
      .replace(/\\\\/g, "\\");
  }
  if (val === "true") return true;
  if (val === "false") return false;
  if (/^-?\d+$/.test(val)) return Number.parseInt(val, 10);
  if (/^-?\d+\.\d+$/.test(val)) return Number.parseFloat(val);
  throw new Error(`Unsupported TOML value: ${val}`);
}

export function parseRibbonToml(rawText) {
  const result = { tabs: [] };
  let currentTab = null;
  let currentGroup = null;
  let currentTarget = result;

  const lines = rawText.split(/\r?\n/);
  for (let idx = 0; idx < lines.length; idx += 1) {
    const clean = stripComment(lines[idx]).trim();
    if (!clean) continue;

    if (clean.startsWith("[[") && clean.endsWith("]]")) {
      const section = clean.slice(2, -2).trim();
      if (section === "tabs") {
        currentTab = { groups: [] };
        result.tabs.push(currentTab);
        currentGroup = null;
        currentTarget = currentTab;
      } else if (section === "tabs.groups") {
        if (!currentTab) {
          throw new Error(`Line ${idx + 1}: [[tabs.groups]] appeared before [[tabs]]`);
        }
        currentGroup = { controls: [] };
        currentTab.groups.push(currentGroup);
        currentTarget = currentGroup;
      } else if (section === "tabs.groups.controls") {
        if (!currentGroup) {
          throw new Error(
            `Line ${idx + 1}: [[tabs.groups.controls]] appeared before [[tabs.groups]]`
          );
        }
        const control = { kind: "small_button" };
        currentGroup.controls.push(control);
        currentTarget = control;
      } else {
        throw new Error(`Line ${idx + 1}: Unsupported TOML table array [[${section}]]`);
      }
      continue;
    }

    const eqIdx = clean.indexOf("=");
    if (eqIdx === -1) {
      throw new Error(`Line ${idx + 1}: Expected key = value, got "${clean}"`);
    }
    const key = clean.slice(0, eqIdx).trim();
    const rawVal = clean.slice(eqIdx + 1).trim();
    currentTarget[key] = parseValue(rawVal);
  }

  return result;
}

export function parseKeymapToml(rawText) {
  const result = { bindings: [] };
  let currentTarget = result;

  const lines = rawText.split(/\r?\n/);
  for (let idx = 0; idx < lines.length; idx += 1) {
    const clean = stripComment(lines[idx]).trim();
    if (!clean) continue;

    if (clean.startsWith("[[") && clean.endsWith("]]")) {
      const section = clean.slice(2, -2).trim();
      if (section === "bindings") {
        const entry = {};
        result.bindings.push(entry);
        currentTarget = entry;
      } else {
        throw new Error(`Line ${idx + 1}: Unsupported keymap TOML table array [[${section}]]`);
      }
      continue;
    }

    const eqIdx = clean.indexOf("=");
    if (eqIdx === -1) {
      throw new Error(`Line ${idx + 1}: Expected key = value, got "${clean}"`);
    }
    const key = clean.slice(0, eqIdx).trim();
    const rawVal = clean.slice(eqIdx + 1).trim();
    currentTarget[key] = parseValue(rawVal);
  }

  return result;
}
