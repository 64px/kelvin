/**
 * The Kelvin script API: `execute` in the MCP server and every JavaScript plugin.
 *
 * A script is the body of a function. `return` a value to see it (a lone expression or
 * arrow function also works). All calls are synchronous and return plain data, not promises:
 * await is accepted and not needed, and there is no .then or .catch. There are no imports, files, network
 * or timers. All lengths are integers in nanometres: write mm(1.5), read toMm(x).
 * The y axis points down. Every run is one undo step; a script that throws changes nothing.
 * The facade calls (summary, find, near, measure, drc.local) take names and millimetres, as the MCP tools do,
 * or a string with its unit ("87.63mm"); turn a read into millimetres with toMm(x).
 * apply and query take names and ids; a length there is a whole number of nanometres, mm(1.27),
 * or a string with its unit ("1.27mm"), on a sheet too, where it is a multiple of 100 nm. A
 * fraction is refused.
 * Limits of one run: 5 s of script time, 120 s in all, 256 MB of
 * script memory for the run and its nested plugins, 100,000 kelvin calls, 20,000 applied commands,
 * 32 KB of logs. A result comes back cut, with its size, when it is over 6 KB in the reply of the
 * execute tool or of a plugin run in the MCP server, or over 24 KB elsewhere.
 */

declare const params: Record<string, any>;

declare function mm(millimetres: number): number;
declare function mil(mils: number): number;
declare function toMm(nanometres: number): number;
declare function toMil(nanometres: number): number;

/** One footprint of the board. */
interface Footprint {
  id: string;
  reference: string;
  value: string;
  footprint: string;
  layer: "F.Cu" | "B.Cu";
  x: number;
  y: number;
  path: string;
}

/** One symbol instance of the schematic. */
interface SchSymbol {
  id: string;
  document: string;
  sheet: string;
  page: string;
  reference: string;
  value: string;
  lib_id: string;
  x: number;
  y: number;
  path: string;
}

/** One item of a document. For tracks, vias and zones the label is the net name. */
interface Item {
  id: string;
  kind: string;
  document: string;
  x?: number;
  y?: number;
  label?: string;
}

interface Net { code: number; name: string; class: string; pads: number }

/** A command of the engine: kelvin.help(command) gives its arguments. */
interface Call { command: string; args?: object }

interface ItemChange { document: string; id: string; kind: string }
interface Diff { added: ItemChange[]; removed: ItemChange[]; modified: ItemChange[] }
interface Applied { revision: number; description: string; diff: Diff; output?: any[] }

interface Violation { n?: number; rule: string; severity: "error" | "warning"; text: string; items: { id: string; text: string }[] }
interface Report { errors: number; warnings: number; exclusions: number; rules: { rule: string; severity: "error" | "warning"; count: number }[]; violations: Violation[]; unconnected: Violation[]; parity: Violation[] }

interface Polygon { outline: [number, number][]; holes: [number, number][][] }

/** Thrown by every kelvin call that fails. */
declare class KelvinError extends Error { error: string; target: string; cause: string; hint: string }

/** A part, pad or net name ("U1", "U1.3", "GND"), or [x, y] in mm. */
type Place = string | [number, number];

/** One row of kelvin.find; the fields depend on the kind, such as ref, value, x, y, side for parts (mm). */
type Row = Record<string, string | number | boolean>;

/**
 * File outputs: fab, ibom, model, render3d and layers. Each writes inside the project folder, needs files.write, and writes nothing
 * in a preview. Paths are relative to the project folder, and a link must not lead out of it. No output replaces a KiCad design or library file. A run that writes files lists them in its reply.
 */
