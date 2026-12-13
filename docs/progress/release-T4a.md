# T4a Work like KiCad

A KiCad user wants familiar shortcuts, scroll zoom and instant canvas motion on the first board. Importing keys should do this once. Later, either palette command or one choice in Mouse and Touchpad should switch all three together. Cancel should discard a Preferences draft.

Base verified at v02 29b93192e. T-C integrates after O2a and owns the runtime checks.

## T-C integration after O2a and O2b

Keep O-L's first_run/mod.rs in full when resolving the branch conflict. Run `git apply --check docs/progress/release-T4a.md` and then `git apply docs/progress/release-T4a.md` from the repository root. Stage all three patched paths. This delta replaces the v02 handler changes, including the old close_first_run receipt. Apply it once.

Keep both sets of keymap additions. Append the two WorkLike variants before Command and their two rows after KicadImport. Keep the use_keymap_in helper, the SwitchKeymap neighbours and O3a's ComingFromKicad ledger event. Preserve U4l navigation, U-1 layer edits, O-L hints, AI, import and First run pages and W4B feedback. The new row precedes Pan and Zoom.

The settings reload reads habits from disk even in session-only mode. Apply the imported profile after it. Keep the existing keys || fresh guard and single Keymap event. Only imported keys get See what differs in the existing receipt. Other imports keep See report or Run checks. The board fixture uses three parts without keys to keep the O2b checks path.

```diff
diff --git a/crates/app/src/first_run/mod.rs b/crates/app/src/first_run/mod.rs
--- a/crates/app/src/first_run/mod.rs
+++ b/crates/app/src/first_run/mod.rs
@@ -665,8 +665,12 @@
         let custom_keys = open.source().filter(|_| keys).map_or(0, |found| found.keys.custom);
-        if keys || fresh {
-            self.use_keymap(if keys { Preset::KiCad } else { Preset::Kelvin });
-            ledger::record(Event::Keymap { preset: if keys { "kicad".to_owned() } else { "kelvin".to_owned() }, custom_keys });
-        }
         follow_system_by_default(self, &dir);
         self.load_app_settings();
+        if keys || fresh {
+            if keys {
+                self.work_like(true, true);
+            } else {
+                self.use_keymap(Preset::Kelvin);
+            }
+            ledger::record(Event::Keymap { preset: if keys { "kicad".to_owned() } else { "kelvin".to_owned() }, custom_keys });
+        }
         if again || project.is_none() {
@@ -682,3 +686,5 @@
             self.close_first_run();
-            if imported {
+            if keys {
+                self.say_with_action(format!("Brought over from {name}"), format!("Keys, scroll and motion now follow KiCad. {agents}").trim_end(), ("See what differs", Action::ComingFromKicad));
+            } else if imported {
                 self.say_with_action(format!("Brought over from {name}"), agents, ("See report", Action::KicadImport));
@@ -690,3 +696,3 @@
             let pressed = open.pressed.take().unwrap_or_else(Instant::now);
-            let imported = open.source().filter(|_| !open.imported.is_empty()).map(|found| (found.name.clone(), open.imported.len()));
+            let imported = open.source().filter(|_| !open.imported.is_empty()).map(|found| (found.name.clone(), open.imported.len(), keys));
             self.close_first_run();
diff --git a/crates/app/src/receipt.rs b/crates/app/src/receipt.rs
--- a/crates/app/src/receipt.rs
+++ b/crates/app/src/receipt.rs
@@ -29,3 +29,3 @@
     pressed: Instant,
-    imported: Option<(String, usize)>,
+    imported: Option<(String, usize, bool)>,
     animate: bool,
@@ -56,3 +56,3 @@

-pub(crate) fn first_open(s: &mut State, project: &Path, pressed: Instant, imported: Option<(String, usize)>, animate: bool) {
+pub(crate) fn first_open(s: &mut State, project: &Path, pressed: Instant, imported: Option<(String, usize, bool)>, animate: bool) {
     crate::project_manager::open(s, project, false);
@@ -84,9 +84,14 @@

-pub(crate) fn opened(s: &mut State, name: &str, ms: u64, footprints: usize, layers: i32, imported: Option<(String, usize)>) {
+pub(crate) fn opened(s: &mut State, name: &str, ms: u64, footprints: usize, layers: i32, imported: Option<(String, usize, bool)>) {
     let mut detail = format!("{}, {}.", words(footprints, "footprint"), words(layers as usize, "layer"));
-    if let Some((source, parts)) = imported {
+    let mut action = ("Run checks", Action::RunDrc);
+    if let Some((source, parts, keys)) = imported {
         detail.push_str(&format!(" Brought over from {source}: {}.", words(parts, "part")));
+        if keys {
+            detail.push_str(" Keys, scroll and motion now follow KiCad.");
+            action = ("See what differs", Action::ComingFromKicad);
+        }
     }
     s.receipt.check = Some(s.ui.next_toast);
-    s.toast_for(format!("{name} opened in {}", format_ms(ms)), detail, Some(("Run checks", Action::RunDrc)), 8.0);
+    s.toast_for(format!("{name} opened in {}", format_ms(ms)), detail, Some(action), 8.0);
 }
diff --git a/crates/app/src/first_run/scenes.rs b/crates/app/src/first_run/scenes.rs
--- a/crates/app/src/first_run/scenes.rs
+++ b/crates/app/src/first_run/scenes.rs
@@ -225,3 +225,3 @@
     let (footprints, layers) = (board.footprints.len(), board.copper_layer_count);
-    crate::receipt::opened(s, "pic_programmer", 380, footprints, layers, Some(("KiCad 10.0".to_owned(), 4)));
+    crate::receipt::opened(s, "pic_programmer", 380, footprints, layers, Some(("KiCad 10.0".to_owned(), 3, false)));
 }
```

