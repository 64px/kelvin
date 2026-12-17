
// Type proof for the replies of kelvin.query, with kelvin.d.ts and the generated kelvin-operations.d.ts. A passing run
// means that every line without a directive type-checks and that every `@ts-expect-error` line is an error.

declare const id: string;
declare const anyName: string;
declare const either: "nets" | "history";
declare const page: "constraints" | "bus_aliases";
declare const anyPage: keyof KelvinSetupPages;

type Same<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;
type Not<A> = A extends true ? false : true;
type IsAny<A> = 0 extends 1 & A ? true : false;
function holds<T extends true>(): void {}

const summary = kelvin.query("summary");
holds<Same<typeof summary.revision, number>>();
holds<Same<typeof summary.project, string | null>>();
const kind: "board" | "drawing_sheet" | "footprint" | "schematic" = summary.documents[0].kind;

const items = kelvin.query("items", { limit: 5 });
holds<Same<typeof items.next_offset, number | undefined>>();
holds<Not<IsAny<typeof items>>>();

const item = kelvin.query("item", { id });
holds<Same<typeof item.text, string>>();

const { fields } = kelvin.query("board.footprint_field_table", { footprint: id });
holds<Same<typeof fields, KelvinFieldRow[]>>();

const property = kelvin.query("item.properties", { id }).properties[0];
holds<Not<IsAny<typeof property.value>>>();

const net = kelvin.query("nets").nets[0];
holds<Same<typeof net.pads, number>>();

const drc = kelvin.query("drc.markers");
const unconnected: string = drc.pages[1].markers[0].items[0].id;

const layers = kelvin.query("layers");
if (layers.copper_layers !== undefined) holds<Same<typeof layers.active, number>>();

const statistics = kelvin.query("board.statistics");
if (statistics.text === undefined) holds<Same<typeof statistics.board.width, string | null>>();

const transline = kelvin.query("calc.transline", {model:"microstrip"});
if ("z_diff_ohm" in transline.result) holds<Same<typeof transline.result.z_diff_ohm, number>>();

const found = kelvin.query("library.items", {kind:"footprint",library:"Resistor_SMD"});
if (found.kind === "footprint") holds<Same<typeof found.items[number]["pad_count"], number>>();

// @ts-expect-error sim.probe requires a plan step.
kelvin.query("sim.probe", {x:0, y:0});
const step: KelvinPlanStep = {command:"sim.probe", args:{x:0, y:0}};
declare const probe: KelvinQueryResults["sim.probe"];
if (probe.kind === "current") holds<Same<typeof probe.reference, string>>();

const origin = kelvin.query("board.origin", {type:"grid"});
holds<Same<typeof origin.point, [number, number]>>();

const both = kelvin.query(either);
holds<Same<typeof both, KelvinNetsReply | KelvinHistoryReply>>();

const constraints = kelvin.query("setup", { page: "constraints" });
holds<Same<typeof constraints.min_clearance, number>>();
const classes = kelvin.query("setup", { page: "net_classes" }).classes;
holds<Same<typeof classes[number]["clearance"], number | null>>();
const twoPages = kelvin.query("setup", { page });
holds<Same<typeof twoPages, KelvinSetupPages["constraints" | "bus_aliases"]>>();
const somePage = kelvin.query("setup", { page: anyPage });
holds<Not<IsAny<typeof somePage>>>();

const dynamic = kelvin.query(anyName, { id });
holds<IsAny<typeof dynamic>>();

// @ts-expect-error a reply holds only its own fields
summary.revsion;
// @ts-expect-error a number is not a string
const revision: string = summary.revision;
// @ts-expect-error a paged reply can lack next_offset
const offset: number = items.next_offset;
// @ts-expect-error a project can be unnamed
const project: string = summary.project;
// @ts-expect-error a field row has no visible key
fields[0].visible;
// @ts-expect-error a find can miss
fields.find((field) => field.name === "Value").shown;
// @ts-expect-error a page reply holds only that page
constraints.classes;
// @ts-expect-error an unknown setup page
kelvin.query("setup", { page: "net_class" });
// @ts-expect-error setup needs its page
kelvin.query("setup");
// @ts-expect-error setup takes a page only
kelvin.query("setup", { page: "constraints", id });
// @ts-expect-error the statistics keys differ by format
kelvin.query("board.statistics").board.width;
// @ts-expect-error the reply of an unknown literal name
kelvin.query("summry");