interface KelvinExport {
  /** Gerbers, drill files, zip, BOM, placement file, preflight sheet (with a 3D view) and report for a board house: "jlcpcb", "pcbway" or "oshpark". Same call as kelvin.fab; with house "kicad" it writes the plain KiCad package instead. kelvin.export.fab cannot be stopped while it runs. */
  fab(options: { house: string; smd_only?: boolean; drc?: boolean; refill?: boolean; view3d?: boolean; folder?: string }): { house: string; folder: string; files: { path: string; bytes: number }[]; files_more?: number; bom_lines: number; placements: number; passed: number; warnings: number; failed: number; problems: { level: "warn" | "fail"; check: string; detail: string }[]; ready: boolean; preflight: { check: string; status: string; detail: string }[]; next: string[]; would_write?: string };
  /** One offline HTML assembly view with its BOM. */
  ibom(options?: { file?: string; tracks?: boolean }): { file: string; bytes: number; parts: number; bom_lines: number };
  /** A binary glTF (.glb) or a .pcb3d archive of the board. kelvin.export.model cannot be stopped while it runs. */
  model(options: { format: "glb" | "pcb3d"; file?: string; components?: boolean; picture?: boolean }): { file: string; bytes: number };
  /** A PNG of board layers seen from the top, not mirrored: render copper, silkscreen or mask layers to png. layers are KiCad names such as ["F.Cu","Edge.Cuts"]; width 200 to 6000 px (default 2000); margin in mm around the outline (default 3 %), or box [x1,y1,x2,y2] in mm; file defaults to layers/<board>-<layers>.png. */
  layers(options: { layers: string[] | string; file?: string; width?: number; margin?: number; box?: [number, number, number, number]; picture?: boolean }): { file: string; layers: string[]; size: [number, number] };
  /** The studio picture of the board; for a plain 3D render use render {view: "3d"} instead (KiCad's renderer, with copper, mask and silkscreen). Seen from the top or the bottom, straight on (angled: true tilts it), width 200 to 4000 px; file defaults to 3d/<board>-<side>.png. */
  render3d(options?: { side?: "top" | "bottom"; file?: string; width?: number; angled?: boolean; picture?: boolean }): { file: string; side: string; size: [number, number] };
}

/**
 * Parts into the project library libs/kelvin-parts: search, import, datasheet and create. The files are written at once, undo does
 * not remove them, and a preview writes nothing. A preview refuses kelvin.parts.import, which would download.
 */
interface KelvinParts {
  /** LCSC search, exact part numbers first. Needs network. */
  search(query: string, limit?: number): { total: number; exact: boolean; parts: { number: string; mpn: string; manufacturer: string; package: string; stock: number }[]; stale: boolean };
  /** Symbol, footprint and 3D model of one LCSC part. Needs network and files.write. */
  import(options: { number: string; replace?: boolean }): any;
  /**
   * The pin table and land pattern of a datasheet PDF as a part spec: SOIC and SOT-23 packages, from TI
   * board layouts, Microchip land pattern tables and suggested pad layout tables. Needs files.read. Check
   * spec.pins before create.
   */
  datasheet(options: { file: string; package?: string; mpn?: string }): { spec: any; package: string; pin_table_page: number; land_pattern_page: number; body_page: number | null; notes: string[] };
  /** Draws a part spec (`kelvin lib create-part --help` lists the fields). Needs files.write. */
  create(options: { spec: any; replace?: boolean }): { symbol_id: string; footprint_id: string; verification: any; notes: string[] };
}

/** A panel of boards in grid order. Sizes and places are in internal units (nm). */
interface KelvinPanelOptions {
  /** Defaults: 1 row of 2 columns, "tabs", rails "top-bottom". */
  rows?: number; columns?: number; separation?: "tabs" | "v-score"; rails?: "none" | "top-bottom" | "left-right" | "frame";
  rail?: number; gap?: number; tabs?: number; tabWidth?: number; biteDrill?: number; bitePitch?: number;
  fiducials?: boolean; tooling?: number; quarters?: number; alternate?: boolean; house?: string;
  also?: string; alsoCopies?: number; output?: string; drc?: boolean;
}