## Evidence and remaining checks

Commit 1bf414bdf covers steps 1 through 5 on the prepared base. The new v02 commit 77b2c18fa changes only docs/progress/release-exec.md. Merge base remains 29b93192e.

Rustfmt parsed all 11 Rust files and the three patched O-L files. The patch passed git apply --check on fc077351b in a temporary index and on O-L's working tree. No other checkout changed. A plain three-line-context check of the Preferences diff failed against U4l, U-1 and O-L. All removed lines still match in a zero-context check. Resolve the adjacent changes by keeping preferences_ok_in pub(crate) with U4l's finish_grid_edit and U-1's layer_name_error validation. In apply_preferences keep O-L's hints_on assignment above the work_like.is_none() branch. Keep PointerHints and WorkLike in Row.

T-C owns all execution. For each break below, change only the specified line, run the named test from done/T4a.md with the kelvin-app filter, observe its failure and restore that line before the next break.

1. In shell/mod.rs work_like_in replace `habits.save(dir);` with `habits::Habits::KELVIN.save(dir);`. The first KiCad JSON assertion for two_finger_pans must fail.
2. In shell/palette/enable.rs change only the WorkLikeKicad arm's `Some("Already on.")` to `None`. The first disabled reason must fail.
3. In shell/stage.rs scroll replace `touchpad_pans: s.ui.habits.two_finger_pans,` with `touchpad_pans: true,`. The post-switch flag must fail on every platform. The pan-before assertion runs on macOS.
4. In first_run/mod.rs first_run_open replace `self.work_like(true, true);` with `self.work_like(false, true);`. The imported preset and habits assertion must fail.

Restore all four lines. Run `blaze test -p kelvin-app work_like`, `blaze test -p kelvin-app habits` and O2a's existing-setup regression `blaze test -p kelvin-app showing_the_screen_again_keeps_the_keymap_preset_and_the_agent_bar_of_a_set_up_user`. Include the comments gate in batch proof. Render and inspect palette-work-like, preferences-mouse and preferences-invalid against design-bar §8. Check both switch directions and the single receipt with keys, without keys and on reimport. The lane ran no builds, tests, gates or renders.
