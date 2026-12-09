# U3a The copy table: every app string the sweep marked, replaced

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: every row has its replacement written; the executor changes one literal per row. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (reads the diff against the table and opens the pictures of twenty scenes) |
| Size | L, about 253 changed lines in 70 files (193 rows: CASE 13, EMPTY 9, ERR 31, JARGON 2, KICAD 13, LEAK 6, TERM 16, TONE 4, TYPO 12, VAGUE 87); two commits, the first for the rows up to COPY-0150 |
| Depends on | U1a (the dialog texts that U1b and U1c rewrite are migrated first; rows in files they own are left to them and ticked off in the table), U0f |
| Blocks | U3b (the glossary check passes only after this table is done) |
| Owns | the string literals named in the table (`crates/app/src/...`); no other change in those files |
| Shares | the files of U1b and U1c (a row that lies in a dialog they migrate is done by whoever touches the file second; rebase and re-check the table), `shell/confirm.rs` with U2e (the `confirm-*` titles, rows COPY-0182 to COPY-0185), `shell/palette/*` with T3d and O3a |

## Outcome

- Every row of the table below is applied: the string on the screen reads as the replacement column says, in the glossary's form (`docs/polish/glossary.md`: US English, sentence case with a full stop for messages, Title Case for menus and buttons, "…" never "...", "folder" never "directory").
- Rows of fault MOD (platform key names) go to U3d, rows of fault UNIT go to U2f, and the 67 rows in `crates/engine` and `crates/ax` go to U3e. After this package the sweep has no open app row except those three groups.

## Findings covered

The unit of work is a row of the copy sweep, not an audit finding; the sweep gives a fault code, not a severity (VAGUE, ERR and LEAK rows are what a new user meets first: `copy-sweep.md`, "The 30 worst strings").

### The table