/**
 * ngspice simulation of the open schematic, in-process: no shell and no file.
 * Needs schematic.read and programs.open: SPICE text can run programs, so a session needs level all, as for every sim.* operation.
 * A run never changes the design. The reply is bounded: at most 3 KB by default, 12 KB with detail: true, numbers rounded to
 * 6 significant digits, each trace cut to points evenly spaced points (first, last, minimum and maximum kept).
 * A run that outlives the call's wait is a job; stopping it returns ok: false with cancelled: true and the points taken so far.
 * Example: kelvin.sim.run({command: ".tran 1u 5m", signals: ["V(out)"], measure: ["max V(out)"]}) on an RC low-pass with resistor R1 and capacitor C1.
 */
interface KelvinSim {
  /** One analysis such as ".op", ".tran 1u 5m" or ".ac dec 10 1 1meg". Without command: the schematic's own simulation directive. signals are names as the reply lists them (such as "V(/out)"); an unknown signal is named in problems with the nearest names. measure holds simulator measurements such as "MAX V(/out)". tune maps a reference to a value such as {R1: "4.7k"}. fourier holds "SIGNAL=FUNDAMENTAL" entries such as "V(/out)=1k". timeout is seconds (default 30, at most 300); points is per trace (default 64, at most 256); detail raises the reply cap to 12 KB; ngspice names the shared library to load. */
  run(options: { command?: string; signals?: string[]; measure?: string[]; tune?: Record<string, string | number>; fourier?: string[]; timeout?: number; points?: number; detail?: boolean; ngspice?: string }): { type: string; command: string; ok: boolean; cancelled?: boolean; signals: string[]; operating_points: { name: string; value: number; unit: string }[]; measurements: { expr: string; value: number | null; unit: string | null; text: string }[]; traces: { signal: string; unit: string; min: number | null; max: number | null; final: number | null; points: [number, number][] }[]; problems: string[] };
}

declare namespace kelvin {

  /** The design in brief: board size (mm), copper layers, counts of parts, nets, tracks, vias, unrouted connections, DRC and ERC state, sheets. With of, one part, pad, net or symbol in detail. */
  function summary(of?: string): object;

  /** One item by id, #handle or name ("R1"), or one row per entry of a list. */
  function item(id: string | string[]): any;

  /**
   * Parts, symbols, pads, nets, tracks, vias, zones, shapes, pins, labels, sheets or fields that match every filter, nearest first with near.
   * The result is an array of rows that also carries matches, showing and the plural of the kind.
   * kelvin.find("track", {net: "GND"}) and kelvin.find("R1") work too.
   * Globs in ref, value, net, name and text (R*, U1?, /USB*). Returns every match unless limit is given.
   * Pins take ref, net, name, near and box; labels net, near and box; sheets none; fields ref, text and field.
   * kelvin.find({kind: "pad", net: "GND", fields: ["pad", "x", "y", "layers"]})
   * kelvin.find({kind: "pin", ref: "U1", fields: ["pin", "name", "net", "type"]})
   */
  function find(query?: { kind?: "part" | "symbol" | "pad" | "net" | "track" | "via" | "zone" | "shape" | "pin" | "label" | "sheet" | "field"; ref?: string | string[]; value?: string | string[]; net?: string | string[]; name?: string; text?: string; field?: string; layer?: string; near?: Place; radius?: number; box?: [number, number, number, number]; fields?: string[]; from?: number; limit?: number }): Row[] & { matches: number; next_from?: number; showing?: string; parts?: Row[]; symbols?: Row[]; pads?: Row[]; nets?: Row[]; tracks?: Row[]; vias?: Row[]; zones?: Row[]; shapes?: Row[]; pins?: Row[]; labels?: Row[]; sheets?: Row[]; fields?: Row[] };

  /** Everything within radius mm (default 5) of a place, grouped by kind, nearest first. */
  function near(place: Place, options?: { radius?: number; limit?: number }): { near: string; radius_mm: number; [kind: string]: any };

  /** Documents with item counts per kind. */
  function documents(): { document: string; kind: string; items: number; counts: Record<string, number> }[];

