#[test]
fn a_second_install_is_an_error_and_the_level_stays_updatable() {
    let sink = logging::NativeSink::new(None).expect("sink");
    logging::install(
        logging::Level::Info,
        Box::new(sink),
        std::time::SystemTime::now,
    )
    .expect("first install");
    let sink = logging::NativeSink::new(None).expect("sink");
    assert!(matches!(
        logging::install(
            logging::Level::Debug,
            Box::new(sink),
            std::time::SystemTime::now
        ),
        Err(logging::InstallError::AlreadyInstalled)
    ));
    assert_eq!(logging::level(), Some(logging::Level::Info));
    assert!(logging::set_level(logging::Level::Debug));
    assert_eq!(logging::level(), Some(logging::Level::Debug));
}
