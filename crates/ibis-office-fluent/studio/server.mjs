import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { parseKeymapToml, parseRibbonToml } from "./toml_parser.mjs";
import { loadIconMap } from "./icon_map.mjs";
import { loadKnownCommands, validateRibbon } from "./validator.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const CRATE_ROOT = path.resolve(__dirname, "..");
const PORT = Number.parseInt(process.env.PORT || "4173", 10);

const sseClients = new Set();

function readJsonSafe(filePath, fallback) {
  try {
    return JSON.parse(fs.readFileSync(filePath, "utf8"));
  } catch {
    return fallback;
  }
}

const APP_FILES = {
  excel: {
    ribbon: "ribbon_excel.toml",
    keymap: "keymap_excel.toml",
    i18n: "i18n_excel.json",
    snapshot: "mock_excel_snapshot.json",
  },
  word: {
    ribbon: "ribbon_word.toml",
    keymap: "keymap_word.toml",
    i18n: "i18n_word.json",
    snapshot: "mock_word_snapshot.json",
  },
  powerpoint: {
    ribbon: "ribbon_pptx.toml",
    keymap: "keymap_pptx.toml",
    i18n: "i18n_pptx.json",
    snapshot: "mock_pptx_snapshot.json",
  },
};

function buildBundle(appParam = "excel") {
  const app = APP_FILES[appParam] ? appParam : "excel";
  const files = APP_FILES[app];
  const tokens = JSON.parse(
    fs.readFileSync(path.join(CRATE_ROOT, "config", "tokens.json"), "utf8")
  );
  const rawToml = fs.readFileSync(
    path.join(CRATE_ROOT, "config", files.ribbon),
    "utf8"
  );
  const ribbon = parseRibbonToml(rawToml);
  const rawKeymap = fs.readFileSync(
    path.join(CRATE_ROOT, "config", files.keymap),
    "utf8"
  );
  const keymap = parseKeymapToml(rawKeymap);
  const i18n = readJsonSafe(path.join(CRATE_ROOT, "config", files.i18n), {
    en: {},
    vi: {},
  });
  const snapshot = JSON.parse(
    fs.readFileSync(path.join(__dirname, files.snapshot), "utf8")
  );
  const iconMap = loadIconMap(CRATE_ROOT);
  const knownCommands = loadKnownCommands(CRATE_ROOT, app);
  const validation = validateRibbon({ ribbon, iconMap, knownCommands });

  return {
    app,
    tokens,
    ribbon,
    keymap,
    i18n,
    snapshot,
    iconMap,
    validation,
  };
}

function sendJson(res, statusCode, payload) {
  const body = JSON.stringify(payload);
  res.writeHead(statusCode, {
    "Content-Type": "application/json; charset=utf-8",
    "Cache-Control": "no-store",
  });
  res.end(body);
}

function sendFile(res, filePath, contentType) {
  try {
    const content = fs.readFileSync(filePath);
    res.writeHead(200, {
      "Content-Type": contentType,
      "Cache-Control": "no-store",
    });
    res.end(content);
  } catch (err) {
    res.writeHead(err.code === "ENOENT" ? 404 : 500, {
      "Content-Type": "text/plain; charset=utf-8",
    });
    res.end(err.code === "ENOENT" ? "Not Found" : err.message);
  }
}

const server = http.createServer((req, res) => {
  const url = new URL(req.url || "/", `http://localhost:${PORT}`);
  const pathname = url.pathname;

  if (pathname === "/favicon.ico") {
    res.writeHead(204);
    res.end();
    return;
  }

  if (pathname === "/" || pathname === "/index.html") {
    sendFile(res, path.join(__dirname, "index.html"), "text/html; charset=utf-8");
    return;
  }

  if (pathname === "/styles.css") {
    sendFile(res, path.join(__dirname, "styles.css"), "text/css; charset=utf-8");
    return;
  }

  if (pathname === "/renderer.mjs") {
    sendFile(
      res,
      path.join(__dirname, "renderer.mjs"),
      "application/javascript; charset=utf-8"
    );
    return;
  }

  if (pathname === "/api/bundle") {
    try {
      const appParam = url.searchParams.get("app") || "excel";
      const bundle = buildBundle(appParam);
      sendJson(res, 200, bundle);
    } catch (err) {
      sendJson(res, 500, { error: err.message });
    }
    return;
  }

  if (pathname.startsWith("/icons/")) {
    const fileName = pathname.slice("/icons/".length);
    if (!/^[a-z0-9_]+\.svg$/i.test(fileName)) {
      res.writeHead(400, { "Content-Type": "text/plain; charset=utf-8" });
      res.end("Invalid icon filename");
      return;
    }
    const svgPath = path.join(CRATE_ROOT, "assets", "icons", "fluent", fileName);
    sendFile(res, svgPath, "image/svg+xml; charset=utf-8");
    return;
  }

  if (pathname === "/events") {
    res.writeHead(200, {
      "Content-Type": "text/event-stream; charset=utf-8",
      "Cache-Control": "no-cache",
      Connection: "keep-alive",
    });
    res.write(`event: connected\ndata: ${JSON.stringify({ ts: Date.now() })}\n\n`);
    sseClients.add(res);
    req.on("close", () => {
      sseClients.delete(res);
    });
    return;
  }

  res.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });
  res.end("Not Found");
});

let debounceTimer = null;
function notifyReload(changedFile) {
  if (debounceTimer) clearTimeout(debounceTimer);
  debounceTimer = setTimeout(() => {
    const payload = JSON.stringify({ ts: Date.now(), file: changedFile || "" });
    for (const client of sseClients) {
      client.write(`event: reload\ndata: ${payload}\n\n`);
    }
  }, 150);
}

const watchTargets = [
  path.join(CRATE_ROOT, "config"),
  path.join(CRATE_ROOT, "assets", "icons", "fluent"),
  path.join(CRATE_ROOT, "src", "theme", "icons.rs"),
  __dirname,
];

for (const target of watchTargets) {
  try {
    fs.watch(target, { persistent: false }, (_eventType, filename) => {
      notifyReload(filename);
    });
  } catch {
    // Ignore missing optional watch targets
  }
}

setInterval(() => {
  for (const client of sseClients) {
    client.write(": heartbeat\n\n");
  }
}, 25000).unref();

server.listen(PORT, "127.0.0.1", () => {
  console.log(`Excel Fluent Web UI Studio listening at http://localhost:${PORT}`);
});
