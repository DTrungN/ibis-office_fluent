const BACKSTAGE_ATTRIBUTION_TEXT = "Powered by ibisOffice";
const BACKSTAGE_ATTRIBUTION_URL = "https://github.com/ibisjp/ibis-office";

const ICON_ONLY_IN_CLASSIC = new Set([
  "bold",
  "italic",
  "underline",
  "strikethrough",
  "clear-format",
  "bullets",
  "numbered",
  "indent-less",
  "indent-more",
  "borders",
  "fill",
  "text-color",
  "highlight",
  "line-spacing",
  "align-left",
  "align-center",
  "align-right",
  "align-justify",
]);

const BUILTIN_VI = {
  file: "Tệp",
  simplified: "Thu gọn",
  classic: "Cổ điển",
  tellMePlaceholder: "Tìm kiếm lệnh (Alt+Q)",
  ready: "Sẵn sàng",
  back: "← Quay lại",
  backstage: {
    home: "Trang chủ",
    new: "Mới",
    open: "Mở",
    info: "Thông tin",
    save: "Lưu",
    save_as: "Lưu thành",
    print: "In",
    export: "Xuất PDF",
    options: "Tùy chọn",
    about: "Giới thiệu",
  },
};

const BUILTIN_EN = {
  file: "File",
  simplified: "Simplified",
  classic: "Classic",
  tellMePlaceholder: "Tell me what you want to do (Alt+Q)",
  ready: "Ready",
  back: "← Back",
  backstage: {
    home: "Home",
    new: "New",
    open: "Open",
    info: "Info",
    save: "Save",
    save_as: "Save As",
    print: "Print",
    export: "Export",
    options: "Options",
    about: "About",
  },
};

const SAMPLE_SHEETS = {
  "Tổng hợp": [
    ["Mã SP", "Sản phẩm", "Q1", "Q2", "Q3", "Q4", "Tổng cộng", "Tăng trưởng"],
    ["SP-01", "Cloud Suite Pro", "45,000,000", "52,300,000", "61,400,000", "74,200,000", "=SUM(C2:F2)", "18.5%"],
    ["SP-02", "Office Fluent Pack", "32,100,000", "35,800,000", "41,200,000", "48,900,000", "=SUM(C3:F3)", "14.2%"],
    ["SP-03", "Calc Engine SDK", "18,500,000", "21,000,000", "24,600,000", "29,400,000", "=SUM(C4:F4)", "11.8%"],
    ["SP-04", "OOXML Bridge", "12,800,000", "14,200,000", "16,500,000", "19,100,000", "=SUM(C5:F5)", "9.4%"],
    ["", "Tổng doanh thu", "108,400,000", "123,300,000", "143,700,000", "171,600,000", "=SUM(G2:G5)", "14.9%"],
  ],
  "Chi tiết Q4": [
    ["Khu vực", "Khách hàng", "Số lượng", "Đơn giá", "Thành tiền", "Trạng thái"],
    ["Hà Nội", "Công ty Minh An", "120", "1,250,000", "=C2*D2", "Đã thanh toán"],
    ["TP.HCM", "Tập đoàn Sao Mai", "240", "1,150,000", "=C3*D3", "Đã thanh toán"],
    ["Đà Nẵng", "TechViet JSC", "85", "1,300,000", "=C4*D4", "Chờ duyệt"],
  ],
};

const SAMPLE_SLIDES = [
  { title: "Kế Hoạch Kinh Doanh Q4 2026", bullets: ["Mục tiêu doanh thu: 171.6 tỷ VND (+18.5% YoY)", "Mở rộng 3 khu vực trọng điểm: Hà Nội, TP.HCM, Đà Nẵng", "Tối ưu vận hành với bộ công cụ Office Fluent 2"] },
  { title: "Tổng Quan Thị Trường", bullets: ["Tăng trưởng nhu cầu doanh nghiệp SME đạt 24%", "Tỷ lệ gia hạn gói Cloud Suite Pro đạt 92%", "Phản hồi tích cực về tốc độ & trải nghiệm UI"] },
  { title: "Lộ Trình Sản Phẩm", bullets: ["Giai đoạn 1: Chuẩn hóa giao diện Excel / Word / PowerPoint", "Giai đoạn 2: Tự động hóa báo cáo bằng Rust & Script", "Giai đoạn 3: Phát hành bản Windows native .exe"] },
  { title: "Kế Hoạch Ngân Sách", bullets: ["Hạ tầng & R&D: 45%", "Triển khai khách hàng & CSKH: 35%", "Dự phòng vận hành: 20%"] },
  { title: "Q&A — Thảo Luận", bullets: ["Cảm ơn đã theo dõi!", "Liên hệ đội ngũ sản phẩm để góp ý trực tiếp"] },
];

const state = {
  app: "excel", // excel | word | powerpoint
  bundle: null,
  darkMode: false,
  lang: "en",
  ribbonMode: "classic", // classic | simplified | collapsed
  viewportWidth: 1440,
  scene: "none",
  activeTab: "home",
  keytipsOpen: false,
  backstageOpen: false,
  backstageSection: "home",
  showValidator: true,
  showKeymap: false,
  showCmdLog: true,
  tellMeQuery: "",
  tellMeFocused: false,
  zoomPercent: 100,
  selectedCell: { row: 3, col: 1 }, // B4
  activeSheet: "Tổng hợp",
  activeSlide: 0,
  commandLog: [],
};

function densityForWidth(widthPx) {
  if (widthPx >= 1100) return "Expanded";
  if (widthPx >= 820) return "Compact";
  return "CollapsedToDropdown";
}

function colorBarHex(num) {
  if (typeof num !== "number") return null;
  return `#${(num & 0xffffff).toString(16).padStart(6, "0")}`;
}

function getI18nText(key, fallback) {
  const dict = state.bundle?.i18n?.[state.lang];
  if (dict && typeof dict === "object") {
    const parts = key.split(".");
    let cur = dict;
    for (const p of parts) {
      if (cur && typeof cur === "object" && p in cur) {
        cur = cur[p];
      } else {
        cur = undefined;
        break;
      }
    }
    if (typeof cur === "string" && cur.trim()) return cur;
  }
  return fallback;
}

