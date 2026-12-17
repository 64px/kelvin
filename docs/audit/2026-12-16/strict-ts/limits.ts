// Type proof for console and the KelvinError fields, with kelvin.d.ts alone.

console.log("a", 1);
console.info();
console.debug({ n: 1 });
console.warn("x");
console.error("y");

try {
  kelvin.apply("zone.fill");
} catch (e) {
  if (e instanceof KelvinError) {
    const said: string = `${e.error} ${e.target} ${e.cause} ${e.hint}`;
    const reason: "bad_argument" | "not_found" | string | undefined = e.reason;
    const names: string[] = e.candidates ?? [];
    const exports: "unchanged" | "none" | "written" | "unknown" | undefined = e.effects?.exports;
    const paths: string[] = (e.problems ?? []).map((p) => p.path);
    const total: number = e.total ?? paths.length;
    const step: string | undefined = e.next ?? e.stop ?? e.operation;

    // @ts-expect-error an absent field is undefined, not a string
    const next: string = e.next;
    // @ts-expect-error reasons are a closed list
    const wrong: boolean = e.reason === "exploded";
    // @ts-expect-error no such field
    e.changed;
  }
}

// @ts-expect-error console has the five declared methods
console.table([]);
