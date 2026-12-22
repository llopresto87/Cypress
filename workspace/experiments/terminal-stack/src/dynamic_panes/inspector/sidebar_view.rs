//! Read-only accessor for the left sidebar: what the inspector already knows
//! about the focused console's plant. It runs no Git and reads no file; it only
//! exposes what the catalog worker and the registration already returned.
use super::{Inspector, Placement, ProjectId, Section};
use crate::dynamic_panes::sidebar::{Destination, Plant};

/// What the sidebar draws for one pass.
pub(in crate::dynamic_panes) struct View {
    pub(in crate::dynamic_panes) project: Option<ProjectId>,
    pub(in crate::dynamic_panes) plant: Option<Plant>,
    /// The destination of the inspected section (Overview before any choice).
    pub(in crate::dynamic_panes) active: Destination,
    /// The inspected section itself (the drill-in page marks it).
    pub(in crate::dynamic_panes) section: Section,
    /// The drill-in page is open (the inspector panel is shown inside the sidebar).
    pub(in crate::dynamic_panes) browser_open: bool,
}

/// Replaces a leading home folder with `~`, as a shell prompt does.
pub(in crate::dynamic_panes) fn display_root(path: &str, home: Option<&str>) -> String {
    let path = path.replace(char::is_control, " ");
    if let Some(home) = home.map(|home| home.trim_end_matches(['/', '\\'])) {
        if !home.is_empty() && path.len() > home.len() && path.starts_with(home) {
            let rest = &path[home.len()..];
            if rest.starts_with(['/', '\\']) {
                return format!("~{rest}");
            }
        }
    }
    path
}

fn home() -> Option<String> {
    #[cfg(windows)]
    let variable = "USERPROFILE";
    #[cfg(not(windows))]
    let variable = "HOME";
    std::env::var(variable).ok()
}

impl Inspector {
    pub(in crate::dynamic_panes) fn sidebar_view(&self, width: i32) -> View {
        let project = self.state.project;
        let active = self
            .state
            .section()
            .map_or(Destination::Overview, Destination::of);
        let registered_path = project
            .and_then(|project| self.registered.get(&project))
            .map(|(path, _)| path.clone());
        let plant = project.map(|project| {
            #[cfg(feature = "plant-link-check")]
            let opened = self
                .loader
                .as_ref()
                .zip(self.shown.get())
                .and_then(|(loader, context)| loader.plant(context));
            #[cfg(feature = "plant-link-check")]
            let graph = opened.is_some();
            #[cfg(not(feature = "plant-link-check"))]
            let graph = false;
            #[cfg(feature = "plant-link-check")]
            let name = opened
                .map(|plant| plant.name.replace(char::is_control, " "))
                .filter(|name| !name.trim().is_empty());
            #[cfg(not(feature = "plant-link-check"))]
            let name: Option<String> = None;
            let root = registered_path.clone().unwrap_or_default();
            let name = name.unwrap_or_else(|| {
                let tail = root
                    .trim_end_matches(['/', '\\'])
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or_default();
                if tail.is_empty() {
                    project.label().to_owned()
                } else {
                    tail.replace(char::is_control, " ")
                }
            });
            Plant {
                name,
                branch: self.status_head(),
                graph,
                root: display_root(&root, home().as_deref()),
            }
        });
        View {
            project,
            plant,
            active,
            section: self.state.section().unwrap_or(Section::Overview),
            browser_open: self.placement(width) != Placement::Hidden,
        }
    }

    /// The registered folder of a project, for the sidebar's New console.
    pub(in crate::dynamic_panes) fn registered_path(&self, project: ProjectId) -> Option<&str> {
        self.registered
            .get(&project)
            .map(|(path, _)| path.as_str())
    }

    /// Opens the collection browser on a section: the sidebar's destinations.
    /// With no project there is no section to show, so the command changes
    /// nothing: a browser left open here would show the next project's
    /// Overview in place of its own page (SPEC-0002 §6.9).
    pub(in crate::dynamic_panes) fn open_section(&mut self, width: i32, section: Section) {
        if self.state.project.is_none() {
            return;
        }
        self.set_open(width, true);
        self.select(section);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_folder_becomes_a_tilde_only_at_a_path_boundary() {
        assert_eq!(
            display_root("/home/ada/projects/app", Some("/home/ada")),
            "~/projects/app"
        );
        assert_eq!(
            display_root("/home/ada/projects/app", Some("/home/ada/")),
            "~/projects/app"
        );
        // A sibling that merely shares the prefix is not under home.
        assert_eq!(
            display_root("/home/adam/app", Some("/home/ada")),
            "/home/adam/app"
        );
        // The home folder itself and unknown homes stay as they are.
        assert_eq!(display_root("/home/ada", Some("/home/ada")), "/home/ada");
        assert_eq!(display_root("/srv/app", None), "/srv/app");
        assert_eq!(display_root("/srv/app", Some("")), "/srv/app");
        assert_eq!(
            display_root(r"C:\Users\ada\app", Some(r"C:\Users\ada")),
            r"~\app"
        );
        // Control characters never reach a label.
        assert_eq!(display_root("/srv/a\nb", None), "/srv/a b");
    }
}