function applyTokensToCss(tokens, dark) {
  const root = document.documentElement;
  const surface = dark ? tokens.surfaces.dark : tokens.surfaces.light;
  const accentPair = tokens.accents[state.app] || tokens.accents.excel;
  const accent = dark ? accentPair.dark : accentPair.light;

  root.style.setProperty("--surface-canvas", surface.canvas);
  root.style.setProperty("--surface-shell", surface.shell_canvas);
  root.style.setProperty("--surface-card", surface.card);
  root.style.setProperty("--surface-toolbar", surface.toolbar);
  root.style.setProperty("--surface-border", surface.border);
  root.style.setProperty("--surface-divider", surface.divider);
  root.style.setProperty("--text-primary", surface.text_primary);
  root.style.setProperty("--text-secondary", surface.text_secondary);
  root.style.setProperty("--icon-color", surface.icon);
  root.style.setProperty("--surface-hover", surface.hover);
  root.style.setProperty("--surface-pressed", surface.pressed);

  root.style.setProperty("--accent", accent.accent);
  root.style.setProperty("--accent-hover", accent.hover);
  root.style.setProperty("--accent-active", accent.active);
  root.style.setProperty("--accent-fg", accent.foreground);
  root.style.setProperty("--selection-bg", accent.selection_bg);

  // Header tokens: honor tokens.headers[state.app] (Mica Light #F3F3F3 / Dark #1F1F1F).
  const customHeader = tokens.headers?.[state.app]?.[dark ? "dark" : "light"];
  const headerBg = customHeader?.bg || (dark ? surface.canvas : surface.canvas);
  const headerFg = customHeader?.fg || surface.text_primary;
  const headerHover = customHeader?.hover || surface.hover;
  const searchBg = customHeader?.search_bg || (dark ? surface.card : "#FFFFFF");
  const searchFg = customHeader?.search_fg || surface.text_secondary;
  const searchBorder = customHeader?.search_border || surface.border;
  const badgeBg = customHeader?.badge_bg || accent.accent;
  const badgeFg = customHeader?.badge_fg || "#FFFFFF";
  const activeTabBg = customHeader?.active_tab_bg || "transparent";

  root.style.setProperty("--header-bg", headerBg);
  root.style.setProperty("--header-fg", headerFg);
  root.style.setProperty("--header-hover", headerHover);
  root.style.setProperty("--header-search-bg", searchBg);
  root.style.setProperty("--header-search-fg", searchFg);
  root.style.setProperty("--header-search-border", searchBorder);
  root.style.setProperty("--badge-bg", badgeBg);
  root.style.setProperty("--badge-fg", badgeFg);
  root.style.setProperty("--active-tab-bg", activeTabBg);

  root.style.setProperty("--radius-control", `${tokens.radii.control}px`);
  root.style.setProperty("--radius-card", `${tokens.radii.card}px`);
  root.style.setProperty(
    "--font-family",
    `"${tokens.typography.font_family}", "${tokens.typography.fallback_font_family}", system-ui, sans-serif`
  );
  root.style.setProperty("--tab-font-size", `${tokens.typography.tab_size}px`);
  root.style.setProperty("--ribbon-btn-size", `${tokens.typography.ribbon_button_size}px`);
  root.style.setProperty("--group-label-size", `${tokens.typography.group_label_size}px`);
  root.style.setProperty("--status-bar-size", `${tokens.typography.status_bar_size}px`);
}

function logCommand(commandId, source) {
  const now = new Date().toLocaleTimeString("en-GB", { hour12: false });
  state.commandLog.unshift({ commandId, source, time: now });
  if (state.commandLog.length > 50) state.commandLog.pop();

  // Interactive feedback in mock snapshot for toggles / view switchers / zoom
  const cmd = state.bundle?.snapshot?.commands?.find((c) => c.id === commandId);
  if (cmd && ["bold", "italic", "underline", "wrap", "xlsx.gridlines", "xlsx.headings", "xlsx.formula-bar"].includes(commandId)) {
    cmd.checked = !cmd.checked;
  }
  if (["xlsx.normal-view", "xlsx.page-layout", "xlsx.page-break-preview"].includes(commandId)) {
    for (const viewId of ["xlsx.normal-view", "xlsx.page-layout", "xlsx.page-break-preview"]) {
      const entry = state.bundle?.snapshot?.commands?.find((c) => c.id === viewId);
      if (entry) entry.checked = viewId === commandId;
    }
  }
  if (commandId === "view.zoom-100") {
    state.zoomPercent = 100;
  }

  renderCommandLog();
  renderExcelWindow();
}

function createFluentIconEl(materialName, sizePx = 16, color = null) {
  const fluentSvg = state.bundle?.iconMap?.mappings?.[materialName] || "text_effects_20_regular";
  if (fluentSvg.includes("_duotone")) {
    const img = document.createElement("img");
    img.className = "fluent-icon-img";
    img.src = `/icons/${fluentSvg}.svg`;
    img.alt = "";
    img.width = sizePx;
    img.height = sizePx;
    img.style.width = `${sizePx}px`;
    img.style.height = `${sizePx}px`;
    return img;
  }
  const span = document.createElement("span");
  span.className = "fluent-icon";
  span.style.width = `${sizePx}px`;
  span.style.height = `${sizePx}px`;
  const url = `url("/icons/${fluentSvg}.svg")`;
  span.style.webkitMaskImage = url;
  span.style.maskImage = url;
  if (color) span.style.color = color;
  return span;
}

function createKeyTipEl(text, variantClass) {
  const tip = document.createElement("span");
  tip.className = `keytip-badge ${variantClass}`;
  tip.textContent = text;
  return tip;
}

function visibleTabs() {
  const tabs = state.bundle?.ribbon?.tabs || [];
  return tabs.filter((tab) => {
    if (!tab.contextual_scene) return true;
    return tab.contextual_scene.toLowerCase() === state.scene.toLowerCase();
  });
}

function buildCommandMap() {
  const map = new Map();
  for (const entry of state.bundle?.snapshot?.commands || []) {
    map.set(entry.id, entry);
  }
  return map;
}

function renderGalleryStrip(ctrl, badge) {
  const wrap = document.createElement("div");
  wrap.className = "ctrl-gallery";
  wrap.title = `${ctrl.label || "Styles"} (${ctrl.command_id})`;
  wrap.addEventListener("click", () => logCommand(ctrl.command_id, "Ribbon Gallery"));

  let tiles;
  if (state.app === "word") {
    tiles = [
      { sample: "AaBbCc", sub: "Normal", bold: false, bg: null, fg: "var(--text-primary)" },
      { sample: "AaBbCc", sub: "Heading 1", bold: true, bg: null, fg: "var(--accent)" },
      {
        sample: "AaBbCc",
        sub: "Heading 2",
        bold: true,
        bg: null,
        fg: state.dark ? "#62ABF5" : "#2F5496",
      },
      { sample: "AaBbCc", sub: "Title", bold: true, bg: null, fg: "var(--text-primary)" },
    ];
  } else if (state.app === "powerpoint") {
    tiles = [
      {
        sample: "Title",
        sub: "Title Slide",
        bold: true,
        bg: null,
        fg: state.dark ? "#F47D66" : "var(--accent)",
      },
      { sample: "Content", sub: "Title & Content", bold: false, bg: null, fg: "var(--text-primary)" },
      { sample: "2 Col", sub: "Two Content", bold: false, bg: null, fg: "var(--text-secondary)" },
    ];
  } else {
    tiles = [
      { sample: "Normal", bold: false, bg: null, fg: "var(--text-primary)" },
      { sample: "Bad", bold: false, bg: "#FFC7CE", fg: "#9C0006" },
      { sample: "Good", bold: false, bg: "#C6EFCE", fg: "#006100" },
    ];
  }

  if (tiles.some((t) => t.sub)) {
    wrap.className = "ctrl-gallery has-sub";
  }

  for (const t of tiles) {
    const tile = document.createElement("div");
    tile.className = "gallery-tile";
    tile.style.background = t.bg || "var(--surface-card)";

    const s = document.createElement("div");
    s.className = "gallery-tile-sample";
    s.textContent = t.sample;
    s.style.color = t.fg;
    if (t.bold) s.style.fontWeight = "700";

    tile.appendChild(s);
    if (t.sub) {
      const subEl = document.createElement("div");
      subEl.className = "gallery-tile-sub";
      subEl.textContent = t.sub;
      tile.appendChild(subEl);
    }
    wrap.appendChild(tile);
  }

  const arrows = document.createElement("div");
  arrows.className = "gallery-scroll-btns";
  arrows.innerHTML = "<span>▲</span><span>▼</span><span>⤓</span>";
  wrap.appendChild(arrows);

  if (badge) wrap.appendChild(createKeyTipEl(badge, "large"));
  return wrap;
}

