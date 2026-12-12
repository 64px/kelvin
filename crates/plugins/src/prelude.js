"use strict";
(() => {
  const host = globalThis.__kelvinHost;
  const write = globalThis.__kelvinLog;
  delete globalThis.__kelvinHost;
  delete globalThis.__kelvinLog;

  class KelvinError extends Error {
    constructor(failure) {
      const target = failure.target ? ` (${failure.target})` : "";
      super(`${failure.error}${target}: ${failure.cause}`);
      this.name = "KelvinError";
      this.error = failure.error;
      this.target = failure.target || "";
      this.cause = failure.cause;
      this.hint = failure.hint || "";
    }
  }

  const call = (op, args) => {
    const reply = JSON.parse(host(op, JSON.stringify(args ?? {})));
    if (reply.err) throw new KelvinError(reply.err);
    return reply.ok;
  };

  const bad = (target, cause, hint) =>
    new KelvinError({ error: "bad arguments", target, cause, hint });

  const plain = (_, value) => {
    if (typeof value === "bigint") return Number.isSafeInteger(Number(value)) ? Number(value) : String(value);
    if (value instanceof Map) return Object.fromEntries(value);
    if (value instanceof Set) return Array.from(value);
    return value;
  };
  const stringify = (value) => (value === undefined ? "" : (JSON.stringify(value, plain) ?? ""));

  const shown = (value) => {
    if (typeof value === "string") return value;
    if (value instanceof Error) return `${value.name}: ${value.message}`;
    try {
      return stringify(value) || String(value);
    } catch {
      return String(value);
    }
  };
  const logger = (prefix) => (...values) => {
    const line = prefix + values.map(shown).join(" ");
    write(line.length > 2000 ? `${line.slice(0, 2000)}… (${line.length} characters)` : line);
  };
  const log = logger("");
  globalThis.console = Object.freeze({ log, info: log, debug: log, warn: logger("warning: "), error: logger("error: ") });

  const finite = (name, value) => {
    if (typeof value !== "number" || !Number.isFinite(value)) throw bad(name, `expected a number, found ${shown(value)}`, `${name}(1.27) takes a number of millimetres`);
    return value;
  };
  const units = {
    mm: (value) => Math.round(finite("mm", value) * 1e6),
    mil: (value) => Math.round(finite("mil", value) * 25400),
    toMm: (value) => finite("toMm", value) / 1e6,
    toMil: (value) => finite("toMil", value) / 25400,
  };

  const query = (name, args) => {
    try {
      return call("query", { name, args: args ?? {} });
    } catch (error) {
      const instead = error instanceof KelvinError ? guessed_call(name, args ?? {}) : undefined;
      if (instead === undefined) throw error;
      const hint = error.hint ? `${error.hint}; did you mean ${instead}? use it directly` : `did you mean ${instead}? use it directly`;
      throw new KelvinError({ error: error.error, target: error.target, cause: error.cause, hint });
    }
  };

  const guessed_call = (name, args) => {
    const word = String(name).toLowerCase().replace(/[._](get|check|run|find|list|info|report)$/, "").replace(/^(board|pcb|check)[._]/, "");
    const ids = args.ids ?? args.id ?? args.uuid ?? args.handle;
    const ref = args.reference ?? args.ref ?? args.refs ?? args.name;
    const text = (value) => JSON.stringify(value);
    if (/^items?$/.test(word) && ids !== undefined) return `kelvin.item(${text(ids)})`;
    if (/^(footprint|part|component)s?$/.test(word)) {
      if (ids !== undefined) return `kelvin.item(${text(ids)})`;
      if (ref !== undefined) return `kelvin.find({kind: "part", ref: ${text(ref)}})`;
    }
    if (/^symbols?$/.test(word) && ref !== undefined) return `kelvin.find({kind: "symbol", ref: ${text(ref)}})`;
    if (/^(tracks?|vias?|pads?|zones?|nets?)$/.test(word) && ids === undefined) {
      const kind = kinds[word] ?? word;
      const extra = args.net !== undefined ? `, net: ${text(args.net)}` : args.ref !== undefined ? `, ref: ${text(args.ref)}` : "";
      return `kelvin.find({kind: "${kind}"${extra}})`;
    }
    if (word === "drc" || word === "erc") return `kelvin.${word}()`;
    return undefined;
  };

  const apply = (first, second, third) => {
    let calls = first;
    let options = second;
    if (typeof first === "string") {
      calls = [{ command: first, args: second ?? {} }];
      options = third;
    } else if (first && !Array.isArray(first)) {
      calls = [first];
    }
    if (!Array.isArray(calls)) throw bad("kelvin.apply", "expected a call or a list of calls", 'kelvin.apply([{command: "item.move", args: {...}}])');
    return call("apply", { calls, preview: Boolean(options && options.preview) });
  };

  const attempt = (body) => {
    const mark = call("mark");
    let value;
    try {
      value = body();
      if (value && typeof value.then === "function") throw new TypeError("kelvin.attempt takes a function that is not async");
    } catch (error) {
      call("rewind", { mark });
      if (error instanceof KelvinError) return { ok: false, error };
      throw error;
    }
    if (value === false) {
      call("rewind", { mark });
      return { ok: false, value };
    }
    call("release", { mark });
    return { ok: true, value };
  };

  const own = (map, key) => typeof key === "string" && Object.prototype.hasOwnProperty.call(map, key);
  const hide = (target, values) => {
    for (const [name, value] of Object.entries(values)) Object.defineProperty(target, name, { value, writable: true, configurable: true, enumerable: false });
    return target;
  };

  const kinds = { part: "part", symbol: "symbol", pad: "pad", net: "net", track: "track", via: "via", zone: "zone", shape: "shape", footprint: "part", footprints: "part", parts: "part", component: "part", components: "part", symbols: "symbol", pads: "pad", pin: "pin", pins: "pin", label: "label", labels: "label", sheet: "sheet", sheets: "sheet", field: "field", fields: "field", nets: "net", tracks: "track", segment: "track", segments: "track", vias: "via", zones: "zone", keepout: "zone", keepouts: "zone", shapes: "shape" };
  const plural = { part: "parts", symbol: "symbols", pad: "pads", net: "nets", track: "tracks", via: "vias", zone: "zones", shape: "shapes", pin: "pins", label: "labels", sheet: "sheets", field: "fields" };
  const columns = { rotation: "rot", orientation: "rot", reference: "ref", position: "at", pos: "at", width_mm: "width", diameter: "size", number: "pad", pin: "pad", netname: "net" };
  const refAliases = ["reference", "refs", "part", "component", "parts"];
  const padPattern = /^[A-Za-z]+[0-9]+[.:][A-Za-z0-9]+$/;
  const idPattern = /^(id:)?(#[0-9a-fA-F]{4,}|[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})$/;

  const inNm = (point) => {
    const pair = Array.isArray(point) ? point : [point?.x, point?.y];
    return pair.map((v) => {
      if (!Number.isInteger(v)) throw bad("kelvin.board.zonesAt", `${v} is not a whole number of nanometres`, "board coordinates are whole nanometres; write 12.5 mm as 12500000, or round");
      if (v !== 0 && Math.abs(v) < 1000) throw bad("kelvin.board.zonesAt", `${v} looks like millimetres`, "this looks like millimetres; zonesAt takes nanometres, write 50 mm as 50000000");
      return v;
    });
  };

  const item = (id) => (Array.isArray(id) ? id.map(item) : call("item", { id }));

  const filterOf = (first, second) => {
    const shape = 'kelvin.find({kind: "pad", ref: "U1"}), kelvin.find("track", {net: "GND"})';
    let given = first ?? {};
    if (typeof given === "string") {
      if (own(kinds, given)) {
        const rest = typeof second === "string" ? (given === "net" ? { net: second } : { ref: second }) : (second ?? {});
        given = { ...rest, kind: given };
      } else if (/^[A-Za-z]+[0-9*?]/.test(given)) {
        given = { ...(second ?? {}), ref: given };
      } else {
        throw bad("kelvin.find", `${shown(given)} is neither a kind nor a reference`, shape);
      }
    }
    if (typeof given !== "object" || Array.isArray(given)) throw bad("kelvin.find", `expected an object of filters, got ${shown(given)}`, shape);
    const filter = { ...given };
    const take = (name) => {
      const value = filter[name];
      delete filter[name];
      return value;
    };
    const into = (name, from) => {
      if (filter[from] === undefined) return;
      if (filter[name] !== undefined) throw bad("kelvin.find", `${from} and ${name} both say which ${name}`, `pass ${name} alone`);
      filter[name] = take(from);
    };
    into("kind", "type");
    for (const alias of refAliases) into("ref", alias);
    for (const alias of ["pad", "pin"]) {
      if (filter.kind === "pin" || filter.kind === "pins") break;
      const value = take(alias);
      if (value === undefined) continue;
      const text = String(value);
      const name = text.includes(".") || text.includes(":") || filter.ref === undefined ? text : `${filter.ref}.${text}`;
      if (filter.ref !== undefined && !name.startsWith(`${filter.ref}.`) && !name.startsWith(`${filter.ref}:`)) throw bad("kelvin.find", `ref ${shown(filter.ref)} and ${alias} ${shown(value)} name different parts`, 'kelvin.find({kind: "pad", ref: "U1.14"})');
      filter.ref = name;
      filter.kind = "pad";
    }
    if (filter.name !== undefined && filter.kind !== "pin" && filter.kind !== "pins") into(filter.kind === "net" || filter.kind === "nets" ? "net" : "ref", "name");
    if (own(kinds, filter.kind)) filter.kind = kinds[filter.kind];
    if (typeof filter.ref === "string" && padPattern.test(filter.ref) && (filter.kind === undefined || filter.kind === "pad")) {
      filter.kind = "pad";
      filter.ref = filter.ref.replace(":", ".");
    }
    const every = take("detail") === true || take("all") === true || filter.fields === true || filter.fields === "all" || filter.fields === "*";
    if (typeof filter.fields === "boolean") delete filter.fields;
    if (every) filter.fields = ["*"];
    if (typeof filter.fields === "string") filter.fields = filter.fields.split(/[ ,]+/).filter(Boolean);
    if (Array.isArray(filter.fields)) {
      const kind = filter.kind ?? "part";
      const names = filter.fields.map((name) => (own(columns, name) ? columns[name] : name));
      filter.fields = names.flatMap((name) => {
        if (kind === "pad" && name === "layer") return ["layers"];
        if (kind === "pad" && name === "size") return ["w", "h"];
        if (kind === "pad" && name === "ref") return ["pad"];
        if (kind === "part" && name === "layer") return ["side"];
        return [name];
      });
      if (kind === "pad" && !filter.fields.includes("pad") && !filter.fields.includes("*")) filter.fields.unshift("pad");
    }
    return filter;
  };

  const row = (kind, value) => {
    if (kind === "pad" && typeof value.pad === "string") {
      const at = value.pad.lastIndexOf(".");
      const number = value.pad.slice(at + 1);
      const extra = { ref: value.pad.slice(0, at), number, pin: number };
      hide(value, { ...extra, reference: extra.ref });
    }
    if ((kind === "part" || kind === "symbol") && value.ref !== undefined) hide(value, { reference: value.ref });
    return value;
  };

  const found = (reply, kind, name) => {
    const rows = reply[name].map((value) => row(kind, value));
    const plain = rows.slice();
    const body = { ...reply, [name]: plain };
    return hide(rows, {
      kind,
      matches: reply.matches,
      showing: reply.showing,
      next_from: reply.next_from,
      [name]: plain,
      items: plain,
      rows: plain,
      toJSON: () => ({ ...body, [name]: rows.slice() }),
    });
  };

  const defaults = { part: ["ref", "value", "x", "y", "side"], pad: ["pad", "net", "x", "y"], symbol: ["ref", "value", "sheet", "x", "y"], pin: ["pin", "name", "net", "type"], label: ["text", "scope", "sheet"], sheet: ["sheet", "page", "file", "parts", "labels"], field: ["ref", "field", "text", "sheet"] };

  const identityFields = kind => {
    if (kind === "net") return ["net"];
    if (kind === "field") return ["id", "sheet", "field"];
    if (kind === "symbol" || kind === "label") return ["id", "sheet"];
    if (kind === "pin") return ["id", "ref"];
    return ["id"];
  };

  const findOne = (filter, merging) => {
    const wanted = filter.kind ?? "part";
    const asked = Array.isArray(filter.fields) ? filter.fields : null;
    const identity = merging ? identityFields(wanted) : own(defaults, wanted) ? ["id"] : [];
    const fields = asked?.length ? asked : defaults[wanted];
    const quiet = fields && !fields.includes("*") ? identity.filter(key => !fields.includes(key)) : [];
    const sent = quiet.length ? { ...filter, fields: [...fields, ...quiet] } : filter;
    let reply;
    try {
      reply = call("find", sent);
    } catch (error) {
      if (!(error instanceof KelvinError) || error.target !== "kelvin.find fields" || !Array.isArray(filter.fields)) throw error;
      log(`kelvin.find: ${error.cause}; every field is given instead`);
      reply = call("find", { ...filter, fields: ["*"] });
    }
    const name = plural[wanted] ?? "parts";
    if (quiet.length) {
      for (const one of reply[name]) {
        for (const key of quiet) hide(one, { [key]: one[key] });
      }
    }
    return found(reply, wanted, name);
  };

  const find = (first, second) => {
    if (typeof first === "string" && idPattern.test(first)) return item(first);
    const filter = filterOf(first, second);
    const ids = filter.id ?? filter.ids ?? (typeof filter.ref === "string" && idPattern.test(filter.ref) ? filter.ref : undefined);
    if (ids !== undefined) {
      const list = (Array.isArray(ids) ? ids : [ids]).map(item);
      return hide(list, { matches: list.length, items: list, rows: list });
    }
    return findFiltered(filter);
  };

  const findFiltered = (filter, nested = false) => {
    for (const name of ["ref", "net", "value"]) {
      const many = Array.isArray(filter[name]) ? filter[name] : name === "ref" && typeof filter[name] === "string" && filter[name].includes(",") ? filter[name].split(",").map((part) => part.trim()).filter(Boolean) : null;
      if (!many) continue;
      const { from = 0, limit = nested ? Infinity : 50, ...rest } = filter;
      if (!Number.isSafeInteger(from) || from < 0 || (!nested && (!Number.isSafeInteger(limit) || limit < 1))) {
        throw bad("kelvin.find", "from must be a nonnegative integer and limit a positive integer", "kelvin.find({from: 0, limit: 10})");
      }
      const kind = filter.kind ?? "part";
      const keys = identityFields(kind);
      const seen = new Set();
      const merged = [];
      for (const one of many) {
        for (const item of findFiltered({ ...rest, [name]: one }, true)) {
          const key = keys.length === 1 ? item[keys[0]] : JSON.stringify(keys.map(key => item[key]));
          if (seen.has(key)) continue;
          seen.add(key);
          merged.push(item);
        }
      }
      if (merged.every(item => typeof item.dist === "number")) merged.sort((a, b) => a.dist - b.dist);
      const rows = merged.slice(from, from + limit);
      const matches = merged.length;
      const reply = { kind, matches, [plural[kind]]: rows };
      if (rows.length < matches) reply.showing = `${rows.length} of ${matches}`;
      if (from + rows.length < matches) reply.next_from = from + rows.length;
      return found(reply, kind, plural[kind]);
    }
    const reply = findOne(filter, nested);
    if (reply.matches === 0 && typeof filter.ref === "string" && filter.net === undefined && ["net", "track", "via"].includes(filter.kind)) {
      const { ref, ...rest } = filter;
      const byName = findOne({ ...rest, net: ref }, nested);
      if (byName.matches > 0) return byName;
    }
    if (reply.matches === 0) {
      const asked = ["ref", "net", "value"].filter((name) => typeof filter[name] === "string" && !/[*?]/.test(filter[name])).map((name) => `${name} ${shown(filter[name])}`);
      if (asked.length) log(`kelvin.find: no ${filter.kind ?? "part"} matches ${asked.join(", ")}; check the spelling with kelvin.find({kind: "net"}) or {kind: "part"}`);
    }
    return reply;
  };
  const documents = () => query("summary").documents;
  const items = (filter) => call("items", filter ?? {});
  const parts = (kind) => (refs) => call("parts", { kind, refs: refs ?? null });
  const footprints = parts("footprint");
  const symbols = parts("symbol");
  const footprint = (ref) => {
    const hits = footprints(ref);
    if (hits.length !== 1) throw bad("kelvin.footprint", `${shown(ref)} names ${hits.length} footprints`, "use kelvin.footprints for lists");
    return hits[0];
  };
  const properties = (id) => call("properties", { id });
  const pads = (refs) => call("pads", { refs: refs ?? null });
  const report = (check) => (options) => {
    const reply = call("report", { check, options: options ?? {} });
    const groups = new Map();
    for (const violation of [...reply.violations, ...reply.unconnected, ...reply.parity]) {
      const key = `${violation.severity} ${violation.rule}`;
      let group = groups.get(key);
      if (!group) {
        group = hide({ rule: violation.rule, severity: violation.severity, count: 0 }, { violations: [] });
        groups.set(key, group);
      }
      group.count += 1;
      group.violations.push(violation);
    }
    const { errors, warnings, exclusions, ...lists } = reply;
    return { errors, warnings, exclusions, rules: [...groups.values()], ...lists };
  };
  const drc = Object.freeze(Object.assign(report("drc"), { local: (options) => call("drc_local", options ?? {}) }));

  const inPolygon = (point, polygon) => {
    const [x, y] = point;
    for (let i = 0, j = polygon.length - 1; i < polygon.length; j = i++) {
      const [xi, yi] = polygon[i];
      const [xj, yj] = polygon[j];
      const on = (x - xi) * (yj - yi) === (y - yi) * (xj - xi) && x >= Math.min(xi, xj) && x <= Math.max(xi, xj) && y >= Math.min(yi, yj) && y <= Math.max(yi, yj);
      if (on) return true;
    }
    let inside = false;
    for (let i = 0, j = polygon.length - 1; i < polygon.length; j = i++) {
      const [xi, yi] = polygon[i];
      const [xj, yj] = polygon[j];
      if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) inside = !inside;
    }
    return inside;
  };

  const cornerPair = (point, what) => {
    if (!Array.isArray(point) || point.length !== 2) throw bad("kelvin.board.setOutline", `${what} is ${shown(point)}; expected [x, y] in mm`, "kelvin.board.setOutline({rect: [100, 100, 130, 145]})");
    return [finite("kelvin.board.setOutline", point[0]), finite("kelvin.board.setOutline", point[1])];
  };

  const addedId = (applied) => applied?.diff?.added?.find((one) => one && typeof one.id === "string")?.id;

  const setOutline = (spec) => {
    if (typeof spec !== "object" || spec === null || Array.isArray(spec)) throw bad("kelvin.board.setOutline", `expected {rect: [x1, y1, x2, y2]} or {points: [[x, y], ...]}, found ${shown(spec)}`, "kelvin.board.setOutline({rect: [100, 100, 130, 145]})");
    if (spec.radius !== undefined && spec.radius !== null && Number(spec.radius) !== 0) throw bad("kelvin.board.setOutline", "round corners are not supported yet", "leave radius out, or pass radius: 0");
    if (spec.width !== undefined && (typeof spec.width !== "number" || !Number.isFinite(spec.width) || spec.width < 0)) throw bad("kelvin.board.setOutline", `width is ${shown(spec.width)}; expected a line width in mm, 0 or more`, "kelvin.board.setOutline({rect: [100, 100, 130, 145], width: 0.1})");
    let polygon;
    let box;
    if (spec.rect !== undefined && spec.points !== undefined) {
      throw bad("kelvin.board.setOutline", "rect and points both say what the outline is", "pass rect or points alone");
    } else if (spec.rect !== undefined) {
      if (!Array.isArray(spec.rect) || spec.rect.length !== 4) throw bad("kelvin.board.setOutline", `rect is ${shown(spec.rect)}; expected [x1, y1, x2, y2] in mm`, "kelvin.board.setOutline({rect: [100, 100, 130, 145]})");
      const [x1, y1, x2, y2] = spec.rect.map((value) => finite("kelvin.board.setOutline", value));
      if (x1 === x2 || y1 === y2) throw bad("kelvin.board.setOutline", "a rectangle needs different x1 and x2, and different y1 and y2", "kelvin.board.setOutline({rect: [100, 100, 130, 145]})");
      box = [Math.min(x1, x2), Math.min(y1, y2), Math.max(x1, x2), Math.max(y1, y2)];
      polygon = [[box[0], box[1]], [box[2], box[1]], [box[2], box[3]], [box[0], box[3]]];
    } else if (spec.points !== undefined) {
      if (!Array.isArray(spec.points) || spec.points.length < 3) throw bad("kelvin.board.setOutline", "points needs at least three [x, y] corners in mm", "kelvin.board.setOutline({points: [[100, 100], [130, 100], [130, 145], [100, 145]]})");
      polygon = spec.points.map((point) => cornerPair(point, "a corner"));
      box = [Math.min(...polygon.map((point) => point[0])), Math.min(...polygon.map((point) => point[1])), Math.max(...polygon.map((point) => point[0])), Math.max(...polygon.map((point) => point[1]))];
    } else {
      throw bad("kelvin.board.setOutline", "neither rect nor points says what the outline is", "kelvin.board.setOutline({rect: [100, 100, 130, 145]})");
    }
    if (spec.allow_cut !== true) {
      const outside = [];
      for (const part of find({ kind: "part", fields: ["ref", "x1", "y1", "x2", "y2", "courtyard"] })) {
        let corners = null;
        if (typeof part.courtyard === "string" && part.courtyard) {
          const nums = part.courtyard.split(",").map(Number);
          if (nums.length === 4 && nums.every(Number.isFinite)) corners = [[nums[0], nums[1]], [nums[2], nums[1]], [nums[2], nums[3]], [nums[0], nums[3]]];
        }
        if (!corners && [part.x1, part.y1, part.x2, part.y2].every((value) => typeof value === "number")) corners = [[part.x1, part.y1], [part.x2, part.y1], [part.x2, part.y2], [part.x1, part.y2]];
        if (corners && corners.some((corner) => !inPolygon(corner, polygon))) outside.push(part.ref);
      }
      if (outside.length) throw bad("kelvin.board.setOutline", `parts outside the new outline: ${outside.join(", ")}`, "enlarge the outline, or pass allow_cut: true to cut through them");
    }
    const shapes = find({ kind: "shape", layer: "Edge.Cuts", fields: ["id", "layer", "shape", "width", "x1", "y1", "x2", "y2", "points", "closed", "filled"] });
    const holeBoxes = [];
    for (const one of call("outline").polygons ?? []) {
      for (const hole of one.holes ?? []) {
        if (hole.length) holeBoxes.push([Math.min(...hole.map((point) => point[0] / 1e6)), Math.min(...hole.map((point) => point[1] / 1e6)), Math.max(...hole.map((point) => point[0] / 1e6)), Math.max(...hole.map((point) => point[1] / 1e6))]);
      }
    }
    const isCutout = (shape) => {
      const tol = (typeof shape.width === "number" ? shape.width : 0) / 2 + 0.002;
      return holeBoxes.some(([x1, y1, x2, y2]) => shape.x1 >= x1 - tol && shape.y1 >= y1 - tol && shape.x2 <= x2 + tol && shape.y2 <= y2 + tol);
    };
    const insideNew = (shape) => shape.x1 >= box[0] - 1e-9 && shape.y1 >= box[1] - 1e-9 && shape.x2 <= box[2] + 1e-9 && shape.y2 <= box[3] + 1e-9 && inPolygon([(shape.x1 + shape.x2) / 2, (shape.y1 + shape.y2) / 2], polygon);
    const deleted = shapes.filter((shape) => !(spec.keep_cutouts === true && isCutout(shape) && insideNew(shape)));
    const widthMm = spec.width !== undefined ? spec.width : shapes[0]?.width;
    const width = typeof widthMm === "number" && Number.isFinite(widthMm) ? Math.round(widthMm * 1e6) : undefined;
    const calls = [];
    if (deleted.length) calls.push({ command: "item.delete", args: { ids: deleted.map((shape) => shape.id) } });
    if (spec.rect !== undefined) {
      calls.push({ command: "board.add_rectangle", args: { layer: "Edge.Cuts", start: [Math.round(box[0] * 1e6), Math.round(box[1] * 1e6)], end: [Math.round(box[2] * 1e6), Math.round(box[3] * 1e6)], ...(width === undefined ? {} : { width }) } });
    } else {
      calls.push({ command: "board.add_polygon", args: { layer: "Edge.Cuts", points: polygon.map(([x, y]) => [Math.round(x * 1e6), Math.round(y * 1e6)]), ...(width === undefined ? {} : { width }) } });
    }
    const applied = apply(calls);
    return { outline_mm: box, size_mm: [box[2] - box[0], box[3] - box[1]], removed: deleted.length, deleted: deleted.map((shape) => shape.id), added: addedId(applied) };
  };

  const setPoints = (id, points) => {
    if (!Array.isArray(points) || points.length === 0) throw bad("kelvin.shape.setPoints", `points is ${shown(points)}; expected a list of [x, y] corners in mm`, "kelvin.shape.setPoints(id, [[100, 100], [130, 100], [130, 145]])");
    const corners = points.map((point) => {
      if (!Array.isArray(point) || point.length !== 2) throw bad("kelvin.shape.setPoints", `a corner is ${shown(point)}; expected [x, y] in mm`, "kelvin.shape.setPoints(id, [[100, 100], [130, 100], [130, 145]])");
      return [finite("kelvin.shape.setPoints", point[0]), finite("kelvin.shape.setPoints", point[1])];
    });
    const row = item(id);
    if (!row || row.kind !== "shape") throw bad("kelvin.shape.setPoints", `${shown(id)} is not a shape`, 'kelvin.find({kind: "shape"}) lists shapes with ids');
    if (row.shape !== "poly" && row.shape !== "line") throw bad("kelvin.shape.setPoints", `a ${row.shape} has no point list to set`, row.shape === "rect" || row.shape === "circle" ? 'edit it with kelvin.apply("item.set", {id, property: "Start X", value: mm(100)})' : "only a poly or a line takes new corners");
    if (row.shape === "line" && corners.length !== 2) throw bad("kelvin.shape.setPoints", `a line takes exactly two points, not ${corners.length}`, "kelvin.shape.setPoints(id, [[100, 100], [130, 145]])");
    const nmPoints = corners.map(([x, y]) => [Math.round(x * 1e6), Math.round(y * 1e6)]);
    const width = typeof row.width === "number" ? Math.round(row.width * 1e6) : undefined;
    const add = row.shape === "poly" ? { command: "board.add_polygon", args: { layer: row.layer, points: nmPoints, ...(width === undefined ? {} : { width }) } } : { command: "board.add_line", args: { layer: row.layer, start: nmPoints[0], end: nmPoints[1], ...(width === undefined ? {} : { width }) } };
    const applied = apply([{ command: "item.delete", args: { ids: [row.id] } }, add]);
    const added = addedId(applied);
    if (added === undefined) throw bad("kelvin.shape.setPoints", "the new shape has no id in the reply", 'kelvin.find({kind: "shape"}) lists the shapes with their ids');
    const fillsByDefault = row.shape === "poly" && !["Edge.Cuts", "F.Courtyard", "B.Courtyard"].includes(row.layer);
    if (Boolean(row.filled) !== fillsByDefault) apply("item.set", { id: added, property: "Fill", value: row.filled ? "Solid" : "None" });
    return { id: added, old_id: row.id, id_changed: true, layer: row.layer, shape: row.shape, width: row.width, filled: Boolean(row.filled) };
  };
  const measure = Object.freeze(Object.assign(
    (a, b, options) => call("measure", { a, b, ...(options ?? {}) }),
    {
      neck: (net, options) => call("measure_neck", { net, ...(options ?? {}) }),
      coverage: (options) => call("measure_coverage", options ?? {}),
    },
  ));

  const kelvin = Object.freeze({
    query,
    apply,
    attempt,
    checkpoint: (name) => call("checkpoint", { name }),
    changes: (since) => call("changes", since === undefined || since === "disk" ? {} : { since }),
    summary: (of) => call("summary", of === undefined ? {} : { of }),
    find,
    item,
    near: (place, options) => call("near", { ...(options ?? {}), place }),
    documents,
    items,
    footprints,
    footprint,
    symbols,
    nets: () => query("nets").nets,
    layers: () => query("layers"),
    properties,
    pads,
    drc,
    rules: () => call("rules", {}),
    review: (options) => call("review", options ?? {}),
    lib: Object.freeze({
      find: (text, options) => call("lib_find", { text, ...(options ?? {}) }),
      symbol: (id, options) => call("lib_symbol", { id, ...(options ?? {}) }),
      footprint: (id) => call("lib_footprint", { id }),
      pick: (need) => call("lib_pick", { need }),
      libraries: (options) => call("lib_libraries", typeof options === "string" ? { match: options } : (options ?? {})),
    }),
    measure,
    erc: report("erc"),
    board: Object.freeze({
      outline: () => call("outline"),
      setOutline,
      zonesAt: (points) => call("zones_at", { points: (typeof points?.[0] === "number" ? [points] : [...(points ?? [])]).map(inNm) }),
      stitchPlan: (options) => call("stitch_plan", options ?? {}),
      pours: (net) => call("pours", { net }),
    }),
    panel: Object.freeze({
      plan: (options) => call("panel_plan", options ?? {}),
      write: (options) => call("panel_write", options ?? {}),
    }),
    parts: Object.freeze({
      search: (query, limit) => call("query", { name: "part.search", args: limit === undefined ? { query } : { query, limit } }),
      import: (options) => call("part_import", options ?? {}),
      datasheet: (options) => call("datasheet", options ?? {}),
      create: (options) => call("part_create", options ?? {}),
    }),
    datasheet: (options) => call("datasheet_read", options ?? {}),
    export: Object.freeze({
      fab: (options) => call("export_fab", options ?? {}),
      ibom: (options) => call("export_ibom", options ?? {}),
      model: (options) => call("export_model", options ?? {}),
      render3d: (options) => call("export_render3d", options ?? {}),
      layers: (options) => call("export_layers", typeof options?.layers === "string" ? { ...options, layers: [options.layers] } : (options ?? {})),
    }),
    fab: Object.assign((options) => call("export_fab", { house: "kicad", ...(options ?? {}) }), Object.freeze({
      check: (options) => call("fab_check", options ?? {}),
    })),
    blender: Object.freeze({ open: (options) => call("blender_open", options ?? {}) }),
    sim: Object.freeze({
      run: (options) => call("sim_run", options ?? {}),
    }),
    shape: Object.freeze({
      setPoints,
    }),
    selection: () => call("selection"),
    plugins: () => call("plugins"),
    plugin: (id, params) => call("plugin", { id, params: params ?? null }),
    commands: (filter) => call("commands", { filter: filter ?? "" }),
    help: (name) => call("help", { name }),
    log,
    build: (spec) => globalThis.__kelvinBuildFn(spec),
    ...units,
  });

  Object.defineProperties(globalThis, {
    kelvin: { value: kelvin, enumerable: true },
    KelvinError: { value: KelvinError },
    __kelvinRun: {
      value: async (body) => {
        const given = globalThis.params;
        let value = await body(kelvin, given);
        if (typeof value === "function") value = await value(kelvin, given);
        return stringify(value);
      },
    },
  });
  for (const [name, value] of Object.entries(units)) Object.defineProperty(globalThis, name, { value });
})();