  /** Items of the board (the default), of "schematic" (all sheets) or of one named document. box is [x1, y1, x2, y2]. */
  function items(filter?: { document?: string; kind?: string; box?: [number, number, number, number] }): Item[];

  /** Footprints of the board. refs is "R1", "R1,R2", "C*" or a list; an exact reference that does not exist throws. */
  function footprints(refs?: string | string[]): Footprint[];

  function footprint(reference: string): Footprint;

  function symbols(refs?: string | string[]): SchSymbol[];

  function nets(): Net[];

  /** The pads of footprints, with their position, net and copper layers. tracks counts the track ends and vias on the pad. */
  function pads(refs?: string | string[]): { id: string; reference: string; number: string; net: string; x: number; y: number; layers: string[]; tracks: number }[];

  function layers(): { active: number; copper_layers: number; layers: { id: number; name: string; user_name: string; copper: boolean; visible: boolean }[] };

  /** The properties of one item by name, as the properties panel names them, such as "Position X", "Orientation", "Net", "Diameter". */
  function properties(id: string): Record<string, any>;

  /** Runs the whole DRC of the board; slow on a large board. kelvin.drc.local checks a region, much faster. */
  const drc: {
    (options?: object): Report;
    /** DRC of one area: box [x1, y1, x2, y2] in mm, the area around near, or the items of parts. Groups violations by rule, positions in mm. */
    local(area: { box?: [number, number, number, number]; near?: Place; radius?: number; parts?: string[]; per_rule?: number }): { check: string; scope: string; revision: number; errors: number; warnings: number; not_checked?: string; took_ms: number; rules: { rule: string; severity: string; count: number; capped?: true; hint: string; violations: { n: number; x: number; y: number; items: string; detail: string }[] }[] };
  };

  /**
   * Edge-to-edge distance in mm between two things, as a DRC clearance would print it: a part (its pads), pad ("U1.3"),
   * net, track or via id, a zone, "C2:courtyard", "outline", or a point [x, y] in mm. gap_mm is negative when
   * they overlap; rule_mm is the clearance the DRC would apply on the layer of the closest pair (null on one
   * net), margin_mm is gap minus rule, and from and to are the two nearest points in mm.
   */
  const measure: {
    (a: Place, b: Place, options?: { layer?: string }): { gap_mm: number; layer: string | null; a: { id?: string; text: string }; b: { id?: string; text: string }; from: [number, number]; to: [number, number]; rule_mm: number | null; margin_mm: number | null; note?: string };
    /** The narrowest track width of a net in mm, and the narrowest via annulus where it changes layer. zones: "not measured" when the net has a pour. */
    neck(net: string, options?: { layer?: string }): { neck_mm: number; at: [number, number]; layer: string; item: { id: string; text: string }; vias: number; track_mm: { min: number; max: number }; length_mm: number; zones?: string };
    /** The fraction of a box (mm) or of a zone outline covered by filled copper of a net on a layer. A stale fill says fill: "stale" instead of a number. */
    coverage(options: { net?: string; layer: string; box?: [number, number, number, number]; zone?: string }): { coverage?: number; area_mm2?: number; covered_mm2?: number; islands?: number; largest_hole_mm2?: number; at_hole?: [number, number]; fill?: string; note?: string };
  };

  /** Runs the whole ERC of the schematic. */
  function erc(options?: object): Report;

  /**
   * The design rules of the open project in mm: board minima, net classes with the nets in each, the patterns that assign them,
   * the copper layer count, the stackup, the custom rules file and count, and the severities that differ from the defaults.
   * kelvin.rules()
   */
  function rules(): { min_track_mm: number; min_clearance_mm: number; min_via_diameter_mm: number; min_via_drill_mm: number; min_annular_mm: number; min_hole_to_hole_mm: number; min_copper_edge_mm: number; min_silk_clearance_mm: number; classes: { name: string; track_mm: number; clearance_mm: number; via_mm: number; via_drill_mm: number; nets: number; diff_width_mm?: number; diff_gap_mm?: number }[]; patterns: { pattern: string; class: string }[]; patterns_more?: number; classes_more?: number; layers: number; stackup: { layer: string; type: string; thickness_mm: number }[]; custom_rules: { file: string; rules: number } | "none"; severities_changed: string[] };