function renderControl(ctrl, ctx) {
  const kind = ctrl.kind || "small_button";
  if (kind === "separator") {
    const sep = document.createElement("div");
    sep.className = `ctrl-sep ${ctx.simplified ? "" : ctx.isLargeSep ? "tall" : ""}`.trim();
    return sep;
  }

  const badge = state.keytipsOpen && ctrl.keytip ? ctrl.keytip : null;

  if (kind === "gallery" && !ctx.simplified && ctx.density === "Expanded") {
    return renderGalleryStrip(ctrl, badge);
  }

  const entry = ctx.commandMap.get(ctrl.command_id);
  const enabled = entry ? entry.enabled !== false : true;
  const checked = entry ? Boolean(entry.checked) : false;
  const rawLabel = ctrl.label || entry?.label || ctrl.command_id;
  const label = getI18nText(`controls.${ctrl.command_id}`, rawLabel);
  const iconName = ctrl.icon || entry?.icon || "style";
  const hasDropdown = kind === "split_button" || kind === "dropdown";

  if (kind === "combo_box") {
    const combo = document.createElement("button");
    combo.type = "button";
    combo.className = "ctrl-combobox";
    combo.style.width = `${ctrl.width || 110}px`;
    combo.style.height = `${Math.min(ctx.rowHeight, 24)}px`;
    combo.title = `${label} (${ctrl.command_id})`;
    combo.disabled = !enabled;
    combo.addEventListener("click", () => logCommand(ctrl.command_id, "ComboBox"));

    const text = document.createElement("span");
    text.className = "ctrl-combobox-text";
    text.textContent = entry?.value_text || ctrl.display_text || label;

    const caret = document.createElement("span");
    caret.className = "ctrl-caret";
    caret.textContent = "▾";

    combo.append(text, caret);
    if (badge) combo.appendChild(createKeyTipEl(badge, "small"));
    return combo;
  }

  const isPrimaryLarge =
    !ctx.simplified &&
    ctx.density === "Expanded" &&
    (kind === "large_button" || (kind === "split_button" && ctrl.command_id === "edit.paste"));

  if (isPrimaryLarge) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `ctrl-large ${checked ? "checked" : ""}`;
    btn.title = `${label} (${ctrl.command_id})`;
    btn.disabled = !enabled;
    btn.addEventListener("click", () => logCommand(ctrl.command_id, "Ribbon Large"));

    btn.appendChild(createFluentIconEl(iconName, 22, checked ? "var(--accent)" : "var(--icon-color)"));

    const lbl = document.createElement("span");
    lbl.className = "ctrl-large-label";
    lbl.appendChild(document.createTextNode(label));
    if (hasDropdown) {
      const caret = document.createElement("span");
      caret.className = "ctrl-caret";
      caret.textContent = " ▾";
      lbl.appendChild(caret);
    }
    btn.appendChild(lbl);

    if (badge) btn.appendChild(createKeyTipEl(badge, "large"));
    return btn;
  }

  let showLabel = false;
  if (!ctx.simplified && ctx.density === "Expanded") {
    if (typeof ctrl.show_label === "boolean") {
      showLabel = ctrl.show_label;
    } else {
      showLabel = ctx.showSmallLabels || !ICON_ONLY_IN_CLASSIC.has(ctrl.command_id);
    }
  }

  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = `ctrl-small ${showLabel ? "has-label" : ""} ${checked ? "checked" : ""}`.trim();
  btn.style.height = `${ctx.rowHeight}px`;
  btn.title = `${label} (${ctrl.command_id})`;
  btn.disabled = !enabled;
  btn.addEventListener("click", () => logCommand(ctrl.command_id, ctx.simplified ? "Simplified Ribbon" : "Ribbon Small"));

  const iconWrap = document.createElement("span");
  iconWrap.className = "icon-wrap";
  iconWrap.appendChild(createFluentIconEl(iconName, 15, checked ? "var(--accent)" : "var(--icon-color)"));

  const cBar = colorBarHex(entry?.color_bar);
  if (cBar && (ctrl.command_id === "fill" || ctrl.command_id === "text-color" || ctrl.command_id === "highlight")) {
    const bar = document.createElement("span");
    bar.className = "color-bar-indicator";
    bar.style.background = cBar;
    iconWrap.appendChild(bar);
  }
  btn.appendChild(iconWrap);

  if (showLabel) {
    const lbl = document.createElement("span");
    lbl.className = "ctrl-small-label";
    lbl.textContent = label;
    btn.appendChild(lbl);
  }

  if (hasDropdown) {
    const caret = document.createElement("span");
    caret.className = "ctrl-caret";
    caret.textContent = "▾";
    btn.appendChild(caret);
  }

  if (badge) btn.appendChild(createKeyTipEl(badge, "small"));
  return btn;
}

/**
 * Deterministic Group Packing Rule (1-1 mirror with Rust `src/ribbon/bar.rs`).
 */
function renderGroup(group, density, commandMap) {
  const groupLabel = getI18nText(`groups.${group.id}`, group.label);

  if (density === "CollapsedToDropdown") {
    const firstCtrl = (group.controls || []).find((c) => (c.kind || "small_button") !== "separator");
    const firstCmd = firstCtrl?.command_id || "";
    const firstIcon = firstCtrl?.icon || "style";
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "ctrl-group-dd";
    btn.title = `${groupLabel} (${firstCmd})`;
    btn.addEventListener("click", () => {
      if (firstCmd) logCommand(firstCmd, `Collapsed Group (${group.id})`);
    });
    btn.appendChild(createFluentIconEl(firstIcon, 20, "var(--icon-color)"));
    const lbl = document.createElement("span");
    lbl.textContent = `${groupLabel} ▾`;
    btn.appendChild(lbl);
    return btn;
  }

  const primaryControls = [];
  const smallControls = [];

  for (const ctrl of group.controls || []) {
    const kind = ctrl.kind || "small_button";
    const isPrimary =
      ctrl.row === undefined &&
      density === "Expanded" &&
      (kind === "large_button" ||
        kind === "gallery" ||
        (kind === "split_button" && ctrl.command_id === "edit.paste"));
    if (isPrimary) {
      primaryControls.push(ctrl);
    } else {
      smallControls.push(ctrl);
    }
  }

  const hasExplicitRows = smallControls.some((c) => c.row >= 1 && c.row <= 3);
  const stackedListGroup = group.id === "clipboard" || group.id === "editing";

  let rowHeight = 25;
  let rows = [];

  if (hasExplicitRows) {
    const row1 = smallControls.filter((c) => c.row === 1);
    const row2 = smallControls.filter((c) => c.row === 2);
    const row3 = smallControls.filter((c) => c.row === 3);
    const extra = smallControls.filter((c) => c.row === undefined);
    rows = [row1, row2, row3].filter((r) => r.length > 0);
    if (extra.length > 0) rows.push(extra);
    rowHeight = rows.length >= 3 ? 20 : 26;
  } else if (stackedListGroup) {
    rowHeight = 20;
    rows = smallControls.map((c) => [c]);
  } else {
    rowHeight = 25;
    const rowLen = Math.max(1, Math.ceil(smallControls.length / 2));
    for (let i = 0; i < smallControls.length; i += rowLen) {
      rows.push(smallControls.slice(i, i + rowLen));
    }
  }

  const ctx = {
    density,
    simplified: false,
    showSmallLabels: stackedListGroup,
    rowHeight,
    commandMap,
    isLargeSep: false,
  };

  const groupEl = document.createElement("div");
  groupEl.className = "ribbon-group";

  const body = document.createElement("div");
  body.className = "ribbon-group-body";

  for (const ctrl of primaryControls) {
    body.appendChild(renderControl(ctrl, ctx));
  }

  if (rows.length > 0) {
    const rowsCol = document.createElement("div");
    rowsCol.className = "ribbon-group-rows";
    for (const rowCtrls of rows) {
      const subRow = document.createElement("div");
      subRow.className = "ribbon-sub-row";
      for (const ctrl of rowCtrls) {
        subRow.appendChild(renderControl(ctrl, ctx));
      }
      rowsCol.appendChild(subRow);
    }
    body.appendChild(rowsCol);
  }

  const footer = document.createElement("div");
  footer.className = "ribbon-group-footer";

  const lbl = document.createElement("div");
  lbl.className = "ribbon-group-label";
  lbl.textContent = groupLabel;
  footer.appendChild(lbl);

  if (group.dialog_launcher_command) {
    const launcher = document.createElement("button");
    launcher.type = "button";
    launcher.className = "dialog-launcher";
    launcher.title = group.dialog_launcher_command;
    launcher.textContent = "⬊";
    launcher.addEventListener("click", () =>
      logCommand(group.dialog_launcher_command, `Dialog Launcher (${group.id})`)
    );
    footer.appendChild(launcher);
  }

  groupEl.append(body, footer);
  return groupEl;
}

