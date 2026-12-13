# Tiến độ triển khai Fluent 2 UI Studio & GPUI (MS Office 365 Parity)

- **Nhánh Git:** `feat/excel-fluent-studio` (tạo từ `origin/feat/fluent-ui`)
- **Nguyên tắc ranh giới:** Toàn bộ thay đổi UI/config/icon/Studio nằm trong `crates/ibis-office-fluent/**`; chỉ mở rộng hook tối thiểu trong `crates/ibis-office-shell/src/editor.rs` bên trong `#[cfg(feature = "fluent-ui")]`.

---

## Giai đoạn A — Web UI Studio & Schema Validator (Hoàn thành)
- Đã xây dựng Web UI Studio chạy Node.js thuần (0 `node_modules`) tại `crates/ibis-office-fluent/studio/` với live-reload SSE (`http://localhost:4173`):
  - Schema & Validator: `toml_parser.mjs`, `icon_map.mjs`, `validator.mjs`, `tests/validator.test.mjs` (`6/6 PASS` qua `node --test`).
  - Studio UI & Snapshots: `server.mjs`, `index.html`, `styles.css`, `renderer.mjs`, `mock_excel_snapshot.json`, `mock_word_snapshot.json`, `mock_pptx_snapshot.json`.
  - Hỗ trợ chuyển 3 ứng dụng (**Excel**, **Word**, **PowerPoint**), **Light (Mica Light)** / **Dark**, song ngữ **EN / VI**, 4 mức chiều rộng responsive (`>=1100px`, `820..1099px`, `<820px`), Classic/Simplified/Collapsed ribbon, KeyTips, Backstage, Validator & Command Log.

---

## Giai đoạn B — Hoàn thiện giao diện 3 ứng dụng trên SSOT thật (Hoàn thành)
- **Fluent 2 Icons (20x20 SVG):** Bổ sung 10 SVG (`align_top`, `align_center_vertical`, `align_bottom`, `currency_dollar_euro`, `percent`, `comma`, `decimal_arrow_left`, `decimal_arrow_right`, `table_freeze_row`, `lock_closed`) tại `crates/ibis-office-fluent/assets/icons/fluent/` và đăng ký trong `crates/ibis-office-fluent/src/theme/icons.rs`.
- **Tokens (`config/tokens.json`):** Bổ sung `headers.{excel,word,powerpoint}.{light,dark}` với giao diện **Windows 11 Mica Light** (`#F3F3F3`) và **Dark** (`#1F1F1F`).
- **Ribbon SSOT Configs (0 errors, 0 warnings):**
  - `config/ribbon_excel.toml`: 9 tabs, 38 groups, 164 controls, 151 mapped commands.
  - `config/ribbon_word.toml`: 11 tabs, 31 groups, 105 controls, 93 mapped commands.
  - `config/ribbon_pptx.toml`: 11 tabs, 23 groups, 82 controls, 73 mapped commands.
- **Song ngữ EN / VI:** `config/i18n_excel.json`, `config/i18n_word.json`, `config/i18n_pptx.json`.

---

## Giai đoạn C — Convert 1-1 sang Rust/GPUI & Shell Hook (Hoàn thành phần mã nguồn, chờ CI build `.exe`)
- `crates/ibis-office-fluent/src/contract.rs`: Mở rộng `RibbonControlKind::ComboBox` và các trường tùy chọn v2 (`row`, `width`, `show_label`, `display_text`) với `#[serde(default)]` tương thích ngược.
- `crates/ibis-office-fluent/src/theme/mod.rs` & `src/ribbon/titlebar.rs`: Cập nhật bảng màu `FluentPalette::header_*` cho Mica Light / Dark, badge ứng dụng và thanh Tell Me có viền.
- `crates/ibis-office-fluent/src/ribbon/bar.rs`: Render `ComboBox`, tôn trọng `show_label`, hiển thị vạch màu `color_bar` (`fill`, `text-color`, `highlight`), xếp hàng `row = 1..=3` đồng bộ 1-1 với Studio, và tab active nền trong suốt với gạch chân `2.5px`.
- `crates/ibis-office-fluent/tests/contract_stability.rs` & `tests/ribbon_mapping.rs`: Cập nhật test schema v2 và đăng ký đầy đủ `command_id` của Excel, Word, PowerPoint (`xlsx.*`, `docx.*`, `pptx.*`, `font`, `font-size`, `font-size-increase`, `font-size-decrease`, `valign-*`).
- `crates/ibis-office-shell/src/editor.rs`: Bổ sung hook trong `#[cfg(feature = "fluent-ui")]` cho `build_fluent_snapshot` và `run_fluent_command` (`ToolItem::Select`, `ToolItem::FontSize`, `color_bar`, tăng/giảm cỡ chữ).
- **Kiểm tra ranh giới:** `./scripts/check-upstream-boundary.sh --base origin/main` PASS.

---

## Bước tiếp theo — Build & Đóng gói Windows `.exe` trên GitHub Actions
- Máy local không cài Rust/Cargo (`cargo` chạy trên CI).
- Chạy workflow **Fluent Windows (build, test, package)** (`.github/workflows/fluent-windows.yml`) thủ công (`workflow_dispatch`) trên nhánh `feat/excel-fluent-studio`:
  - `cargo test -p ibis-office-fluent`
  - `cargo build --release -p ibis-office-app --features fluent-ui`
  - Tải artifact `ibisOffice-Fluent-Windows.zip`.