  /**
   * The design review: a rubric of what was checked, what was not and what does not apply, then findings with stable ids, evidence and a fix sentence.
   * Findings page with from and next_from (at most about 2 KB a page); left_undone counts the findings past this page. A finding draws with render {finding: id}.
   * kelvin.review({checks: ["power", "decoupling"]})
   */
  function review(options?: { box?: [number, number, number, number]; checks?: string[]; from?: number }): { rubric: { area: string; state: "checked" | "not checked" | "not applicable"; looked_at?: number; found?: number; why?: string }[]; findings: { id: string; n: number; check: string; severity: string; refs: string[]; nets: string[]; at_mm: [number, number]; what: string; evidence?: { measured: number; limit: number; unit: string }; fix: string }[]; left_undone: number; next_from?: number };

  namespace lib {
    /**
     * Library symbols or footprints that match text, best first, with total and hits (id, description, pins or pads, footprint).
     * kelvin.lib.find("usb c", {kind: "footprint"})
     */
    function find(text: string, options?: { kind?: "symbol" | "footprint"; limit?: number; for?: string }): { total: number; hits: { id: string; description?: string; pins?: number; pads?: number; footprint?: string }[] };

    /**
     * One library symbol: description, keywords, datasheet, default footprint, units, pins (number, name, kind, unit, side) capped at 60 with pins_more, and size in mm.
     * pins is a pattern over pin names and numbers, alternatives separated by |.
     * kelvin.lib.symbol("Device:R")
     * kelvin.lib.symbol("RF_Module:ESP32-S3-MINI-1", {pins: "EN|IO*|3V3"})
     */
    function symbol(id: string, options?: { pins?: string }): { id: string; description?: string; keywords?: string; datasheet?: string; footprint?: string; units: number; unit_names?: string[]; pins: { n: string; name: string; kind: string; unit: number; side: string }[]; pins_more?: number; w_mm: number; h_mm: number };

    /**
     * One library footprint: description, pads collapsed by number and size (at most 40 rows, pads_more past them), size and courtyard in mm, up to 3 user notes and 3D models with presence.
     * kelvin.lib.footprint("Connector_USB:USB_C_Receptacle_GCT_USB4125-xx-x_6P_TopMnt_Horizontal")
     */
    function footprint(id: string): { id: string; description?: string; pads: { n: string; kind: string; shape: string; x: number; y: number; w: number; h: number; drill?: number; count?: number }[]; pads_more?: number; size_mm: [number, number]; courtyard_mm: [number, number]; notes?: string[]; models?: { name: string; present: boolean }[] };

    /**
     * The stock symbol and footprint for a need such as "cap 100nF 0603", with its value, whether the footprint has a 3D model, and a note.
     * kelvin.lib.pick("cap 100nF 0603")
     */
    function pick(need: string): { symbol: string; footprint: string; value: string; model: boolean; note: string };

    /**
     * The configured libraries, at most 40 with more past them. match keeps nicknames containing the text.
     * kelvin.lib.libraries({match: "device"})
     */
    function libraries(options?: { match?: string; kind?: "symbol" | "footprint" }): { libraries: { name: string; kind: string; count: number }[]; more?: number };
  }

  /**
   * Runs engine commands in order as part of this run. Later reads see the changes.
   * If one call of the list fails, none of the list applies and a KelvinError is thrown.
   * With preview the diff is returned and nothing changes.
   * apply("item.move", {ids: [id], dx: mm(1)}) is short for one call.
   * Arguments are read as in the edit tool: ids or names (U1, U1.3, id:<uuid>), lengths as whole nanometres or with a unit ("10mil").
   * board.route takes pad names for from and to: {from: "R4.1", to: "U7.3"}.
   * board.add_track also takes net, checked against the net at its start.
   * board.route also takes waypoints [[x,y],...] in nm, laid as straight segments with no router.
   * symbol.assign_footprints also takes assignments as a map {"R1": "Lib:Name"}.
   */
  function apply(calls: Call | Call[], options?: { preview?: boolean }): Applied;
  function apply(command: string, args: object, options?: { preview?: boolean }): Applied;