function renderTitlebar(snapshot, commandMap) {
  const bar = document.createElement("div");
  bar.className = "excel-titlebar";

  const left = document.createElement("div");
  left.className = "titlebar-left";

  const badge = document.createElement("div");
  badge.className = "app-badge";
  badge.textContent = state.app === "word" ? "W" : state.app === "powerpoint" ? "P" : "X";
  left.appendChild(badge);

  const qatItems = [
    { id: "file.save", icon: "save", label: "Save", enabled: !snapshot.read_only },
    { id: "edit.undo", icon: "undo", label: "Undo", enabled: Boolean(snapshot.can_undo) },
    { id: "edit.redo", icon: "redo", label: "Redo", enabled: Boolean(snapshot.can_redo) },
  ];

  for (const item of qatItems) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "qat-btn";
    btn.title = `${item.label} (${item.id})`;
    btn.disabled = !item.enabled;
    btn.appendChild(createFluentIconEl(item.icon, 15, "var(--header-fg)"));
    btn.addEventListener("click", () => logCommand(item.id, "QAT"));
    left.appendChild(btn);
  }

  const sep = document.createElement("div");
  sep.className = "titlebar-sep";
  left.appendChild(sep);

  const titleWrap = document.createElement("div");
  titleWrap.className = "doc-title-wrap";
  const titleEl = document.createElement("span");
  titleEl.className = "doc-title";
  titleEl.textContent = snapshot.title || "Untitled.xlsx";
  titleWrap.appendChild(titleEl);
  if (snapshot.dirty) {
    const dirtyEl = document.createElement("span");
    dirtyEl.className = "doc-dirty";
    dirtyEl.textContent = "*";
    titleWrap.appendChild(dirtyEl);
  }
  left.appendChild(titleWrap);

  // Tell Me (Alt+Q)
  const tellMeWrap = document.createElement("div");
  tellMeWrap.className = "tell-me-wrap";

  const tellMeBox = document.createElement("div");
  tellMeBox.className = "tell-me-box";
  tellMeBox.appendChild(createFluentIconEl("search", 14, "var(--header-search-fg)"));

  const input = document.createElement("input");
  input.type = "text";
  input.className = "tell-me-input";
  input.value = state.tellMeQuery;
  input.placeholder =
    state.lang === "vi" ? BUILTIN_VI.tellMePlaceholder : BUILTIN_EN.tellMePlaceholder;
  input.addEventListener("focus", () => {
    state.tellMeFocused = true;
    renderTellMeDropdown(tellMeWrap, commandMap);
  });
  input.addEventListener("input", (e) => {
    state.tellMeQuery = e.target.value;
    state.tellMeFocused = true;
    renderTellMeDropdown(tellMeWrap, commandMap);
  });
  input.addEventListener("blur", () => {
    setTimeout(() => {
      state.tellMeFocused = false;
      const existing = tellMeWrap.querySelector(".tell-me-dropdown");
      if (existing) existing.remove();
    }, 180);
  });
  tellMeBox.appendChild(input);
  tellMeWrap.appendChild(tellMeBox);
  if (state.tellMeFocused) {
    renderTellMeDropdown(tellMeWrap, commandMap);
  }

  // Window controls
  const winCtrls = document.createElement("div");
  winCtrls.className = "window-controls";
  const controls = [
    { glyph: "—", cmd: "window.minimize", close: false },
    { glyph: "□", cmd: "window.maximize", close: false },
    { glyph: "×", cmd: "window.close", close: true },
  ];
  for (const wc of controls) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `win-btn ${wc.close ? "win-btn-close" : ""}`;
    btn.textContent = wc.glyph;
    btn.addEventListener("click", () => logCommand(wc.cmd, "Window Control"));
    winCtrls.appendChild(btn);
  }

  bar.append(left, tellMeWrap, winCtrls);
  return bar;
}

function renderTellMeDropdown(container, commandMap) {
  const old = container.querySelector(".tell-me-dropdown");
  if (old) old.remove();
  if (!state.tellMeFocused) return;

  const q = state.tellMeQuery.trim().toLowerCase();
  const matches = Array.from(commandMap.values())
    .filter((c) => !q || c.label.toLowerCase().includes(q) || c.id.toLowerCase().includes(q))
    .slice(0, 12);

  const dd = document.createElement("div");
  dd.className = "tell-me-dropdown";
  for (const cmd of matches) {
    const item = document.createElement("button");
    item.type = "button";
    item.className = "tell-me-item";
    item.addEventListener("mousedown", (e) => {
      e.preventDefault();
      state.tellMeFocused = false;
      logCommand(cmd.id, "Tell Me Search");
    });

    const left = document.createElement("span");
    left.className = "tell-me-item-left";
    left.appendChild(createFluentIconEl(cmd.icon || "style", 14, "var(--icon-color)"));
    const lbl = document.createElement("span");
    lbl.textContent = cmd.label;
    left.appendChild(lbl);

    const idSpan = document.createElement("span");
    idSpan.className = "tell-me-item-id";
    idSpan.textContent = cmd.shortcut || cmd.id;

    item.append(left, idSpan);
    dd.appendChild(item);
  }
  container.appendChild(dd);
}

