//! Auto-updater repository and URL isolation for `ibis-office_fluent`.
//!
//! Ensures Fluent UI builds check and download updates from
//! `DTrungN/ibis-office_fluent` (or a compile-time `IBIS_UPDATE_REPO` override)
//! rather than upstream `ibisjp/ibis-office`.

/// Default GitHub `owner/repo` used for Fluent UI update checks and downloads.
pub const DEFAULT_UPDATE_REPO: &str = "DTrungN/ibis-office_fluent";

/// Upstream `owner/repo` that Fluent UI builds must never auto-update from.
pub const UPSTREAM_REPO: &str = "ibisjp/ibis-office";

/// Returns the active GitHub `owner/repo` for Fluent UI updates.
///
/// Reads `IBIS_UPDATE_REPO` at compile time if set and non-empty; otherwise
/// falls back to [`DEFAULT_UPDATE_REPO`].
pub fn update_repo() -> &'static str {
    match option_env!("IBIS_UPDATE_REPO") {
        Some(raw) => {
            let trimmed = raw.trim().trim_matches('/');
            if trimmed.is_empty() {
                DEFAULT_UPDATE_REPO
            } else {
                trimmed
            }
        }
        None => DEFAULT_UPDATE_REPO,
    }
}

/// Alias for [`update_repo`], returning the active GitHub `owner/repo`.
pub fn repo() -> &'static str {
    update_repo()
}

fn normalize_repo(repo: &str) -> &str {
    let trimmed = repo.trim().trim_matches('/');
    if trimmed.is_empty() {
        DEFAULT_UPDATE_REPO
    } else {
        trimmed
    }
}

/// Builds the `version.txt` raw URL for a given GitHub `owner/repo`.
pub fn version_url_for_repo(repo: &str) -> String {
    let repo = normalize_repo(repo);
    format!("https://raw.githubusercontent.com/{repo}/main/version.txt")
}

/// Builds the GitHub Releases page URL for a given GitHub `owner/repo`.
pub fn releases_url_for_repo(repo: &str) -> String {
    let repo = normalize_repo(repo);
    format!("https://github.com/{repo}/releases")
}

/// Builds the GitHub Release asset download URL for a given `owner/repo`,
/// version string (without leading `v`), and asset filename.
pub fn download_url_for_repo(repo: &str, version: &str, name: &str) -> String {
    let repo = normalize_repo(repo);
    format!("https://github.com/{repo}/releases/download/v{version}/{name}")
}

/// Returns the `version.txt` URL for the configured Fluent UI repository.
pub fn version_url() -> String {
    version_url_for_repo(update_repo())
}

/// Returns the Releases page URL for the configured Fluent UI repository.
pub fn releases_url() -> String {
    releases_url_for_repo(update_repo())
}

/// Returns the Release asset download URL for the configured Fluent UI repository.
pub fn download_url(version: &str, name: &str) -> String {
    download_url_for_repo(update_repo(), version, name)
}
