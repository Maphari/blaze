use blazetools::viewer::pager::Pager;

#[test]
fn test_pager_default_spawn() {
    let pager = Pager::spawn(None);
    // May fail if less is not installed - that's OK
    if let Ok(pager) = pager {
        pager.write(b"test\n").expect("write");
        pager.wait().expect("wait");
    }
}

#[test]
fn test_pager_custom_command() {
    let pager = Pager::spawn(Some("cat"));
    if let Ok(pager) = pager {
        pager.write(b"test\n").expect("write");
        pager.wait().expect("wait");
    }
}

#[test]
fn test_pager_invalid_command() {
    let result = Pager::spawn(Some("nonexistent_pager_xyz"));
    assert!(result.is_err());
}