function renderTabStripAndRibbon(commandMap) {
  const frag = document.createDocumentFragment();
  const tabs = visibleTabs();
  const activeTab = tabs.find((t) => t.id === state.activeTab) || tabs[0] || null;
  if (activeTab && activeTab.id !== state.activeTab) {
    state.activeTab = activeTab.id;
  }
  const density = densityForWidth(state.viewportWidth);

  const strip = document.createElement("div");
  strip.className = "excel-tabstrip";

  const leftTabs = document.createElement("div");
  leftTabs.className = "tabstrip-left";

  const fileBtn = document.createElement("button");
  fileBtn.type = "button";
  fileBtn.className = "ribbon-tab-btn file-tab";
  fileBtn.textContent = state.lang === "vi" ? BUILTIN_VI.file : BUILTIN_EN.file;
  fileBtn.addEventListener("click", () => {
    state.backstageOpen = !state.backstageOpen;
    syncStudioToolbar();
    renderExcelWindow();
  });
  if (state.keytipsOpen) fileBtn.appendChild(createKeyTipEl("F", "tab"));
  leftTabs.appendChild(fileBtn);

  for (const tab of tabs) {
    const isActive = activeTab && activeTab.id === tab.id && state.ribbonMode !== "collapsed";
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `ribbon-tab-btn ${isActive ? "active" : ""}`;
    btn.textContent = getI18nText(`tabs.${tab.id}`, tab.label);
    btn.addEventListener("click", () => {
      state.activeTab = tab.id;
      if (state.ribbonMode === "collapsed") state.ribbonMode = "classic";
      syncStudioToolbar();
      renderExcelWindow();
    });

    if (tab.contextual_scene) {
      const topBar = document.createElement("span");
      topBar.className = "tab-contextual-bar";
      topBar.style.background = colorBarHex(tab.contextual_color) || "var(--accent)";
      btn.appendChild(topBar);
    }

    if (isActive) {
      const underline = document.createElement("span");
      underline.className = "tab-underline";
      if (tab.contextual_color) {
        underline.style.background = colorBarHex(tab.contextual_color);
      }
      btn.appendChild(underline);
    }

    if (state.keytipsOpen && tab.keytip) {
      btn.appendChild(createKeyTipEl(tab.keytip, "tab"));
    }

    leftTabs.appendChild(btn);
  }

  const rightCtrls = document.createElement("div");
  rightCtrls.className = "tabstrip-right";

  const modeBtn = document.createElement("button");
  modeBtn.type = "button";
  modeBtn.className = "tabstrip-mode-btn";
  modeBtn.textContent =
    state.ribbonMode === "simplified"
      ? state.lang === "vi"
        ? BUILTIN_VI.classic
        : BUILTIN_EN.classic
      : state.lang === "vi"
      ? BUILTIN_VI.simplified
      : BUILTIN_EN.simplified;
  modeBtn.addEventListener("click", () => {
    state.ribbonMode = state.ribbonMode === "simplified" ? "classic" : "simplified";
    syncStudioToolbar();
    renderExcelWindow();
  });

  const collapseBtn = document.createElement("button");
  collapseBtn.type = "button";
  collapseBtn.className = "tabstrip-mode-btn";
  collapseBtn.title = "Collapse Ribbon (Ctrl+F1)";
  collapseBtn.appendChild(
    createFluentIconEl(
      state.ribbonMode === "collapsed" ? "expand_more" : "expand_less",
      15,
      "var(--header-fg)"
    )
  );
  collapseBtn.addEventListener("click", () => {
    state.ribbonMode = state.ribbonMode === "collapsed" ? "classic" : "collapsed";
    syncStudioToolbar();
    renderExcelWindow();
  });

  rightCtrls.append(modeBtn, collapseBtn);
  strip.append(leftTabs, rightCtrls);
  frag.appendChild(strip);

  if (state.ribbonMode !== "collapsed" && activeTab) {
    const wrap = document.createElement("div");
    wrap.className = "ribbon-card-wrap";

    const card = document.createElement("div");
    card.className = `ribbon-card ${state.ribbonMode}`;

    if (state.ribbonMode === "classic") {
      activeTab.groups.forEach((group, idx) => {
        if (idx > 0) {
          const div = document.createElement("div");
          div.className = "ribbon-group-divider";
          card.appendChild(div);
        }
        card.appendChild(renderGroup(group, density, commandMap));
      });
    } else {
      const simplifiedCtx = {
        density,
        simplified: true,
        showSmallLabels: false,
        rowHeight: 26,
        commandMap,
        isLargeSep: false,
      };
      activeTab.groups.forEach((group, idx) => {
        if (idx > 0) {
          const div = document.createElement("div");
          div.className = "ribbon-group-divider";
          card.appendChild(div);
        }
        for (const ctrl of group.controls || []) {
          card.appendChild(renderControl(ctrl, simplifiedCtx));
        }
      });
    }

    wrap.appendChild(card);
    frag.appendChild(wrap);
  }

  return frag;
}

function colLetter(idx) {
  return String.fromCharCode(65 + idx);
}

function renderExcelWorkspace() {
  const ws = document.createElement("div");
  ws.className = "excel-workspace";

  const rowsData = SAMPLE_SHEETS[state.activeSheet] || [];
  const { row: selR, col: selC } = state.selectedCell;
  const activeRef = `${colLetter(selC)}${selR + 1}`;
  const activeVal = rowsData[selR]?.[selC] ?? "";

  // Formula bar
  const formulaRow = document.createElement("div");
  formulaRow.className = "formula-bar-row";

  const nameBox = document.createElement("div");
  nameBox.className = "name-box";
  nameBox.innerHTML = `<span>${activeRef}</span><span class="ctrl-caret">▾</span>`;

  const actions = document.createElement("div");
  actions.className = "formula-actions";
  actions.innerHTML = `<span>✕</span><span>✓</span><span class="formula-fx">fx</span>`;

  const formulaInput = document.createElement("div");
  formulaInput.className = "formula-input-box";
  formulaInput.textContent = activeVal;

  formulaRow.append(nameBox, actions, formulaInput);
  ws.appendChild(formulaRow);

  // Grid
  const gridScroll = document.createElement("div");
  gridScroll.className = "grid-scroll";

  const table = document.createElement("table");
  table.className = "excel-grid";

  const numCols = 14; // A..N
  const numRows = 20; // 1..20

  const thead = document.createElement("thead");
  const hdrTr = document.createElement("tr");
  const corner = document.createElement("th");
  corner.className = "corner-hdr";
  hdrTr.appendChild(corner);

  for (let c = 0; c < numCols; c += 1) {
    const th = document.createElement("th");
    th.className = `col-hdr ${c === selC ? "hdr-active" : ""}`;
    th.textContent = colLetter(c);
    hdrTr.appendChild(th);
  }
  thead.appendChild(hdrTr);
  table.appendChild(thead);

  const tbody = document.createElement("tbody");
  for (let r = 0; r < numRows; r += 1) {
    const tr = document.createElement("tr");
    const rowTh = document.createElement("th");
    rowTh.className = `row-hdr ${r === selR ? "hdr-active" : ""}`;
    rowTh.textContent = String(r + 1);
    tr.appendChild(rowTh);

    for (let c = 0; c < numCols; c += 1) {
      const td = document.createElement("td");
      const val = rowsData[r]?.[c] ?? "";
      td.textContent = val;
      if (r === 0 && val) td.classList.add("hdr-row-cell");
      if (/^[\d,=+-]/.test(val)) td.classList.add("num-cell");
      if (r === selR && c === selC) {
        td.classList.add("selected-cell");
        const handle = document.createElement("span");
        handle.className = "cell-fill-handle";
        td.appendChild(handle);
      }
      td.addEventListener("click", () => {
        state.selectedCell = { row: r, col: c };
        renderExcelWindow();
      });
      tr.appendChild(td);
    }
    tbody.appendChild(tr);
  }
  table.appendChild(tbody);
  gridScroll.appendChild(table);
  ws.appendChild(gridScroll);

  // Sheet tabs
  const sheetsRow = document.createElement("div");
  sheetsRow.className = "sheet-tabs-row";

  const arrows = document.createElement("div");
  arrows.className = "sheet-nav-arrows";
  arrows.innerHTML = "<span>◀</span><span>▶</span>";
  sheetsRow.appendChild(arrows);

  for (const name of Object.keys(SAMPLE_SHEETS)) {
    const tab = document.createElement("button");
    tab.type = "button";
    tab.className = `sheet-tab ${state.activeSheet === name ? "active" : ""}`;
    tab.textContent = name;
    tab.addEventListener("click", () => {
      state.activeSheet = name;
      state.selectedCell = { row: 0, col: 0 };
      renderExcelWindow();
    });
    sheetsRow.appendChild(tab);
  }

  const addSheet = document.createElement("button");
  addSheet.type = "button";
  addSheet.className = "sheet-add-btn";
  addSheet.textContent = "+";
  addSheet.addEventListener("click", () => logCommand("xlsx.insert-sheet", "Sheet Tab +"));
  sheetsRow.appendChild(addSheet);

  ws.appendChild(sheetsRow);
  return ws;
}

