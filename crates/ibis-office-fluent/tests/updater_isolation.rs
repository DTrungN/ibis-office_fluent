use ibis_office_fluent::updater_config;

#[test]
fn default_update_repo_points_to_fluent_fork_not_upstream() {
    assert_eq!(updater_config::DEFAULT_UPDATE_REPO, "DTrungN/ibis-office_fluent");

    let active_repo = updater_config::update_repo();
    assert_eq!(updater_config::repo(), active_repo);
    assert!(
        !active_repo.contains("ibisjp/ibis-office"),
        "active update repo must never point to upstream: {active_repo}"
    );
    if option_env!("IBIS_UPDATE_REPO").map(|s| s.trim()).filter(|s| !s.is_empty()).is_none() {
        assert_eq!(active_repo, "DTrungN/ibis-office_fluent");
    }
}

#[test]
fn active_updater_urls_never_reference_upstream() {
    let version = updater_config::version_url();
    let releases = updater_config::releases_url();
    let download = updater_config::download_url("0.8.0", "ibisOffice-0.8.0-Linux.AppImage");

    for url in [&version, &releases, &download] {
        assert!(
            !url.contains("ibisjp/ibis-office"),
            "Fluent updater URL must never reference upstream ibisjp/ibis-office: {url}"
        );
        assert!(
            url.contains(updater_config::repo()),
            "Fluent updater URL must contain configured repo '{}': {url}",
            updater_config::repo()
        );
    }

    assert!(version.starts_with("https://raw.githubusercontent.com/"));
    assert!(version.ends_with("/main/version.txt"));

    assert!(releases.starts_with("https://github.com/"));
    assert!(releases.ends_with("/releases"));

    assert!(download.starts_with("https://github.com/"));
    assert!(download.ends_with("/releases/download/v0.8.0/ibisOffice-0.8.0-Linux.AppImage"));
}

#[test]
fn custom_repo_url_helpers_build_expected_urls() {
    let custom = "ExampleOrg/custom-office";
    assert_eq!(
        updater_config::version_url_for_repo(custom),
        "https://raw.githubusercontent.com/ExampleOrg/custom-office/main/version.txt"
    );
    assert_eq!(
        updater_config::releases_url_for_repo(custom),
        "https://github.com/ExampleOrg/custom-office/releases"
    );
    assert_eq!(
        updater_config::download_url_for_repo(custom, "1.2.3", "ibisOffice-1.2.3-Windows.zip"),
        "https://github.com/ExampleOrg/custom-office/releases/download/v1.2.3/ibisOffice-1.2.3-Windows.zip"
    );
}

#[test]
fn empty_or_padded_repo_falls_back_or_normalizes() {
    assert_eq!(
        updater_config::releases_url_for_repo(""),
        "https://github.com/DTrungN/ibis-office_fluent/releases"
    );
    assert_eq!(
        updater_config::releases_url_for_repo("  /ExampleOrg/custom-office/  "),
        "https://github.com/ExampleOrg/custom-office/releases"
    );
}
