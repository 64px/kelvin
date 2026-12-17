// Type proof with kelvin.d.ts alone, as `kelvin plugin api` prints it: any name and any object pass.

declare const anyName: string;

kelvin.apply("item.move", { ids: ["R1"] });
kelvin.apply("no.such.command", { anything: 1 }, { preview: true });
kelvin.apply("zone.fill");
kelvin.apply(anyName, { ids: ["R1"] });
kelvin.apply({ command: "no.such.command", args: {} });
kelvin.apply([{ command: "no.such.command" }, { command: anyName, args: { x: 1 } }], { preview: true });
const built: Call[] = [];
kelvin.apply(built);
kelvin.query("no.such.query");
kelvin.query("item", { id: "R1" });
kelvin.query(anyName, {});
kelvin.query("setup", { page: "no.such.page" });
kelvin.query("summary").any.depth;
kelvin.query("setup", { page: "net_classes" }).classes.length;

// @ts-expect-error a name is a string
kelvin.apply(1, {});
// @ts-expect-error arguments are an object
kelvin.apply("item.move", 1);
// @ts-expect-error a call names its command
kelvin.apply({ args: {} });
// @ts-expect-error query arguments are an object
kelvin.query("item", "R1");
// @ts-expect-error apply options hold preview only
kelvin.apply("item.move", {}, { dry: true });