function renderWordWorkspace() {
  const ws = document.createElement("div");
  ws.className = "word-workspace";

  const ruler = document.createElement("div");
  ruler.className = "word-ruler";
  ruler.textContent = "1 · · · 2 · · · 3 · · · 4 · · · 5 · · · 6 · · · 7 · · · 8 · · · 9 · · · 10 · · · 11 · · · 12";

  const scroll = document.createElement("div");
  scroll.className = "word-scroll";

  const page = document.createElement("div");
  page.className = "word-page";
  page.innerHTML = `
    <h1>Đề Xuất Nâng Cấp Hệ Thống Văn Phòng 2026</h1>
    <p style="color: var(--text-secondary); font-size: 12px;">Tác giả: Phòng Kỹ Thuật · Ngày cập nhật: 13/12/2026</p>
    <h2>1. Mục tiêu tổng quan</h2>
    <p>Chuẩn hóa toàn bộ giao diện bộ công cụ văn phòng theo ngôn ngữ thiết kế Windows 11 Fluent 2, giúp nhân sự chuyển đổi mượt mà giữa Microsoft Office và ibis-office-fluent.</p>
    <h2>2. Hạng mục triển khai chính</h2>
    <ul>
      <li>Đồng bộ Ribbon Classic (94px) và Simplified (44px) cho Excel, Word, PowerPoint.</li>
      <li>Hỗ trợ đầy đủ phím tắt chuẩn MS Office (Ctrl+D, Ctrl+H, Shift+F3, Ctrl+Shift+V...).</li>
      <li>Tách biệt hoàn toàn lớp giao diện để cập nhật lõi an toàn lâu dài.</li>
    </ul>
  `;
  scroll.appendChild(page);
  ws.append(ruler, scroll);
  return ws;
}

function renderPowerPointWorkspace() {
  const ws = document.createElement("div");
  ws.className = "pptx-workspace";

  const thumbs = document.createElement("div");
  thumbs.className = "pptx-thumbs";
  SAMPLE_SLIDES.forEach((slide, idx) => {
    const row = document.createElement("div");
    row.className = `pptx-thumb-row ${state.activeSlide === idx ? "active" : ""}`;
    row.addEventListener("click", () => {
      state.activeSlide = idx;
      renderExcelWindow();
    });

    const num = document.createElement("div");
    num.className = "pptx-thumb-num";
    num.textContent = String(idx + 1);

    const card = document.createElement("div");
    card.className = "pptx-thumb-card";
    card.innerHTML = `<div class="pptx-thumb-title">${slide.title}</div><div class="pptx-thumb-sub">${slide.bullets.length} items</div>`;

    row.append(num, card);
    thumbs.appendChild(row);
  });

  const main = document.createElement("div");
  main.className = "pptx-main";

  const active = SAMPLE_SLIDES[state.activeSlide] || SAMPLE_SLIDES[0];
  const stage = document.createElement("div");
  stage.className = "pptx-stage";
  const canvas = document.createElement("div");
  canvas.className = "pptx-slide-canvas";
  canvas.innerHTML = `
    <h1 class="pptx-slide-title">${active.title}</h1>
    <ul class="pptx-slide-body">
      ${active.bullets.map((b) => `<li>${b}</li>`).join("")}
    </ul>
  `;
  stage.appendChild(canvas);

  const notes = document.createElement("div");
  notes.className = "pptx-notes";
  notes.textContent = `Speaker Notes (Slide ${state.activeSlide + 1}): Trình bày ngắn gọn các số liệu chính và nhấn mạnh lộ trình triển khai.`;

  main.append(stage, notes);
  ws.append(thumbs, main);
  return ws;
}

function renderActiveWorkspace() {
  if (state.app === "word") return renderWordWorkspace();
  if (state.app === "powerpoint") return renderPowerPointWorkspace();
  return renderExcelWorkspace();
}

function renderStatusBar(snapshot, commandMap) {
  const bar = document.createElement("div");
  bar.className = "excel-statusbar";

  const left = document.createElement("div");
  left.className = "statusbar-left";
  const texts = snapshot.status_texts || ["Ready"];
  texts.forEach((txt, idx) => {
    const span = document.createElement("span");
    if (idx === 0 && state.lang === "vi" && txt === "Ready") {
      span.textContent = getI18nText("status.ready", BUILTIN_VI.ready);
    } else {
      span.textContent = txt;
    }
    left.appendChild(span);
  });

  const right = document.createElement("div");
  right.className = "statusbar-right";

  const views =
    state.app === "word"
      ? [
          { id: "docx.print-layout", icon: "description", label: "Print Layout" },
          { id: "docx.view.web-layout", icon: "grid_on", label: "Web Layout" },
          { id: "docx.view.outline", icon: "format_list_bulleted", label: "Outline" },
        ]
      : state.app === "powerpoint"
      ? [
          { id: "pptx.view.normal", icon: "table_chart", label: "Normal" },
          { id: "pptx.view.slide-sorter", icon: "grid_on", label: "Slide Sorter" },
          { id: "pptx.slideshow.from-current", icon: "slideshow", label: "Slide Show" },
        ]
      : [
          { id: "xlsx.normal-view", icon: "grid_on", label: "Normal" },
          { id: "xlsx.page-layout", icon: "description", label: "Page Layout" },
          { id: "xlsx.page-break-preview", icon: "insert_page_break", label: "Page Break Preview" },
        ];
  const viewGrp = document.createElement("div");
  viewGrp.className = "view-switch-group";
  for (const v of views) {
    const active = Boolean(commandMap.get(v.id)?.checked);
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `status-view-btn ${active ? "active" : ""}`;
    btn.title = `${v.label} (${v.id})`;
    btn.appendChild(createFluentIconEl(v.icon, 14, active ? "var(--accent)" : "var(--text-secondary)"));
    btn.addEventListener("click", () => logCommand(v.id, "Status Bar View"));
    viewGrp.appendChild(btn);
  }

  const divider = document.createElement("div");
  divider.className = "ctrl-sep";

  const zoomCtrl = document.createElement("div");
  zoomCtrl.className = "zoom-controls";

  const zoomOut = document.createElement("button");
  zoomOut.type = "button";
  zoomOut.className = "zoom-btn";
  zoomOut.textContent = "−";
  zoomOut.addEventListener("click", () => {
    state.zoomPercent = Math.max(25, state.zoomPercent - 10);
    logCommand("view.zoom-out", "Status Bar Zoom");
  });

  const track = document.createElement("div");
  track.className = "zoom-track";
  track.title = "Reset Zoom (100%)";
  track.addEventListener("click", () => logCommand("view.zoom-100", "Status Bar Zoom Slider"));

  const norm = Math.max(0, Math.min(1, (state.zoomPercent - 25) / 175));
  const thumbLeft = Math.round(norm * 56);
  track.innerHTML = `<div class="zoom-line"></div><div class="zoom-mid-tick"></div><div class="zoom-thumb" style="left:${thumbLeft}px"></div>`;

  const zoomIn = document.createElement("button");
  zoomIn.type = "button";
  zoomIn.className = "zoom-btn";
  zoomIn.textContent = "+";
  zoomIn.addEventListener("click", () => {
    state.zoomPercent = Math.min(200, state.zoomPercent + 10);
    logCommand("view.zoom-in", "Status Bar Zoom");
  });

  const zoomPct = document.createElement("span");
  zoomPct.className = "zoom-label";
  zoomPct.textContent = `${state.zoomPercent}%`;

  zoomCtrl.append(zoomOut, track, zoomIn, zoomPct);
  right.append(viewGrp, divider, zoomCtrl);
  bar.append(left, right);
  return bar;
}

