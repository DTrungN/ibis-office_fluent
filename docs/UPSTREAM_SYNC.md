# Upstream Sync Guide (`ibisjp/ibis-office` → `DTrungN/ibis-office_fluent`)

This repository keeps all Fluent UI, MS Office Ribbon, per-app keymap, and updater-isolation code inside `crates/ibis-office-fluent/` with at most 5 minimal `#[cfg(feature = "fluent-ui")]` hook files in `ibis-office-shell` and `ibis-office-app`.

Because `ibis-office-fluent` has **zero dependency** on `ibis-office-shell` or any core/format crate (`ibis-calc`, `ibis-ooxml`, `ibis-doc-model`, `ibis-office-docx`, `ibis-office-xlsx`, `ibis-office-pptx`, etc.), merging upstream core updates does not conflict with UI code and preserves incremental Cargo build artifacts for `ibis-office-fluent`.

## Prerequisites

Ensure the `upstream` remote is configured once:

```bash
git remote add upstream https://github.com/ibisjp/ibis-office.git
```

## Sync Workflow

Run the following commands from the repository root to pull and verify an upstream core update:

```bash
git fetch upstream
git checkout -b sync/upstream-$(date +%Y%m%d)
git merge upstream/main
./scripts/check-upstream-boundary.sh
cargo test -p ibis-office-fluent && cargo test -p ibis-office-app --features fluent-ui
```

## Post-Merge Verification Checklist

1. **Boundary check passes**: `./scripts/check-upstream-boundary.sh` confirms no forbidden core/format crates were modified by our fork.
2. **Dual-mode builds pass**:
   ```bash
   cargo check -p ibis-office-app
   cargo check -p ibis-office-app --features fluent-ui
   ```
3. **Crate layering passes**:
   ```bash
   cargo test -p ibis-office-app --test crate_layering
   cargo test -p ibis-office-app --test crate_layering --features fluent-ui
   ```
4. **Updater isolation intact**:
   ```bash
   cargo test -p ibis-office-fluent --test updater_isolation
   cargo test -p ibis-office-shell --lib update --features fluent-ui
   ```
   Verify that `fluent-ui` builds continue pointing to `DTrungN/ibis-office_fluent` (or `IBIS_UPDATE_REPO`) and never `ibisjp/ibis-office`.