  /** Runs body; takes its changes back if it throws a KelvinError or returns false. For try-and-keep-if-valid loops. */
  function attempt<T>(body: () => T): { ok: true; value: T } | { ok: false; value?: T; error?: KelvinError };

  /** Names this point. do {undo: "to:NAME"} takes back everything after it; changes(NAME) compares with it. */
  function checkpoint(name: string): void;

  /** What differs from the saved files, or from a checkpoint: items added, removed and changed, at most 2.5 KB. */
  function changes(since?: "disk" | string): any;

  /** Runs one engine query by name, such as query("item", {id}) for the KiCad text of an item. */
  function query(name: string, args?: object): any;

  /** Without words, the counts and the largest groups of the engine commands and queries. */
  function commands(): { commands: number; queries: number; groups: string; hint: string };
  /** Names and titles of the engine commands and queries whose name or text holds all words. */
  function commands(filter: string): { name: string; kind: "command" | "query"; title: string }[];

  /** The description and the argument schema of one command or query. */
  function help(name: string): { name: string; kind: string; title: string; description: string; args: object };

  /** The references of the parts the user has selected in the app. Empty outside the app. */
  function selection(): string[];

  /** The plugins that mount mcp, with their parameters. */
  function plugins(): { id: string; name: string; description: string; params: object[] }[];

  /** Runs a JavaScript plugin as part of this run and returns its result. */
  function plugin(id: string, params?: Record<string, any>): any;

  namespace board {

    /** The board outline from Edge.Cuts: polygons with their holes (cutouts). closed is false when the edges do not close. */
    function outline(): { closed: boolean; polygons: Polygon[] };

    /**
     * Replaces the board outline (the Edge.Cuts shapes on the board) with one rectangle or polygon in mm, in one undo step:
     * {rect: [x1, y1, x2, y2]} or {points: [[x, y], ...]}, optional width in mm (default: the current Edge.Cuts width).
     * Cutouts inside the new outline are deleted too, unless keep_cutouts: true keeps them. An outline that leaves a
     * footprint courtyard outside is refused unless allow_cut: true. radius (rounded corners) is not supported yet.
     * Example: kelvin.board.setOutline({rect: [100, 100, 130, 145]}) sets a 30 by 45 mm board outline on Edge.Cuts.
     */
    function setOutline(spec: { rect?: [number, number, number, number]; points?: [number, number][]; width?: number; radius?: number; keep_cutouts?: boolean; allow_cut?: boolean }): { outline_mm: [number, number, number, number]; size_mm: [number, number]; removed: number; deleted: string[]; added: string };

    /** For each point, the filled copper zones that cover it, one entry per net and layer. Points are [x, y] or {x, y} in whole nanometres. */
    function zonesAt(points: [number, number][]): { net: string; layer: string }[][];

    /** The copper zones of a net, one per distinct outline. */
    function pours(net: string): { id: string; name: string; layers: string[] }[];

    /**
     * Where board.stitch_vias would try a via, without running DRC: places are [x, y, fits] in nm.
     * Along the board edge for net, or along the outline of the zone id.
     */
    function stitchPlan(options: { net?: string; zone?: string; spacing?: number; offset?: number; diameter?: number; drill?: number }): { places: [number, number, boolean][]; diameter: number; drill: number; offset: number; clearance: number };
  }