function renderBackstage(snapshot) {
  const overlay = document.createElement("div");
  overlay.className = "backstage-overlay";

  const rail = document.createElement("div");
  rail.className = "backstage-rail";

  const backBtn = document.createElement("button");
  backBtn.type = "button";
  backBtn.className = "backstage-back-btn";
  backBtn.textContent = state.lang === "vi" ? BUILTIN_VI.back : BUILTIN_EN.back;
  backBtn.addEventListener("click", () => {
    state.backstageOpen = false;
    syncStudioToolbar();
    renderExcelWindow();
  });
  rail.appendChild(backBtn);

  const sections = ["home", "new", "open", "info", "save", "save_as", "print", "export", "options", "about"];
  for (const sec of sections) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `backstage-nav-item ${state.backstageSection === sec ? "active" : ""}`;
    const fallbackLabel =
      state.lang === "vi" ? BUILTIN_VI.backstage[sec] : BUILTIN_EN.backstage[sec];
    btn.textContent = getI18nText(`backstage.${sec}`, fallbackLabel);
    btn.addEventListener("click", () => {
      state.backstageSection = sec;
      renderExcelWindow();
    });
    rail.appendChild(btn);
  }

  const content = document.createElement("div");
  content.className = "backstage-content";

  if (state.backstageSection === "about") {
    const appTitle =
      state.app === "word"
        ? "Document Writer (Fluent)"
        : state.app === "powerpoint"
        ? "Presentation Studio (Fluent)"
        : "Spreadsheet Editor (Fluent)";
    content.innerHTML = `
      <h2>${appTitle}</h2>
      <div class="about-box">
        <p><strong>Version:</strong> ${snapshot.version || "0.8.11-fluent"}</p>
        <p><strong>Attribution:</strong> ${BACKSTAGE_ATTRIBUTION_TEXT}</p>
        <p><strong>Upstream:</strong> <a href="${BACKSTAGE_ATTRIBUTION_URL}" target="_blank" rel="noreferrer">${BACKSTAGE_ATTRIBUTION_URL}</a></p>
      </div>
    `;
  } else {
    const h2 = document.createElement("h2");
    const fallbackLabel =
      state.lang === "vi"
        ? BUILTIN_VI.backstage[state.backstageSection]
        : BUILTIN_EN.backstage[state.backstageSection];
    h2.textContent = getI18nText(`backstage.${state.backstageSection}`, fallbackLabel);
    content.appendChild(h2);

    const cards = document.createElement("div");
    cards.className = "backstage-cards";
    const actionCards = [
      { title: "Blank Workbook", sub: "Create a new spreadsheet", icon: "note_add", cmd: "file.new.workbook" },
      { title: "Open File", sub: "Browse local .xlsx files", icon: "folder_open", cmd: "file.open" },
      { title: "Save", sub: "Save current workbook", icon: "save", cmd: "file.save" },
      { title: "Save As", sub: "Save a copy", icon: "save_as", cmd: "file.save-as" },
      { title: "Print", sub: "Print worksheet", icon: "print", cmd: "file.print" },
      { title: "Export as PDF", sub: "Create PDF document", icon: "picture_as_pdf", cmd: "file.export.pdf" },
    ];
    for (const c of actionCards) {
      const card = document.createElement("button");
      card.type = "button";
      card.className = "backstage-card";
      card.appendChild(createFluentIconEl(c.icon, 20, "var(--accent)"));
      const t = document.createElement("div");
      t.className = "backstage-card-title";
      t.textContent = c.title;
      const s = document.createElement("div");
      s.className = "backstage-card-sub";
      s.textContent = c.sub;
      card.append(t, s);
      card.addEventListener("click", () => logCommand(c.cmd, "Backstage"));
      cards.appendChild(card);
    }
    content.appendChild(cards);
  }

  overlay.append(rail, content);
  return overlay;
}

function renderExcelWindow() {
  if (!state.bundle) return;
  const win = document.getElementById("excel-window");
  win.style.width = `${state.viewportWidth}px`;
  win.innerHTML = "";

  const { snapshot, tokens } = state.bundle;
  applyTokensToCss(tokens, state.darkMode);

  const commandMap = buildCommandMap();
  win.appendChild(renderTitlebar(snapshot, commandMap));
  win.appendChild(renderTabStripAndRibbon(commandMap));
  win.appendChild(renderActiveWorkspace());
  win.appendChild(renderStatusBar(snapshot, commandMap));

  if (state.backstageOpen) {
    win.appendChild(renderBackstage(snapshot));
  }
}

function renderValidator() {
  const val = state.bundle?.validation;
  const badge = document.getElementById("validator-badge");
  const body = document.getElementById("validator-body");
  if (!val) return;

  badge.textContent = `${val.errors.length} Errors`;
  badge.className = `studio-pill ${val.ok ? "studio-pill-ok" : "studio-pill-err"}`;

  let html = `
    <div class="val-stat-grid">
      <div class="val-stat"><strong>${val.stats.tabs}</strong>Tabs</div>
      <div class="val-stat"><strong>${val.stats.groups}</strong>Groups</div>
      <div class="val-stat"><strong>${val.stats.controls}</strong>Controls</div>
      <div class="val-stat"><strong>${val.stats.mappedCommands}</strong>Commands</div>
    </div>
  `;

  if (val.ok) {
    html += `<div class="val-ok-box">All ribbon controls, icons, keytips, and row specs passed contract validation.</div>`;
  } else {
    for (const err of val.errors) {
      html += `<div class="val-error">${err}</div>`;
    }
  }
  body.innerHTML = html;
}

