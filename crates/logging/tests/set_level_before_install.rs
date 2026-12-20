#[test]
fn setting_the_level_before_install_reports_no_logger() {
    assert_eq!(logging::level(), None);
    assert!(!logging::set_level(logging::Level::Debug));
    assert_eq!(logging::level(), None);
}
