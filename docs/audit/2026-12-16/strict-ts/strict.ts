// Type proof with kelvin.d.ts and the generated kelvin-operations.d.ts. A passing run means that every line
// without a directive type-checks and that every `@ts-expect-error` line is an error.

declare const id: string;
declare const anyName: string;
declare const flag: boolean;

kelvin.apply("item.move", { ids: [id], dx: mm(1) });
kelvin.apply("item.move", { ids: ["R1"], dx: "1mm", dy: "10 mil" }, { preview: true });
kelvin.apply("item.move", { ids: ["R1"], dy: null });
kelvin.apply("item.set", { id, property: "Visible", value: false });
kelvin.apply("zone.fill");
kelvin.apply("zone.fill", {});
kelvin.apply("zone.fill", {}, { preview: true });
kelvin.apply(flag ? "zone.fill" : "item.delete", { ids: [id] });
kelvin.apply("board.add_track", { layer: "F.Cu", start: "R1.1", end: [mm(1), "2mm"], net: "GND" });
kelvin.apply("board.route", { from: "R4.1", to: "U7:3", mode: "shove" });
kelvin.apply("board.route", { from: "R4.1", to: "U7.3", layer: "F.Cu", waypoints: [[mm(1), mm(2)]] });
kelvin.apply("symbol.assign_footprints", { assignments: { R1: "Lib:Name" } });
kelvin.apply("design_block.place", { block: "Lib:Name", at: [0, 0] });

kelvin.apply({ command: "item.move", args: { ids: ["R1"], dx: "1mm" } });
kelvin.apply({ command: "zone.fill" });
kelvin.apply([{ command: "item.move", args: { ids: ["R1"] } }, { command: "zone.fill" }], { preview: true });

const call: KelvinCommandCall = { command: "item.delete", args: { ids: [id] } };
kelvin.apply(call);
const built: { command: string; args: object }[] = [];
built.push({ command: "item.move", args: { ids: [id] } });
kelvin.apply(built);
kelvin.apply(anyName, { ids: [id] });
kelvin.apply(anyName);
kelvin.apply({ command: anyName, args: {} });

kelvin.query("item", { id: "R1" });
kelvin.query("board.footprint_field_table", { footprint: id });
kelvin.query(anyName);
kelvin.query(anyName, { id });

const step: KelvinPlanStep = { command: "design_block.delete", args: { block: "Lib:Name" } };
const project: KelvinPlanStep = { command: "project.create" };

function scaffolded() {
  for (const part of kelvin.footprints(params.refs)) {
    const { fields } = kelvin.query("board.footprint_field_table", { footprint: part.id });
    const value = fields.find((field) => field.name === "Value");
    if (value?.shown) kelvin.apply("item.set", { id: value.id, property: "Visible", value: false });
  }
}

// @ts-expect-error unknown command name
kelvin.apply("item.mvoe", { ids: [id] });
// @ts-expect-error unknown command name without arguments
kelvin.apply("item.mvoe");
// @ts-expect-error unknown command in a call object
kelvin.apply({ command: "item.mvoe", args: {} });
// @ts-expect-error unknown command in a list
kelvin.apply([{ command: "item.mvoe" }]);
// @ts-expect-error a query is not a command
kelvin.apply("item", { id });
// @ts-expect-error a command is not a query
kelvin.query("item.move", { ids: [id] });
// @ts-expect-error unknown query name
kelvin.query("itme", { id });
// @ts-expect-error required argument missing
kelvin.apply("item.move", { dx: mm(1) });
// @ts-expect-error required arguments left out
kelvin.apply("item.move");
// @ts-expect-error unknown argument
kelvin.apply("item.move", { ids: [id], ddx: 1 });
// @ts-expect-error a length string needs a unit
kelvin.apply("item.move", { ids: [id], dx: "1" });
// @ts-expect-error a command without arguments takes none
kelvin.apply("zone.fill", { ids: [id] });
// @ts-expect-error a value outside the enum
kelvin.apply("board.route", { from: "R4.1", to: "U7.3", mode: "push" });
// @ts-expect-error the waypoint form needs a layer
kelvin.apply("board.route", { from: "R4.1", to: "U7.3", waypoints: [[0, 0]] });
// @ts-expect-error the waypoint form takes no router mode
kelvin.apply("board.route", { from: "R4.1", to: "U7.3", layer: "F.Cu", mode: "shove", waypoints: [[0, 0]] });
// @ts-expect-error wrong argument in a call object
kelvin.apply({ command: "item.move", args: { ids: [id], ddx: 1 } });
// @ts-expect-error missing argument in a list
kelvin.apply([{ command: "item.move", args: {} }]);
// @ts-expect-error query argument missing
kelvin.query("item");
// @ts-expect-error unknown query argument
kelvin.query("item", { id, net: "GND" });
// @ts-expect-error a command that writes files is a plan step
kelvin.apply("design_block.delete", { block: "Lib:Name" });
// @ts-expect-error project.create writes files
kelvin.apply("project.create");
// @ts-expect-error Git runs only as a plan step
kelvin.apply("vcs.commit", { message: "x" });
// @ts-expect-error a required file argument makes a plan step
kelvin.apply("footprint.set_equivalence_files", { files: ["a.equ"] });
// @ts-expect-error a script cannot name a file in an optional argument
kelvin.apply("footprint.auto_associate", { equivalence_files: ["a.equ"] });