function renderKeymap() {
  const keymap = state.bundle?.keymap;
  const badge = document.getElementById("keymap-badge");
  const body = document.getElementById("keymap-body");
  if (!keymap || !body || !badge) return;

  const bindings = keymap.bindings || [];
  badge.textContent = `${bindings.length} Bindings`;
  body.innerHTML = bindings
    .map(
      (b) => `
      <div class="keymap-row" title="${b.command_id}">
        <span class="keymap-key">${b.keystroke}</span>
        <span class="keymap-desc">${b.description || b.command_id}</span>
        <span class="keymap-cmd">${b.command_id}</span>
      </div>`
    )
    .join("");
}

function renderCommandLog() {
  const body = document.getElementById("cmdlog-body");
  if (!body) return;
  if (state.commandLog.length === 0) {
    body.innerHTML = `<div style="color:#8b95a7;font-size:11px;">Click any Ribbon, QAT, Backstage, or Status Bar button to trace its real <code>command_id</code>.</div>`;
    return;
  }
  body.innerHTML = state.commandLog
    .map(
      (item) => `
      <div class="cmdlog-item">
        <span class="cmdlog-id">${item.commandId}</span>
        <span class="cmdlog-meta">${item.source} · ${item.time}</span>
      </div>`
    )
    .join("");
}

function syncStudioToolbar() {
  document.getElementById("btn-app-excel").classList.toggle("studio-btn-active", state.app === "excel");
  document.getElementById("btn-app-word").classList.toggle("studio-btn-active", state.app === "word");
  document.getElementById("btn-app-pptx").classList.toggle("studio-btn-active", state.app === "powerpoint");

  document.getElementById("btn-theme").textContent = `Theme: ${state.darkMode ? "Dark" : "Light"}`;
  document.getElementById("btn-lang").textContent = `Lang: ${state.lang.toUpperCase()}`;
  document.getElementById("sel-ribbon-mode").value = state.ribbonMode;
  document.getElementById("sel-width").value = String(state.viewportWidth);
  document.getElementById("sel-scene").value = state.scene;

  const density = densityForWidth(state.viewportWidth);
  const densityLabel =
    density === "Expanded"
      ? "Expanded (≥1100px)"
      : density === "Compact"
      ? "Compact (820..1099px)"
      : "CollapsedToDropdown (<820px)";
  document.getElementById("density-badge").textContent = densityLabel;

  document.getElementById("btn-keytips").classList.toggle("studio-btn-active", state.keytipsOpen);
  document.getElementById("btn-backstage").classList.toggle("studio-btn-active", state.backstageOpen);
  document.getElementById("btn-validator").classList.toggle("studio-btn-active", state.showValidator);
  document.getElementById("btn-keymap").classList.toggle("studio-btn-active", state.showKeymap);
  document.getElementById("btn-cmdlog").classList.toggle("studio-btn-active", state.showCmdLog);

  document.getElementById("panel-validator").classList.toggle("hidden", !state.showValidator);
  document.getElementById("panel-keymap").classList.toggle("hidden", !state.showKeymap);
  document.getElementById("panel-cmdlog").classList.toggle("hidden", !state.showCmdLog);
  document
    .getElementById("inspector-dock")
    .classList.toggle("hidden", !state.showValidator && !state.showKeymap && !state.showCmdLog);
}

async function fetchBundleAndRender() {
  const res = await fetch(`/api/bundle?app=${encodeURIComponent(state.app)}`, { cache: "no-store" });
  const bundle = await res.json();
  state.bundle = bundle;
  renderValidator();
  renderKeymap();
  renderCommandLog();
  syncStudioToolbar();
  renderExcelWindow();
}

function switchApp(app) {
  if (state.app === app) return;
  state.app = app;
  state.scene = "none";
  state.activeTab = "home";
  state.backstageOpen = false;
  fetchBundleAndRender().catch(console.error);
}

function bindStudioEvents() {
  document.getElementById("btn-app-excel").addEventListener("click", () => switchApp("excel"));
  document.getElementById("btn-app-word").addEventListener("click", () => switchApp("word"));
  document.getElementById("btn-app-pptx").addEventListener("click", () => switchApp("powerpoint"));
  document.getElementById("btn-theme").addEventListener("click", () => {
    state.darkMode = !state.darkMode;
    syncStudioToolbar();
    renderExcelWindow();
  });

  document.getElementById("btn-lang").addEventListener("click", () => {
    state.lang = state.lang === "en" ? "vi" : "en";
    syncStudioToolbar();
    renderExcelWindow();
  });

  document.getElementById("sel-ribbon-mode").addEventListener("change", (e) => {
    state.ribbonMode = e.target.value;
    syncStudioToolbar();
    renderExcelWindow();
  });

  document.getElementById("sel-width").addEventListener("change", (e) => {
    state.viewportWidth = Number.parseInt(e.target.value, 10);
    syncStudioToolbar();
    renderExcelWindow();
  });

  document.getElementById("sel-scene").addEventListener("change", (e) => {
    state.scene = e.target.value;
    if (state.scene === "table") state.activeTab = "table_design";
    else if (state.scene === "image") state.activeTab = "picture_format";
    else state.activeTab = "home";
    syncStudioToolbar();
    renderExcelWindow();
  });

  document.getElementById("btn-keytips").addEventListener("click", () => {
    state.keytipsOpen = !state.keytipsOpen;
    syncStudioToolbar();
    renderExcelWindow();
  });

  document.getElementById("btn-backstage").addEventListener("click", () => {
    state.backstageOpen = !state.backstageOpen;
    syncStudioToolbar();
    renderExcelWindow();
  });

  document.getElementById("btn-validator").addEventListener("click", () => {
    state.showValidator = !state.showValidator;
    syncStudioToolbar();
  });

  document.getElementById("btn-keymap").addEventListener("click", () => {
    state.showKeymap = !state.showKeymap;
    syncStudioToolbar();
  });

  document.getElementById("btn-cmdlog").addEventListener("click", () => {
    state.showCmdLog = !state.showCmdLog;
    syncStudioToolbar();
  });

  document.getElementById("btn-clear-log").addEventListener("click", () => {
    state.commandLog = [];
    renderCommandLog();
  });

  window.addEventListener("keydown", (e) => {
    if (e.key === "Alt") {
      state.keytipsOpen = !state.keytipsOpen;
      syncStudioToolbar();
      renderExcelWindow();
    } else if (e.altKey && e.key.toLowerCase() === "q") {
      e.preventDefault();
      const input = document.querySelector(".tell-me-input");
      if (input) input.focus();
    } else if (e.ctrlKey && e.key === "F1") {
      e.preventDefault();
      state.ribbonMode = state.ribbonMode === "collapsed" ? "classic" : "collapsed";
      syncStudioToolbar();
      renderExcelWindow();
    }
  });
}

function connectSse() {
  const pill = document.getElementById("live-status");
  const es = new EventSource("/events");
  es.addEventListener("connected", () => {
    pill.textContent = "Live SSE";
    pill.className = "studio-pill studio-pill-ok";
  });
  es.addEventListener("reload", () => {
    fetchBundleAndRender().catch(console.error);
  });
  es.onerror = () => {
    pill.textContent = "SSE Reconnecting";
    pill.className = "studio-pill studio-pill-err";
  };
}

bindStudioEvents();
await fetchBundleAndRender();
connectSse();
