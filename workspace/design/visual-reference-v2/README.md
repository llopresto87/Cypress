# CYPRESS Workspace — Visual refinement references, revision 2

These five 1920 × 1080 mockups extend the approved native desktop layout. They are static visual examples, not screenshots of the current application or an alternative implementation. Project names, document content, terminal output and engineering statuses are illustrative.

## States

1. `01-terminal-workspace`: expanded left project navigation, collapsed right inspector, four independent terminal panes.
2. `02-specification-inspector`: both sidebars expanded; clicking SPEC-0012 in Application / Console 01 opens that plant's specification.
3. `03-collapsed-navigation-adr`: left navigation reduced to an icon rail; clicking ADR-0024 in API service / Console 02 opens that plant's decision. Application contains the same identifier, deliberately illustrating project-local resolution.
4. `04-terminal-focus`: both sidebars collapsed, retaining the navigation icon rail and independent inspector toggle for maximum terminal space.

5. `05-project-launcher`: the global Projects tab opens a transient launcher over the existing terminal workspace, with pinned and recent projects, per-project harness choices and layout placement.

Every mockup includes the revised top bar with Workspace and Projects tabs. The left inspector is contextual; the global project list has moved to the Projects launcher.

## Interaction contract

- Left navigation: independently collapsible and resizable. Collapsed state retains all destination icons; each opens its existing surface directly. Provide accessible names, keyboard navigation, hover tooltips, visible active state and a clear expand control. Selection follows the focused console's associated plant. Selecting navigation must not accidentally route keystrokes to a terminal.
- Right inspector: independently collapsible and resizable. An explicit click on a supported SPEC, ADR, document path or other recognized artifact reference in terminal output resolves against the originating console's associated plant. Open the corresponding existing file and reveal the inspector if collapsed. Never search another plant just because the identifier matches. Respect actual identifier conventions and supported reference types rather than hardcoding these examples.
- Keep an open document bound to its source plant and console; a subsequent focus change updates the left navigation but does not silently reinterpret the open document. A newly clicked reference replaces the selection. Show the source plant, console, identifier and relative path in the inspector. Preserve existing reader behavior where compatible; provide rendered, source and outline navigation as supported.
- Use subtle recognizable link affordances in terminal output (green/underline or hover highlight). Only recognized safe local references become document links; do not treat arbitrary terminal text as commands. Preserve normal terminal input, text selection and mouse reporting. When a TUI owns mouse input, use an explicit link-activation gesture or other compatible interaction rather than intercepting its controls.
- If a reference is missing, ambiguous or outside the authorized project boundary, show an actionable inspector state; never silently open a similarly named file in a different project. Do not execute commands from terminal output or document contents.
- Collapsing, resizing, opening documents and switching navigation must preserve running terminal sessions, terminal focus semantics and layout state. Propagate actual terminal dimensions on resize; do not recreate terminal processes.

## Global Projects launcher

- Put Projects next to Workspace in the top bar. Open it as a transient, keyboard-accessible anchored panel, not a separate full-screen project-management dashboard. The underlying layout and sessions remain intact. Workspace or Escape dismisses the launcher and restores appropriate focus; normal terminal input must not receive menu keystrokes.
- Present previously opened and registered project directories, with pinned projects first and remaining projects ordered by most recent successful opening. Search by project name or path. Show display name, path, last-used harness, and actual active-console count or previously opened state. Do not equate an active shell with an actively working AI agent.
- Clicking a project's row or Open action creates a new independent console directly in that project's root directory using its selected or last successfully used harness. Do not merely focus an existing console. Do not auto-resume, replay or submit previous prompts. Focus the new console, update the left inspector to its project, and dismiss the launcher only when creation succeeds.
- Provide a per-project harness selector for installed/configured Claude Code, OpenCode, other compatible executables and the shell. Selecting an option is not a launch action. Reuse existing safe launch configuration and validation; do not infer executables from arbitrary document contents. If a launch fails, retain the menu and the user's selection and show an actionable error.
- Provide Automatic (default), Split right and Split below placement choices. Manual placement targets the selected console. If no console exists, use the available workspace. Honor minimum pane sizes and existing layout constraints; if a requested split is not feasible, offer an explicit alternative without disrupting running sessions. Reuse existing tiling and resize handling. Opening a new console must never replace or terminate an existing one.
- Provide Open project directory… for registering a new directory and opening its console. Validate its identity and accessibility before launching. Reuse the current registration flow. Detect ordinary non-CYPRESS directories honestly; preserve the existing shell/document fallback if supported.
- Pin/unpin and remove-from-history actions affect only workspace preferences, never plant files or running processes. Preserve a clear identity for any still-open console. Missing project directories remain identifiable with an unavailable state and a relocation option; do not silently substitute another folder. Canonicalize directory identity using existing project-registration rules to avoid unintended duplicates.
- Store only small local preference records (project path, display name, last-used harness reference, pin status and last-opened timestamp). No new database, additional dependency, continuous directory polling or background indexing is justified. Reuse existing persistence and validate only relevant entries on demand. No saved terminal input, credentials or automatic agent restart.
- The left sidebar remains a plant-specific inspector. Its New console shortcut creates another console for the selected plant; global project selection belongs in the top bar. The independently collapsible right document inspector retains its existing source-plant binding even when new consoles are created or focus changes.

## Visual direction

Charcoal/slate surfaces, muted cypress-green accents, clear terminal headers, subtle boundaries, restrained status colors, legible sans-serif interface text and monospace terminal text. Make active-console indication explicit without relying solely on color. Use consistent icons, spacing, hover/focus states, and a comfortable reading surface. The mockups are reference compositions, not pixel-exact mandates; adapt to the existing native toolkit and actual data. Preserve required workflows and accessibility at narrower window sizes.

## Scope

This is a UI/UX refinement of the existing implementation. Inspect and reuse existing layout, terminal reference detection, project identity, document resolution and rendering capabilities. Extend missing behavior only where required by these interaction contracts. Do not rebuild the terminal engine, duplicate the project parser, change the selected application stack, add a browser/WebView, introduce mandatory dependencies or continuous polling, or otherwise expand into unrelated backend work. Maintain bounded memory, event-driven rendering, and the optional drop-in nature of CYPRESS. Verify actual rendered states and interactions using the real application; the mockups alone do not establish implementation correctness.


## Verification additions for revision 2

Exercise reopening a previously opened but closed plant, creating a second console for an already active plant, selecting a different harness, registering a new project directory, pinning and removing history, filtering the launcher, and handling missing paths or failed launches. Verify all placement modes, keyboard dismissal and focus restoration with real running consoles. Confirm project-local document links continue to resolve correctly after opening another project, and that both sidebars retain their independent collapse/resize behavior. Verify persistence across application restarts without automatically launching agents. Inspect actual rendered menu states at representative window sizes. Measure incremental resource cost only if evidence indicates a material change; this is a local UI refinement, not authorization for new infrastructure.