| Row | Fault | Where | String as written | Replacement |
| --- | --- | --- | --- | --- |
| COPY-0020 | ERR | `app/src/calculator/panels/resistor_calculator.rs:84` | `Internal error: {error}` | `This value could not be calculated: {error}. Check the inputs and try again.` |
| COPY-0021 | ERR | `app/src/calculator/panels/electrical_spacing_iec60664.rs:125` | `Error` | `Could not calculate. Check the inputs and try again.` |
| COPY-0022 | ERR | `app/src/calculator/panels/electrical_spacing_iec60664.rs:141` | `Error` | `Could not calculate. Fill in every input and try again.` |
| COPY-0023 | ERR | `app/src/calculator/panels/fusing_current.rs:67` | `Error` | `Could not calculate. Check the inputs and try again.` |
| COPY-0024 | ERR | `app/src/calculator/panels/transline.rs:111` | `Error` | `Could not calculate. Check the inputs and try again.` |
| COPY-0025 | ERR | `app/src/calculator/regulator_book.rs:130` | `{error}\nData file error.` | Put the cause first and name the action: `The regulator data file could not be read: {error}. Fix the file or choose another data file.` |
| COPY-0026 | ERR | `app/src/calculator/regulator_book.rs:151` | `Unable to write file '{file}'` | `The data file '{file}' could not be written: {error}. Choose another file.` |
| COPY-0027 | ERR | `app/src/calculator/regulator_book.rs:196` | `Unable to read data file '{file}'.` | `The data file '{file}' could not be read: {error}. Fix the file or choose another data file.` |
| COPY-0028 | ERR | `app/src/navlib/session.rs:211` | `NlCreate failed with {code:#x}` | `The space mouse could not be started (code {code}). Check that the device is connected, then try again.` |
| COPY-0029 | ERR | `app/src/shell/netlist.rs:124` | `{name} Command error. Return code {}.` | Show the exporter's own output text and say to check the exporter command |
| COPY-0030 | ERR | `app/src/gerbview/export.rs:147` | `Failed to create file '{path}'.` | `'{path}' could not be written: {error}. Choose another folder.` |
| COPY-0031 | ERR | `app/src/shell/board_outputs.rs:262` | `Failed to create file '{file}'.` | `'{file}' could not be written: {error}. Choose another output folder.` |
| COPY-0032 | ERR | `app/src/shell/board_outputs.rs:264` | `Failed to create file '{file}'.` | `'{file}' could not be written: {error}. Choose another output folder.` |
| COPY-0033 | ERR | `app/src/shell/board_outputs.rs:286` | `Failed to create file '{file}'.` | `'{file}' could not be written: {error}. Choose another output folder.` |
| COPY-0034 | ERR | `app/src/pcm_dialog/work.rs:161` | `Could not open archive file.` | `The package archive could not be opened: {error}. Download it again.` |
| COPY-0035 | ERR | `app/src/pcm_dialog/work.rs:204` | `Could not write '{path}'.` | `'{path}' could not be written: {error}. Check the folder permissions.` |
| COPY-0036 | ERR | `app/src/shell/chooser.rs:540` | `Error loading symbol {name} from library '{library}'.` | Append the cause and `Choose another symbol or library.` |
| COPY-0037 | ERR | `app/src/shell/sheet_image.rs:35` | `Failed to copy image to clipboard` | `The image could not be copied to the clipboard: {error}.` |
| COPY-0038 | ERR | `app/src/simulator/export.rs:57` | `Failed to copy image to clipboard` | `The image could not be copied to the clipboard: {error}.` |
| COPY-0039 | ERR | `app/src/viewer3d/export.rs:132` | `Failed to copy image to clipboard` | `The image could not be copied to the clipboard: {error}.` |
| COPY-0040 | ERR | `app/src/library_tables/mod.rs:431` | `Unable to load library table.` | `The library table could not be loaded: {error}. Fix the table file, then load it again.` |
| COPY-0041 | ERR | `app/src/library_tables/mod.rs:487` | `Failed to save design block library file '{file}'.` | Append the cause like its siblings |
| COPY-0042 | ERR | `app/src/shell/library_open.rs:53` | `Could not start the program: {error}` | Name the program being started |
| COPY-0043 | ERR | `app/src/shell/print_board.rs:102` | `The print command of the system failed: {}` | Name the print command and show its output |
| COPY-0044 | ERR | `app/src/viewer3d/studio.rs:411` | `Studio capture failed` | `The studio picture could not be rendered: {error}. Try again.` |
| COPY-0045 | ERR | `app/src/setup/import.rs:79` | `Error importing settings from board:\nAssociated project file {path} could not be loaded` | `The settings could not be imported from {file}: {error}. Open the board in Kelvin first, then import again.` |
| COPY-0046 | ERR | `app/src/dialogs/page_settings.rs:233` | `Error loading drawing sheet` | `The drawing sheet could not be loaded: {error}.` |
| COPY-0047 | ERR | `app/src/shell/words.rs:214` | `Kelvin cannot do this here` | `Kelvin cannot do this yet. Use the board tools instead.` (or name the refused action in user words) |
| COPY-0084 | ERR | `app/src/lib_properties/fields.rs:100` | `The text size of the field {:?} is not a length above 0.` | `The text size of the field '{name}' must be a length above 0.` |
| COPY-0085 | ERR | `app/src/remote_panel/interactive.rs:243` | `page {:?} x {:?} at ratio {:?}, region {} x {}` | Format the numbers plainly: `page {w} x {h} at ratio {ratio}, region …` |
| COPY-0087 | ERR | `app/src/database_settings/mod.rs:81` | `No connection to database` | `No connection to the database: {cause}. Check the connection settings and reconnect.` |
| COPY-0091 | JARGON | `app/src/viewer3d/stock_models.rs:42` | `The stand-ins stay until you try again.` | `Simple placeholder models stay until you try again.` |
| COPY-0092 | JARGON | `app/src/calculator/regulator_book.rs:17` | `No data filename to save modifications.` | `No data file is chosen to save the changes in.` |
| COPY-0093 | TERM | `app/src/project_manager/files.rs:314` | `New Directory...` | `New Folder…` |
| COPY-0094 | TERM | `app/src/project_manager/files.rs:317` | `Open Directory in File Explorer` | `Open in Finder` on macOS / `Open in File Explorer` on Windows, with "folder" in the label |
| COPY-0095 | TERM | `app/src/project_manager/tree_ops.rs:102` | `Create New Directory` | `Create New Folder` |
| COPY-0096 | TERM | `app/src/project_manager/tree_ops.rs:102` | `Directory name:` | `Folder name:` |
| COPY-0097 | TERM | `app/src/pcm_dialog/view.rs:280` | `Open Package Directory` | `Open Package Folder` |
| COPY-0098 | TERM | `app/src/preferences/pages.rs:153` | `Project directory` | `Project folder` |
| COPY-0099 | TERM | `app/src/preferences/pages.rs:153` | `User data directory` | `User data folder` |
| COPY-0100 | TERM | `app/src/shell/plugin_directory.rs:37` | `Plugin Directory` | `Plugin Folder` |
| COPY-0101 | TERM | `app/src/shell/plugin_directory.rs:41` | `The plugin directory '{path}' does not exist.  Create it?` | `The plugin folder '{path}' does not exist. Create it?` |
| COPY-0103 | TERM | `app/src/shell/board_outputs.rs:134` | `Path of the directory to write` | `Path of the output folder` |
| COPY-0104 | TERM | `app/src/shell/board_outputs.rs:295` | `Cannot export BOM: there are no footprints on the PCB.` | `Cannot export BOM: there are no footprints on the board.` |
| COPY-0107 | TERM | `app/src/shell/import.rs:58` | `This project file contains multiple PCB and schematic combinations. Enter the id of the one to import in Sch… | `…multiple board and schematic combinations…` |
| COPY-0108 | TERM | `app/src/fields_table/panel.rs:294` | `Delete preset` | Pick one verb (decision list: Delete) |
| COPY-0109 | TERM | `app/src/shell/tools/pair_card.rs:250` | `Remove preset` | Pick one verb (decision list: Delete) |
| COPY-0110 | TERM | `app/src/setup/import.rs:27` | `Import Settings from Another Board…` | `Import Preferences from Another Board…` |
| COPY-0111 | TERM | `app/src/setup/import.rs:28` | `Import Settings from Another Project…` | `Import Preferences from Another Project…` |
| COPY-0112 | VAGUE | `app/src/dialogs/page_settings.rs:120` | `OK` | `Save page settings` |
| COPY-0113 | VAGUE | `app/src/dialogs/pcb/board_footprint_properties.rs:59` | `OK` | `Save footprint changes` |
| COPY-0114 | VAGUE | `app/src/dialogs/pcb/design_block_properties.rs:64` | `OK` | `Save design block changes` |
| COPY-0115 | VAGUE | `app/src/dialogs/pcb/footprint_properties.rs:70` | `OK` | `Save footprint changes` |
| COPY-0116 | VAGUE | `app/src/dialogs/pcb/grid_origin.rs:28` | `OK` | `Set grid origin` |
| COPY-0117 | VAGUE | `app/src/dialogs/pcb/group_properties.rs:33` | `OK` | `Save group changes` |
| COPY-0118 | VAGUE | `app/src/dialogs/pcb/pad_properties.rs:186` | `OK` | `Save pad changes` |
| COPY-0119 | VAGUE | `app/src/dialogs/pcb/pad_properties.rs:207` | `OK` | `Save pad changes` |
| COPY-0120 | VAGUE | `app/src/dialogs/pcb/pair_dimensions.rs:30` | `OK` | `Save dimensions` |
| COPY-0121 | VAGUE | `app/src/dialogs/pcb/router_settings.rs:56` | `OK` | `Save router settings` |
| COPY-0122 | VAGUE | `app/src/dialogs/pcb/rule_area_properties.rs:64` | `OK` | `Save rule area changes` |
| COPY-0123 | VAGUE | `app/src/dialogs/pcb/table_properties.rs:48` | `OK` | `Save table changes` |
| COPY-0124 | VAGUE | `app/src/dialogs/pcb/track_via_properties.rs:123` | `OK` | `Save track and via changes` |
| COPY-0125 | VAGUE | `app/src/dialogs/pcb/tuning_settings.rs:38` | `OK` | `Save tuning changes` |
| COPY-0126 | VAGUE | `app/src/dialogs/pcb/zone_manager.rs:48` | `OK` | `Apply zone changes` |
| COPY-0127 | VAGUE | `app/src/dialogs/pcb/zone_properties.rs:162` | `OK` | `Save zone changes` |
| COPY-0128 | VAGUE | `app/src/dialogs/pcb/zone_properties.rs:183` | `OK` | `Save teardrop changes` |
| COPY-0129 | VAGUE | `app/src/dialogs/pcb/zone_properties.rs:204` | `OK` | `Convert zone` |
| COPY-0130 | VAGUE | `app/src/dialogs/pcb/zone_properties.rs:225` | `OK` | `Convert zone` |
| COPY-0131 | VAGUE | `app/src/dialogs/pcb/zone_properties.rs:246` | `OK` | `Save zone changes` |
| COPY-0132 | VAGUE | `app/src/dialogs/sch/field_properties.rs:69` | `OK` | `Save text changes` |
| COPY-0133 | VAGUE | `app/src/dialogs/sch/field_properties.rs:90` | `OK` | `Save text changes` |
| COPY-0134 | VAGUE | `app/src/dialogs/sch/image_properties.rs:34` | `OK` | `Save image changes` |
| COPY-0135 | VAGUE | `app/src/dialogs/sch/lib_shape_properties.rs:44` | `OK` | `Save shape changes` |
| COPY-0136 | VAGUE | `app/src/dialogs/sch/pin_alternates.rs:32` | `OK` | `Save alternate functions` |
| COPY-0137 | VAGUE | `app/src/dialogs/sch/pin_properties.rs:80` | `OK` | `Save pin changes` |
| COPY-0138 | VAGUE | `app/src/dialogs/sch/table_properties.rs:54` | `OK` | `Save table changes` |
| COPY-0139 | VAGUE | `app/src/advanced_config_dialog/view.rs:65` | `OK` | `Save configuration` |
| COPY-0140 | VAGUE | `app/src/calculator/regulator_dialogs.rs:140` | `OK` | `Save regulator` / `Remove regulator` per dialog kind |
| COPY-0141 | VAGUE | `app/src/check_job/view.rs:62` | `OK` | `Run checks` |
| COPY-0142 | VAGUE | `app/src/configure_paths/view.rs:79` | `OK` | `Save paths` |
| COPY-0143 | VAGUE | `app/src/destination_dialog/view.rs:50` | `OK` | `Save destination` |
| COPY-0144 | VAGUE | `app/src/embedded_files/view.rs:94` | `OK` | `Extract file` |
| COPY-0145 | VAGUE | `app/src/fields_table/variants.rs:140` | `OK` | `Save variant name` |
| COPY-0146 | VAGUE | `app/src/footprint_assignment/view.rs:487` | `OK` | `Save assignments` |
| COPY-0147 | VAGUE | `app/src/fp_fields/view.rs:192` | `OK` | `Save field changes` |
| COPY-0148 | VAGUE | `app/src/job_settings/view.rs:104` | `OK` | `Save job settings` |
| COPY-0149 | VAGUE | `app/src/lib_fields/view.rs:350` | `OK` | `Save and close` (and rename Apply to `Apply and stay`) |
| COPY-0150 | VAGUE | `app/src/lib_links/view.rs:84` | `OK` | `Save links` |
| COPY-0151 | VAGUE | `app/src/lib_properties/view.rs:251` | `OK` | `Save properties` |
| COPY-0152 | VAGUE | `app/src/library_tables/options.rs:220` | `OK` | `Save options` |
| COPY-0153 | VAGUE | `app/src/library_tables/view.rs:207` | `OK` | `Save library tables` |
| COPY-0154 | VAGUE | `app/src/pad_table/view.rs:202` | `OK` | `Save pad changes` |
| COPY-0155 | VAGUE | `app/src/pin_table/view.rs:315` | `OK` | `Save pin changes` |
| COPY-0156 | VAGUE | `app/src/preferences/view.rs:367` | `OK` | `Save name` |
| COPY-0157 | VAGUE | `app/src/preferences/view.rs:385` | `OK` | `Save grid` |
| COPY-0158 | VAGUE | `app/src/preferences/view.rs:524` | `OK` | `Save preferences` |
| COPY-0159 | VAGUE | `app/src/project_manager/view.rs:278` | `OK` | `Close` |
| COPY-0160 | VAGUE | `app/src/project_manager/view.rs:335` | `OK` | `Close` |
| COPY-0161 | VAGUE | `app/src/render_job/view.rs:140` | `OK` | `Start render` (or the verb the handler performs) |
| COPY-0162 | VAGUE | `app/src/setup/mod.rs:605` | `OK` | Verb of the page being confirmed |
| COPY-0163 | VAGUE | `app/src/setup/stackup.rs:455` | `OK` | `Apply adjustment` |
| COPY-0164 | VAGUE | `app/src/shell/chooser_columns.rs:176` | `OK` | `Show columns` |
| COPY-0165 | VAGUE | `app/src/shell/inspector/color.rs:320` | `OK` | `Use this color` |
| COPY-0166 | VAGUE | `app/src/shell/palette/about.rs:151` | `OK` | `Close` |
| COPY-0167 | VAGUE | `app/src/sim_model_dialog/view.rs:361` | `OK` | `Save model` |
| COPY-0168 | VAGUE | `app/src/simulator/analysis_view.rs:198` | `OK` | `Apply analysis settings` |
| COPY-0169 | VAGUE | `app/src/simulator/view.rs:354` | `OK` | `Apply format` |
| COPY-0170 | VAGUE | `app/src/viewer3d/export_dialog.rs:248` | `OK` | `Export` |
| COPY-0171 | VAGUE | `app/src/viewer3d/models_panel.rs:448` | `OK` | `Save model choices` |
| COPY-0172 | VAGUE | `app/src/viewer3d/select_model.rs:340` | `OK` | `Use this model` |
| COPY-0173 | VAGUE | `app/src/shell/confirm.rs:140` | `OK` | Each caller passes its verb (the `buttons` list already supports named replies) |
| COPY-0174 | VAGUE | `app/src/shell/confirm.rs:222` | `OK` | Verb of the caller's question |
| COPY-0175 | VAGUE | `app/src/shell/confirm.rs:310` | `Yes` | Each caller passes its verb pair (the constructor is shared by many questions) |
| COPY-0176 | VAGUE | `app/src/shell/confirm.rs:310` | `No` | Verb pair per caller (e.g. `Save changes` / `Discard changes`) |
| COPY-0177 | VAGUE | `app/src/shell/confirm.rs:445` | `OK` | `Use this text` |
| COPY-0178 | VAGUE | `app/src/shell/confirm.rs:470` | `OK` | `Use this choice` |
| COPY-0179 | VAGUE | `app/src/shell/confirm.rs:481` | `OK` | Verb of the caller's question |
| COPY-0180 | VAGUE | `app/src/shell/confirm.rs:608` | `OK` | Verb of the caller's question |
| COPY-0181 | VAGUE | `app/src/shell/confirm.rs:668` | `OK` | Verb of the caller's question |
| COPY-0182 | VAGUE | `app/src/shell/confirm.rs:158` | `Question` | Require the caller's subject as the title |
| COPY-0183 | VAGUE | `app/src/shell/confirm.rs:159` | `Warning` | Require the caller's subject as the title |
| COPY-0184 | VAGUE | `app/src/shell/confirm.rs:160` | `Error` | Require the caller's subject (which file or item failed) as the title |
| COPY-0185 | VAGUE | `app/src/shell/confirm.rs:161` | `Message` | Require the caller's subject as the title |
| COPY-0186 | VAGUE | `app/src/project_manager/mod.rs:479` | `Message` | `No text editor selected` |
| COPY-0187 | VAGUE | `app/src/project_manager/tree_ops.rs:152` | `Error` | `Could not move '{file}'` |
| COPY-0188 | VAGUE | `app/src/destination_dialog/view.rs:44` | `Yes` | `Use relative path` / `Use absolute path` |
| COPY-0189 | VAGUE | `app/src/destination_dialog/view.rs:45` | `No` | `Use absolute path` |
| COPY-0190 | VAGUE | `app/src/setup/rule_editor/view.rs:687` | `No` | `Discard changes` |
| COPY-0191 | VAGUE | `app/src/setup/rule_editor/view.rs:688` | `Yes` | `Save changes` |
| COPY-0192 | VAGUE | `app/src/shell/palette/hotkeys.rs:346` | `No` | `Keep the old binding` |
| COPY-0193 | VAGUE | `app/src/shell/palette/hotkeys.rs:351` | `Yes` | `Keep both bindings` |
| COPY-0194 | VAGUE | `app/src/library_tables/view.rs:187` | `Yes` | `Overwrite` |
| COPY-0195 | VAGUE | `app/src/library_tables/view.rs:187` | `No` | `Cancel` |
| COPY-0196 | VAGUE | `app/src/gerbview/draw_params.rs:157` | `Apply` | `Use these settings` |
| COPY-0197 | VAGUE | `app/src/lib_fields/view.rs:349` | `Apply` | `Apply and stay` |
| COPY-0198 | VAGUE | `app/src/shell/palette/form.rs:1692` | `Apply` | Use the form's verb/title as the button text |
| COPY-0199 | EMPTY | `app/src/embedded_files/view.rs:72` | `No files are embedded.` | `No files are embedded. Add a file with Add File…` |
| COPY-0200 | EMPTY | `app/src/setup/embedded.rs:84` | `No files are embedded.` | `No files are embedded. Add a file with Add File…` |
| COPY-0201 | EMPTY | `app/src/pcm_dialog/view.rs:414` | `No repositories.` | `No repositories. Add a repository to see its packages.` |
| COPY-0202 | EMPTY | `app/src/preferences/view.rs:349` | `No user layer has a name.` | `No user layer has a name. Name a layer to override its display name.` |
| COPY-0203 | EMPTY | `app/src/project_manager/new.rs:73` | `No templates were found.` | `No templates were found. Check the templates folder in Configure Paths, or start empty.` |
| COPY-0204 | EMPTY | `app/src/shell/sheet_sync.rs:305` | `None` | `No matching sheet pins. Connect a pin and its label, then synchronize.` |
| COPY-0205 | EMPTY | `app/src/shell/sheet_sync.rs:331` | `None` | `None yet. Labels appear here after matching.` (name what belongs in the list) |
| COPY-0206 | EMPTY | `app/src/project_manager/new.rs:108` | `Create` (button shown disabled at new.rs:109-110) | Inline reason under the form, e.g. `Choose a project name and folder to create the project.` |
| COPY-0207 | EMPTY | `app/src/project_manager/welcome.rs:288` | `No board in this project` | `No board in this project. Create one from the board actions.` |
| COPY-0208 | TONE | `app/src/calculator/panels/rf_attenuators.rs:90` | `Error! Attenuation more than {} dB` | `The attenuation is more than {} dB. Lower the attenuation and try again.` |
| COPY-0209 | TONE | `app/src/dialogs/pcb/imported_layers.rs:15` | `All required layers (marked with '*') must be matched. Please click 'Auto-Match Layers' to automatically mat… | `All required layers (marked with '*') must be matched. Click Auto-Match Layers to match the remaining layers.` |
| COPY-0210 | TONE | `app/src/shell/export_3d.rs:220` | `Please save the board before exporting STEP.` | `Save the board before exporting STEP.` |
| COPY-0218 | TONE | `app/src/database_settings/mod.rs:71` | `Connected to database successfully` | `Connected to the database.` |
| COPY-0228 | CASE | `app/src/shell/tools/inspect_pick.rs:30` | `Select item for constraints resolution... · Esc cancels` | `Select item for constraints resolution… · Esc cancels` |
| COPY-0229 | CASE | `app/src/shell/tools/inspect_pick.rs:31` | `Select first item for clearance resolution... · Esc cancels` | `Select first item for clearance resolution… · Esc cancels` |
| COPY-0230 | CASE | `app/src/shell/tools/inspect_pick.rs:32` | `Select second item for clearance resolution... · Esc cancels` | `Select second item for clearance resolution… · Esc cancels` |
| COPY-0231 | CASE | `app/src/shell/tools/pick.rs:90` | `Select a reference Rule Area to copy from... · click a rule area · Esc cancels` | `Select a reference Rule Area to copy from… · click a rule area · Esc cancels` |
| COPY-0232 | CASE | `app/src/pad_table/mod.rs:66` | `...` (`INDETERMINATE` cell text) | `…` (or the mixed-values sentinel the tables already use) |
| COPY-0233 | CASE | `app/src/calculator/panels/regulators.rs:119` | `{}V [{}V ... {}V]` | `{}V [{}V … {}V]` |
| COPY-0234 | CASE | `app/src/calculator/panels/electrical_spacing_iec60664.rs:81` | `PD4: Continuous conductivity occurs due to conductive dust, rain, ...` | `PD4: Continuous conductivity occurs due to conductive dust or rain.` |
| COPY-0235 | CASE | `app/src/gerbview/list.rs:145` | `{}...{}` | `{head}…{tail}` with the ellipsis character |
| COPY-0236 | CASE | `app/src/syntax_help/pcb_text.rs:31` | `F.Cu, B.Cu, F.SilkS...` | `F.Cu, B.Cu, F.SilkS…` |
| COPY-0237 | CASE | `app/src/syntax_help/sch_text.rs:31` | `0, 1, 2... (0-based)` | `0, 1, 2… (0-based)` |
| COPY-0238 | CASE | `app/src/shell/plot.rs:78 (text changed, find by the proposed text)` | `Background Color` | `Background color` (labels inside a dialog are sentence case per the glossary) |
| COPY-0239 | CASE | `app/src/setup/bom_presets.rs:106` | `Delete Preset` | `Delete preset` |
| COPY-0240 | CASE | `app/src/dialogs/pcb/delete_items.rs:11` | `Items to Delete` | `Items to delete` |
| COPY-0246 | TYPO | `app/src/dialogs/pcb/create_array.rs:33` | `Value -1,  0 or 1 disable this option.` | `Value -1, 0 or 1 disables this option.` |
| COPY-0247 | TYPO | `app/src/calculator/panels/regulators.rs:372` | `For 3 terminal regulators only, the  Adjust pin current.` | `For 3-terminal regulators only, the Adjust pin current.` |
| COPY-0248 | TYPO | `app/src/setup/stackup.rs:700` | `All dielectric  thickness layers are locked` | `All dielectric thickness layers are locked.` (also add the full stop) |
| COPY-0249 | TYPO | `app/src/preferences/field_names.rs:19` | `This may result in what appears to be duplicate field names but are actually unique names differing only by … | `…duplicate field names that are actually unique names differing only by white-space characters.` |
| COPY-0250 | TYPO | `app/src/calculator/panels/electrical_spacing_iec60664.rs:69 (text changed, find by the proposed text)` | `OVC II: … (eg: appliances, portable tools, household loads). OVCIII applies … OVC III :  Equipment … (eg: el… | `OVC II: … (e.g. appliances, portable tools, household loads). OVC III applies … OVC III: Equipment …` |
| COPY-0251 | TYPO | `app/src/calculator/panels/electrical_spacing_iec60664.rs:75 (text changed, find by the proposed text)` | `Reinforced: Single insulation … ( which is two separate basic insulations, in case one of them fails  ).` | `Reinforced: Single insulation … (which is two separate basic insulations, in case one of them fails).` |
| COPY-0252 | TYPO | `app/src/calculator/panels/electrical_spacing_iec60664.rs:91` | `Printed wiring material can benefit of a creepage distance reduction for RMS voltages lower than 1000V` | `Printed wiring material can benefit from a creepage distance reduction for RMS voltages lower than 1000 V.` |
| COPY-0253 | TYPO | `app/src/dialogs/pcb/multichannel.rs:20` | `No Rule Areas to repeat layout to have been found.` | `No Rule Areas were found to repeat the layout to.` |
| COPY-0254 | TYPO | `app/src/library_tables/mod.rs:455` | `File '{file}' already exists. Do you want overwrite this file?` | `File '{file}' already exists. Do you want to overwrite this file?` |
| COPY-0255 | TYPO | `app/src/library_tables/mod.rs:456` | `Folder '{folder}' already exists. Do you want overwrite any existing footprints?` | `Folder '{folder}' already exists. Do you want to overwrite any existing footprints?` |
| COPY-0256 | TYPO | `app/src/library_tables/mod.rs:457` | `Folder '{folder}' already exists. Do you want overwrite any existing design blocks?` | `Folder '{folder}' already exists. Do you want to overwrite any existing design blocks?` |
| COPY-0259 | TYPO | `app/src/start_wizard/view_kicad.rs:32` | `Preferences and colour themes` | `Preferences and color themes` |
| COPY-0274 | LEAK | `app/src/shell/props.rs:404` | `Kelvin cannot set a footprint field by name yet: the engine has no setter for it.` | `Kelvin cannot set this field by name yet.` |
| COPY-0275 | LEAK | `app/src/shell/props.rs:463` | `Kelvin cannot set this property yet: the setter is not ported.` | `Kelvin cannot set this property yet.` |
| COPY-0276 | LEAK | `app/src/shell/props.rs:469` | `Kelvin cannot set this property yet: the setter needs {}.` | `Kelvin cannot set this property yet: {need, in user words}.` |
| COPY-0277 | LEAK | `app/src/shell/checks.rs:423` | `The library tables are the files fp-lib-table of the project and of the user settings. This build has no lib… | `…Open the library tables in the project manager to edit them.` (or remove the menu entry) |
| COPY-0278 | LEAK | `app/src/preferences/appearance.rs:187` | `The choice could not be saved to kelvin.json.` | `The choice could not be saved: {error}. Try again.` |
| COPY-0279 | LEAK | `app/src/viewer3d/stock_models.rs:71` | `This machine has no user cache folder (HOME is not set).` | `Kelvin has no folder for downloaded 3D models on this machine.` |
| COPY-0280 | KICAD | `app/src/navlib/session.rs:30` | `KiCAD Eeschema` | `Schematic Editor` |
| COPY-0281 | KICAD | `app/src/shell/kicad_action.rs:112` | `Allow unconstrained pin swaps is off in the Eeschema editing options.` | `Allow unconstrained pin swaps is off in the schematic preferences.` (point at the actual Kelvin setting) |
| COPY-0282 | KICAD | `app/src/shell/import.rs:83` | `Choose which one should be imported to KiCad.` | `Choose which one to import.` |
| COPY-0283 | KICAD | `app/src/project_manager/mod.rs:479` | `No text editor selected in KiCad.  Please choose one.` | `No text editor is selected. Choose one in Preferences.` |
| COPY-0284 | KICAD | `app/src/pcm_dialog/mod.rs:397` | `This package version is incompatible with your KiCad version or platform. Press Install again to install it … | `…incompatible with your Kelvin version or platform…` |
| COPY-0285 | KICAD | `app/src/pcm_dialog/view.rs:228` | `This version does not match your KiCad version or platform.` | `This version does not match your Kelvin version or platform.` |
| COPY-0286 | KICAD | `app/src/bom_dialog/help.rs:23` | `The default settings present several generator script options, although some additional scripts are installe… | `…some additional scripts are installed with Kelvin…` |
| COPY-0287 | KICAD | `app/src/bom_dialog/help.rs:26` | `Internally, KiCad creates an intermediate netlist file in XML format… KiCad runs the BOM generator scripts…` | Replace both subjects with Kelvin |
| COPY-0288 | KICAD | `app/src/bom_dialog/help.rs:32` | `Note: the %O output file parameter does not include a file extension. KiCad will attempt to add an appropria… | `Kelvin will attempt to add an appropriate extension…` |
| COPY-0289 | KICAD | `app/src/dialogs/sch/rescue.rs:36` | `This schematic currently uses the project symbol library list look up method… KiCad will attempt to map the … | Rewrite with Kelvin as the subject, single spaces, and the setting's own name: `Kelvin will map the existing symbols to the new symbol library table…` |
| COPY-0290 | KICAD | `app/src/pcm_dialog/work.rs:33` | `KiCad's documents folder is unknown.` | `Kelvin's documents folder is unknown.` |
| COPY-0291 | KICAD | `app/src/pcm_dialog/work.rs:34` | `KiCad's settings folder is unknown.` | `Kelvin's settings folder is unknown.` |
| COPY-0292 | KICAD | `app/src/pcm_dialog/work.rs:35` | `KiCad's cache folder is unknown.` | `Kelvin's cache folder is unknown.` |

## How the code works today

- Source. `docs/audit/2026-12-09/copy-sweep.md` lists 292 rows (fault counts: CASE 22, EMPTY 9, ERR 68, JARGON 5, KICAD 13, LEAK 6, MOD 19, TERM 19, TONE 15, TYPO 16, UNIT 13, VAGUE 87). Each row has the path and line at the time of the sweep. This plan re-anchored every row against the live tree by searching the literal near the line: 279 rows are on the line the sweep gave, 6 moved by one to a few lines (the table shows the live line), 7 changed text since the sweep (COPY-0002; COPY-0059; COPY-0238; COPY-0250; COPY-0251; COPY-0267; COPY-0273: find them by the replacement column and check whether the fault still stands; if the string is already fixed, tick the row "done by someone else").
- What a row is: one string literal that reaches the screen. The fix is a literal edit in most rows; where the sweep says "pass the user's unit" or "show the cause" (rows of ERR with `{error}` in the replacement) the call site already holds the value (`Err(e)` is in scope; the sweep checked this per row, columns "what is wrong" and "replacement").
- The rules that decide a replacement are the glossary's (`docs/polish/glossary.md`, 44 lines): KiCad's text and capitals for menu items, buttons and dialog titles; sentences with a full stop for messages; `…` on screen; engine identifiers never on screen; and a list "Left as KiCad has it, on purpose" (the History label "Edit Properties", the table sentinel "-- mixed values --", "Attempt Finish Selected (Autoroute)") that a row may not change.
- Term decisions the sweep took (`copy-sweep.md`, "Term pairs: decisions"): folder over directory (everywhere shown), Board for the document and PCB Editor for the program, Delete preset (not Remove), Preferences (not Settings) for the settings surface, the platform's own file-manager verb ("Open in Finder" or "Open in File Explorer"), the user's unit everywhere a length shows.

## Work, in order

1. Open `docs/progress/u3a.md` and copy the table below into it with a column "done". Work from the top.
2. For each row: open `Where` at the live line, check the string is the one in the row, replace it by the replacement column. Where the replacement says "plus the bound key" or names a platform, it is not in this package (it is a MOD row; none are in this table). Where the replacement contains `{error}`, `{file}` or another placeholder, the executor keeps the call's own variable names.
3. Rows that name a string that is also in another file (the sweep repeats the same text per site: the 12 `Grid 1 (Alt+1)` rows are MOD, `No files are embedded.` COPY-0199 and COPY-0200 are two sites) get the same replacement at each site.
4. After each 40 rows run `cargo check --workspace --all-targets` and `cargo xtask comments`. After the last row run `cargo xtask theme-check`.
5. When a replacement would change a string that a test asserts (`grep -rn "<old text>" crates/app/src` lists them), change the test's expectation in the same commit; a test that asserted wording only is deleted (AGENTS.md: no test that restates the code).
6. Mark rows that need judgment (a replacement the executor cannot apply because the code differs from the sweep) in the progress file with the reason; do not invent a new wording.

## Proof

- `cargo check --workspace --all-targets` passes; `cargo xtask comments` passes.
- The "done" column of the progress file has no empty cell (rows are done, done by someone else with the commit, or skipped with a reason).
- Twenty scenes are opened by the reviewer, chosen where the rows show: `manager-error`, `confirm-unsaved`, `manager-calculator`, `3d-export-dialog`, `embedded-files`, `pcm-repositories`, `import-non-kicad-board-layers`, `update-footprints`, `plot`, `gerber-export`, `plot-board`, `welcome`, `manager-template`, `preferences`, `hotkeys-conflict` and five more from the table's file column; each string of the table that appears in the picture reads as written in the replacement column. The scene names must exist in `scene_table.rs` (the reviewer checks with `--list-scenes`).
- Greps for `Please `, `Error!` and a literal ending in three full stops, over the files of the table, find no user string.
- Judged against `docs/design-bar.md` section 8 (U0f) where a picture shows the words: the orchestrator opens the scenes listed above; target A.

## Out of scope

- Strings that the sweep did not read (`copy-sweep.md`, "Not covered": the calculator help texts, canvas scripts, dialog bodies without a pattern hit, CLI and agent help prose). A second sweep is a later release.
- Key names (U3d), units (U2f), engine and ax rows (U3e), engine names and UUIDs shown as labels and raw error text (U3c).
- New words for screens that U4* redesign: those packages write their own copy through this table's rules.

## Owner decisions

_None._

## Dropped

- The seven rows whose text changed since the sweep (COPY-0002; COPY-0059; COPY-0238; COPY-0250; COPY-0251; COPY-0267; COPY-0273) may already be fixed; each is checked, not assumed.
