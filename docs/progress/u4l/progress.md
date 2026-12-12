# U4l Preferences

A designer switches grids while routing and changes editor defaults occasionally. The rail should open the active editor's grid directly. The selected row, its edit form and Save should describe the same step. Other settings should be reachable by editor or by search.

The prepared checkout starts at 07a1ee8b4, a descendant of v02. The U-3 batch owns builds, mutations and before/after pictures. No screen has been judged here.

KiCad 10.0.8 on win-pc
- common/eda_base_frame.cpp:1591–1767 registers the tree. common/dialogs/dialog_configure_paths.cpp:122 manages paths. eeschema/dialogs/panel_eeschema_display_options.cpp:40 embeds the grid controls.
- pcbnew/pcbnew.cpp:327,422 uses panel_pcbnew_display_origin.cpp:38,42–57,90–98 for both editors. Only the PCB editor shows an origin choice. The footprint editor writes axis inversions. The named panel_fp_editor_defaults is split into field and graphics defaults.

Integration
- O-L staged Connect agents, unstaged First run and ledger changes inspected separately. Preserve its extra pages, body(s,p), button handlers, hint and ledger state.
- Incoming 0f7021a56 owns scroll wrappers, scroll bars and path treatment. f1ce6bbee owns numeric units. 5bf2becb1 owns modifier words. u3-batch2 includes symbol preview and U4o language work. Keep each on integration.
