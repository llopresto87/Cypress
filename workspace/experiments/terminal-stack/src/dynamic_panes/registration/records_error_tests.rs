//! The records-error message of a registered folder (SPEC-0002 §4.6).

use super::Registry;
use std::{fs, io};

#[test]
fn a_folder_without_the_seed_marker_is_named_as_missing_it() -> io::Result<()> {
    let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
    let root = scratch.working_directory(false)?;
    // A graph and no `.cypress/seed.json`.
    let project = root.join("orchard-unseeded");
    fs::create_dir_all(project.join("docs/graph/specs"))?;
    // The message is read first and asserted after the cleanup, so a failure
    // leaves no folder behind.
    let message = (|| {
        let mut registry = Registry::default();
        registry.register(&project, |_, _| Ok(()))?;
        let error = registry.get(0).unwrap().load_plant().err().ok_or_else(|| {
            io::Error::other("a folder without the seed marker loaded as a plant")
        })?;
        Ok::<_, io::Error>(super::super::plain_records_error(&error.to_string()))
    })();
    fs::remove_dir_all(&project)?;
    let message = message?;
    assert!(
        message.contains(".cypress/seed.json") && !message.contains("records folder was not found"),
        "the message names the missing seed marker, not a missing records folder: {message:?}"
    );
    Ok(())
}
