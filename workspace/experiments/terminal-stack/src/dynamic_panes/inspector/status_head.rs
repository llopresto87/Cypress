//! Read-only accessor for the status bar: the recorded HEAD branch the
//! inspector already read for the selected plant. It runs no Git and reads no
//! file; it only exposes what the catalog worker returned.
use super::Inspector;

impl Inspector {
    /// The recorded HEAD branch of the inspected plant, or `None` when it has
    /// not been read, is unavailable, or HEAD is detached.
    pub(in crate::dynamic_panes) fn status_head(&self) -> Option<String> {
        #[cfg(feature = "plant-link-check")]
        if let Some(crate::plant::GitHead::Branch(branch)) =
            self.plant_head.as_ref().or(self.overview_head.as_ref())
        {
            return Some(branch.clone());
        }
        None
    }
}