  namespace shape {
    /**
     * Replaces the corners of one polygon or line shape with points [[x, y], ...] in mm, keeping its layer, width and fill:
     * the old shape is deleted and a new one added, so the id changes (id_changed: true in the reply).
     * Rectangles and circles need no verb: kelvin.apply("item.set", ...) edits them by property, such as "Start X", "End Y" or "Radius".
     * Example: kelvin.shape.setPoints(id, [[100, 100], [130, 100], [130, 145]]) moves a polygon's corners.
     */
    function setPoints(id: string, points: [number, number][]): { id: string; old_id: string; id_changed: true; layer: string; shape: string; width: number; filled: boolean };
  }

  const blender: {
    /**
     * Writes a studio lighting and camera script beside a model and, when Blender is installed, renders it in
     * the background (render) or opens Blender with it (open). Needs files.write and programs.open.
     */
    open(options: { model: string; look?: "porcelain" | "dark" | "warm"; open?: boolean; render?: boolean; samples?: number; resolution?: [number, number]; elevation?: number; azimuth?: number }): { script: string; blender: string | null; picture?: string; rendered?: string; opened?: boolean; note?: string };
  };

  const parts: KelvinParts;

  /**
   * Reads a datasheet PDF in the project folder: with neither page nor find, the outline (headings with page numbers);
   * with find, for each phrase the pages holding it and a snippet of each hit (at most max hits per phrase, default 5);
   * with page, the text of one page in reading order, where a table row joins its cells with " | ". A page text over
   * 3 KB is cut at a line boundary; pass next_from back as from with the same page for the rest. Needs files.read;
   * a file outside the project folder needs level all.
   * Example: kelvin.datasheet({file: "sensor.pdf", find: ["thermal resistance", "pin configuration"]})
   */
  function datasheet(options: { file: string; find?: string[]; page?: number; max?: number; from?: number }): { file: string; pages: number; outline: { page: number; title: string }[] } | { file: string; pages: number; found: { phrase: string; hits: { page: number; snippet: string }[]; total: number }[]; note?: string } | { file: string; page: number; pages: number; text: string; next_from?: number };

  /** ngspice simulation of the open schematic; see KelvinSim. */
  const sim: KelvinSim;

  /** Panels: plan returns the geometry and the mechanical problems; write saves <board>-panel.kicad_pcb with its project, runs DRC and compares it with the boards it holds. */
  const panel: {
    plan(options?: KelvinPanelOptions): { panel: [number, number, number, number]; size: [number, number]; boards: { source: number; rings: [number, number][][]; box: [number, number, number, number] }[]; rails: [number, number, number, number][]; tabs: { box: [number, number, number, number]; bites: [number, number][] }[]; material: [number, number][][]; scores: [number, number][][]; fiducials: [number, number][]; tooling: [number, number][]; biteDrill: number; toolingDrill: number; problems: { level: "error" | "warn"; text: string; at?: [number, number] }[] };
    write(options: KelvinPanelOptions): { board: string; files: string[]; size: [number, number]; notes: string[]; dropped: string[]; drc?: { panel: number; inherited: number; new: number; added: { title: string; count: number; example: string }[]; lost: number; missing: { title: string; count: number; example: string }[] }; problems: { level: "error" | "warn"; text: string; at?: [number, number] }[] };
  };

  /**
   * Writes a fab package into folder (default "fab") and returns its files and a preflight verdict: ready is true only when no preflight row failed.
   * The default house "kicad" writes plain KiCad files: Gerbers with a job file, Excellon PTH and NPTH drill files, bom.csv and cpl.csv.
   * A board house ("jlcpcb", "pcbway", "oshpark") writes that house's bundle instead, as kelvin.export.fab does.
   * Example: kelvin.fab({folder: "fab"}) for the plain package on the open board; layers names the Gerber layers for the plain package.
   * kelvin.fab cannot be stopped while it runs.
   */
  function fab(options?: { house?: "kicad" | "jlcpcb" | "pcbway" | "oshpark"; folder?: string; layers?: string[]; refill?: boolean; drc?: boolean; smd_only?: boolean }): { house: string; folder: string; files: { path: string; bytes: number }[]; files_more?: number; ready: boolean; preflight: { check: string; status: string; detail: string }[]; next: string[]; would_write?: string };

  namespace fab {
    /**
     * Reads a fab package folder (default "fab", with the gerbers/ folder of a fab house package) file by file and compares it with the open board, never with the board file on disk: per file its kind, layer function, bounding box in mm, flash, draw and region counts, and drill holes by diameter and plating. problems names a missing copper layer, a moved outline, a wrong drill count, an empty layer or an unreadable file, each with its fix; ok is true only when no problem was found, and never for a folder with no Gerber. With picture: true each Gerber is also drawn to <folder>/check/<file>.png (black on white, at most 1000 px on a side) and the first four pictures are shown; files limits the pictures to those file names. Files over 64 MB are listed as skipped with their size.
     * Example: kelvin.fab.check({folder: "fab"}) after kelvin.fab wrote the folder.
     */
    function check(options?: { folder?: string; picture?: boolean; files?: string[] }): { folder: string; ok: boolean; problems: { check: string; detail: string; fix: string }[]; files: { file: string; kind: string; bytes: number; skipped?: boolean; function: string | null; units: string | null; bbox_mm: [number, number, number, number] | null; flashes: number; draws: number; regions: number; apertures: number; problems: string[]; holes?: { diameter_mm: number; count: number; plated: boolean | null }[]; total?: number; job_files?: number }[]; pictures?: string[]; pictures_shown?: number; would_write?: string[] };
  }

  /**
   * Makes a connected schematic (and with board, a first board) from parts and nets in one call:
   * picks resolve through kelvin.lib.pick, symbols are placed on a grid, every pin of a signal net gets its label,
   * each rail pin gets the power symbol of its name, or a global label where the library has none (and the rail one PWR_FLAG when no pin drives it), unused pins get no-connects, footprints
   * come from the library card, and board.place "auto" sets an outline, mounting holes and a first legal placement.
   * A pin is "REF.PIN", by number or by pin name; a power_in pin in no net is refused unless listed in ignore.
   * A second call with the same spec changes nothing; any problem is returned before anything changes as
   * {error: "spec", problems} with every problem listed. dry_run returns the same report and changes nothing.
   * kelvin.build({parts: [{ref: "J1", symbol: "Connector:USB_C_Receptacle_PowerOnly_6P", footprint: "Connector_USB:USB_C_Receptacle_GCT_USB4125-xx-x_6P_TopMnt_Horizontal"}, {ref: "SW1", pick: "button"}, {ref: "R1", pick: "res 330 0603"}, {ref: "R2", pick: "res 10k 0603"}, {ref: "D1", pick: "led 0603"}, {ref: "C1", pick: "cap 100nF 0603"}], nets: {"+5V": ["J1.A9", "J1.B9", "C1.1", "R1.1", "R2.1"], "GND": ["J1.A12", "J1.B12", "C1.2", "SW1.2"], "LED_A": ["R1.2", "D1.A"], "LED_K": ["D1.K", "SW1.1", "R2.2"]}, board: {place: "auto", size_mm: [30, 45], holes: 4}})
   */
  function build(spec: { parts: { ref: string; symbol?: string; pick?: string; footprint?: string; value?: string }[]; nets?: Record<string, string[]>; rails?: string[]; unused?: "no_connect" | "leave"; ignore?: string[]; dry_run?: boolean; board?: { place?: "auto"; size_mm?: [number, number]; holes?: number } }): { parts: number; placed: number; kept: number; labels: number; power_symbols: number; no_connects: number; nets: number; rails: string[]; unresolved: string[]; board_net_names: Record<string, string>; board?: { footprints: number; outline_mm: [number, number, number, number] | null; placed: string; outside_outline: string[]; courtyard_overlaps?: number | null }; next: string[] } | { error: "spec"; problems: { part?: string; net?: string; why: string; fix: string }[] };

  function log(...values: any[]): void;
}

declare namespace kelvin {
  const _export: KelvinExport;
  export { _export as export };
}
