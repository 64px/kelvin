"use strict";
(() => {
  const k = globalThis.kelvin;
  const shown = (value) => (typeof value === "string" ? value : JSON.stringify(value) ?? String(value));
  const causeOf = (error) => (error && typeof error === "object" ? error.cause || error.message || String(error) : String(error));
  const isObject = (value) => typeof value === "object" && value !== null && !Array.isArray(value);
  const round100 = (nm) => Math.round(nm / 100) * 100;
  const mm100 = (mm) => round100(Math.round(mm * 1e6));
  const railByName = (name) => name === "GND" || name === "VCC" || name === "VDD" || name === "VBUS" || name === "+5V" || name === "+3V3" || /^\+[0-9]+V[0-9]*$/.test(name);
  const prefixOf = (ref) => (String(ref).match(/^[A-Za-z]+/) || [""])[0].toUpperCase();
  const rankOf = (ref) => {
    const prefix = prefixOf(ref);
    if (String(ref).toUpperCase().startsWith("USB")) return 1;
    if (prefix === "U") return 0;
    if (prefix === "J" || prefix === "P") return 1;
    if (prefix === "R") return 2;
    if (prefix === "C") return 3;
    return 4;
  };
  const natural = (a, b) => {
    const pa = /^([A-Za-z]+)([0-9]+)$/.exec(a);
    const pb = /^([A-Za-z]+)([0-9]+)$/.exec(b);
    if (pa && pb && pa[1].toUpperCase() === pb[1].toUpperCase()) return Number(pa[2]) - Number(pb[2]) || a.localeCompare(b);
    return a.localeCompare(b);
  };
  const byClass = (a, b) => rankOf(a.ref) - rankOf(b.ref) || natural(a.ref, b.ref);

  const build = (spec) => {
    const problems = [];
    const problem = (entry) => {
      if (problems.length < 100) problems.push(entry);
    };
    if (!isObject(spec)) return { error: "spec", problems: [{ part: "spec", why: `expected an object of parts and nets, found ${shown(spec)}`, fix: 'kelvin.build({parts: [{ref: "R1", pick: "res 10k 0603"}], nets: {"+3V3": ["R1.1", "U1.3"]}})' }] };
    const cards = new Map();
    const cardOf = (symbol) => {
      if (cards.has(symbol)) return cards.get(symbol);
      let card = null;
      try {
        card = k.lib.symbol(symbol);
      } catch (error) {
        card = { failed: causeOf(error) };
      }
      if (card && !card.failed && card.pins_more > 0) {
        const seen = new Set(card.pins.map((pin) => `${pin.n}|${pin.name}|${pin.unit}`));
        for (const first of "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ+-_~") {
          try {
            const more = k.lib.symbol(symbol, { pins: `${first}*` });
            for (const pin of more.pins || []) {
              const key = `${pin.n}|${pin.name}|${pin.unit}`;
              if (!seen.has(key)) {
                seen.add(key);
                card.pins.push(pin);
              }
            }
          } catch {
          }
        }
      }
      cards.set(symbol, card);
      return card;
    };
    const powerCards = new Map();
    const powerOf = (net) => {
      if (powerCards.has(net)) return powerCards.get(net);
      let found = null;
      try {
        found = k.lib.symbol(`power:${net}`).id;
      } catch {
        found = null;
      }
      powerCards.set(net, found);
      return found;
    };
    const flagCard = () => {
      if (!powerCards.has(" PWR_FLAG")) {
        let found = null;
        try {
          found = k.lib.symbol("power:PWR_FLAG").id;
        } catch {
          found = null;
        }
        powerCards.set(" PWR_FLAG", found);
      }
      return powerCards.get(" PWR_FLAG");
    };

    const parts = [];
    const partsByRef = new Map();
    if (!Array.isArray(spec.parts) || spec.parts.length === 0) {
      problem({ part: "spec", why: "parts is missing or empty", fix: 'give parts: [{ref: "U1", symbol: "Device:R"}] or {ref: "R1", pick: "res 10k 0603"}' });
    }
    for (const [index, raw] of (Array.isArray(spec.parts) ? spec.parts : []).entries()) {
      const at = `parts[${index}]`;
      if (!isObject(raw)) {
        problem({ part: at, why: `expected an object with ref and symbol or pick, found ${shown(raw)}`, fix: '{ref: "R1", pick: "res 10k 0603"}' });
        continue;
      }
      const ref = raw.ref;
      if (typeof ref !== "string" || !/^[A-Za-z][A-Za-z0-9_]*$/.test(ref)) {
        problem({ part: typeof ref === "string" && ref ? ref : at, why: `${shown(ref)} is not a reference such as R1`, fix: 'write ref: "R1"' });
        continue;
      }
      if (partsByRef.has(ref)) {
        problem({ part: ref, why: `${ref} is listed twice in parts`, fix: "give each part its own ref" });
        continue;
      }
      const part = { ref, symbol: null, footprint: "", value: "", card: null, kept: false, blocked: false };
      partsByRef.set(ref, part);
      parts.push(part);
      let picked = null;
      if (raw.pick !== undefined && raw.pick !== null) {
        if (typeof raw.pick !== "string" || !raw.pick.trim()) {
          problem({ part: ref, why: `pick is ${shown(raw.pick)}`, fix: 'write a need such as "cap 100nF 0603", or give symbol instead' });
          part.blocked = true;
          continue;
        }
        try {
          picked = k.lib.pick(raw.pick);
        } catch (error) {
          problem({ part: ref, why: `pick ${shown(raw.pick)}: ${causeOf(error)}`, fix: `give symbol for ${ref} instead, such as {ref: "${ref}", symbol: "Device:R"}` });
          part.blocked = true;
          continue;
        }
      }
      const symbol = typeof raw.symbol === "string" && raw.symbol ? raw.symbol : picked && picked.symbol;
      if (!symbol) {
        problem({ part: ref, why: `${ref} has neither symbol nor pick`, fix: `{ref: "${ref}", symbol: "Device:R"} or {ref: "${ref}", pick: "res 10k 0603"}` });
        part.blocked = true;
        continue;
      }
      part.symbol = symbol;
      const card = cardOf(symbol);
      if (!card || card.failed) {
        problem({ part: ref, why: `symbol ${symbol} is not in the libraries: ${card ? card.failed : "no card"}`, fix: `kelvin.lib.find(${shown(symbol.split(":").pop())}, {kind: "symbol"}) lists close names` });
        part.blocked = true;
        continue;
      }
      part.card = card;
      part.footprint = raw.footprint !== undefined && raw.footprint !== null ? String(raw.footprint) : picked ? picked.footprint || card.footprint || "" : card.footprint || "";
      part.value = raw.value !== undefined && raw.value !== null ? String(raw.value) : picked ? picked.value || "" : "";
      const existing = k.find({ kind: "symbol", ref, fields: ["ref", "lib", "unit"], limit: 1000000 }).filter((row) => row.ref === ref);
      if (existing.length) {
        const libs = [...new Set(existing.map((row) => row.lib))];
        if (libs.length === 1 && libs[0] === symbol) {
          part.kept = true;
        } else {
          problem({ part: ref, why: `${ref} already exists as ${libs.join(", ")} and the spec says ${symbol}`, fix: `delete the existing ${ref}, or change the spec ref or symbol for ${ref}` });
          part.blocked = true;
        }
      }
    }

    const resolvePin = (part, token) => {
      const pins = part.card.pins || [];
      let found = pins.filter((pin) => pin.n === token);
      if (!found.length) found = pins.filter((pin) => pin.name === token && token !== "");
      if (!found.length && token) {
        const lower = token.toLowerCase();
        found = pins.filter((pin) => (pin.name || "").toLowerCase() === lower);
      }
      return found;
    };
    const parseRefPin = (entry) => {
      if (typeof entry !== "string") return null;
      const match = /^([A-Za-z][A-Za-z0-9_]*)\.(.+)$/.exec(entry.trim());
      return match ? { ref: match[1], token: match[2] } : null;
    };

    let railsGiven = null;
    if (spec.rails !== undefined && spec.rails !== null) {
      if (!Array.isArray(spec.rails) || spec.rails.some((name) => typeof name !== "string" || !name)) {
        problem({ part: "spec", why: `rails is ${shown(spec.rails)}`, fix: 'write rails: ["+3V3", "GND"], or leave it out for the usual rail names' });
      } else {
        railsGiven = new Set(spec.rails.map((name) => name.replace(/^\/+/, "")));
      }
    }
    if (spec.unused !== undefined && spec.unused !== null && spec.unused !== "no_connect" && spec.unused !== "leave") {
      problem({ part: "spec", why: `unused is ${shown(spec.unused)}`, fix: 'write unused: "no_connect" (the default) or unused: "leave"' });
    }
    const ignoreResolved = new Set();
    if (spec.ignore !== undefined && spec.ignore !== null) {
      if (!Array.isArray(spec.ignore)) {
        problem({ part: "spec", why: `ignore is ${shown(spec.ignore)}`, fix: 'write ignore: ["U1.12"]' });
      } else {
        for (const entry of spec.ignore) {
          const parsed = parseRefPin(entry);
          if (!parsed) {
            problem({ part: "spec", why: `${shown(entry)} in ignore is not REF.PIN`, fix: 'write ignore entries as "U1.12"' });
            continue;
          }
          const part = partsByRef.get(parsed.ref);
          if (!part || !part.card) continue;
          const found = resolvePin(part, parsed.token);
          if (found.length === 1) ignoreResolved.add(`${part.ref}.${found[0].n}#${found[0].unit}`);
          else if (found.length > 1) problem({ part: part.ref, why: `${parsed.ref}.${parsed.token} in ignore matches pins ${found.map((pin) => pin.n).join(", ")}`, fix: `write the pin number in ignore, such as "${part.ref}.${found[0].n}"` });
          else problem({ part: part.ref, why: `${part.ref} has no pin ${shown(parsed.token)} for ignore`, fix: `kelvin.lib.symbol(${shown(part.symbol)}) lists its pins` });
        }
      }
    }

    const nets = [];
    const visited = new Map();
    if (spec.nets !== undefined && spec.nets !== null && !isObject(spec.nets)) {
      problem({ part: "spec", why: `nets is ${shown(spec.nets)}`, fix: 'write nets: {"EN": ["U1.45", "R1.2"]}' });
    }
    for (const [rawName, rawPins] of Object.entries(isObject(spec.nets) ? spec.nets : {})) {
      const name = rawName.replace(/^\/+/, "");
      if (!name) {
        problem({ net: rawName, why: "a net has no name", fix: 'write nets: {"EN": ["U1.45", "R1.2"]}' });
        continue;
      }
      const rail = railsGiven ? railsGiven.has(name) : railByName(name);
      const net = { name, rail, pins: [] };
      nets.push(net);
      if (!Array.isArray(rawPins)) {
        problem({ net: name, why: `net ${name} is ${shown(rawPins)}`, fix: `write "${name}": ["U1.3", "R1.1"]` });
        continue;
      }
      const inNet = new Set();
      for (const entry of rawPins) {
        const parsed = parseRefPin(entry);
        if (!parsed) {
          problem({ net: name, why: `${shown(entry)} is not REF.PIN`, fix: 'write pins as "U1.3" or "U1.EN"' });
          continue;
        }
        const part = partsByRef.get(parsed.ref);
        if (!part) {
          problem({ net: name, why: `${parsed.ref} in ${entry} is not one of the parts`, fix: `add ${parsed.ref} to parts, or fix the pin name` });
          continue;
        }
        if (!part.card) continue;
        const found = resolvePin(part, parsed.token);
        if (!found.length) {
          const sample = (part.card.pins || []).slice(0, 8).map((pin) => pin.n).join(", ");
          problem({ net: name, why: `${part.ref} has no pin ${shown(parsed.token)}`, fix: `use a pin of ${part.symbol}${sample ? ` such as ${part.ref}.${(part.card.pins[0] || {}).n} (pins: ${sample}${(part.card.pins || []).length > 8 ? ", ..." : ""})` : ""}; kelvin.lib.symbol(${shown(part.symbol)}) lists them all` });
          continue;
        }
        if (found.length > 1) {
          problem({ net: name, why: `${part.ref}.${parsed.token} matches pins ${found.map((pin) => pin.n).join(", ")} of ${part.symbol}`, fix: `write the pin number, such as "${part.ref}.${found[0].n}"` });
          continue;
        }
        const pin = found[0];
        const key = `${part.ref}.${pin.n}#${pin.unit}`;
        if (visited.has(key)) {
          const other = visited.get(key);
          problem({ net: name, why: `${part.ref}.${pin.n} is already in net ${other}`, fix: "a pin joins one net; remove it from one of the two nets" });
          continue;
        }
        if (inNet.has(key)) {
          problem({ net: name, why: `${part.ref}.${pin.n} is listed twice in net ${name}`, fix: `list ${part.ref}.${pin.n} once` });
          continue;
        }
        visited.set(key, name);
        inNet.add(key);
        net.pins.push({ ref: part.ref, number: pin.n, unit: pin.unit, name: pin.name || "", kind: pin.kind || "" });
      }
      if (!rawPins.length) problem({ net: name, why: `net ${name} has no pins`, fix: `connect at least two pins to ${name}, or remove the net` });
      else if (net.pins.length === 1 && !rail) problem({ net: name, why: `net ${name} has one pin, ${net.pins[0].ref}.${net.pins[0].number}`, fix: "connect at least two pins, or list the net in rails to allow one pin" });
    }

    for (const part of parts) {
      if (!part.card) continue;
      for (const pin of part.card.pins || []) {
        const key = `${part.ref}.${pin.n}#${pin.unit}`;
        if (visited.has(key) || ignoreResolved.has(key)) continue;
        if (pin.kind === "power_in") {
          problem({ part: part.ref, why: `${part.ref}.${pin.n} (${pin.name || pin.n}) is power_in and in no net`, fix: `connect ${part.ref}.${pin.n}, or add "${part.ref}.${pin.n}" to ignore` });
        }
      }
    }

    const boardSpec = spec.board === undefined || spec.board === null ? null : spec.board;
    if (boardSpec !== null && !isObject(boardSpec)) {
      problem({ part: "board", why: `board is ${shown(boardSpec)}`, fix: 'write board: {place: "auto", size_mm: [30, 45], holes: 4}' });
    }
    const boardPlace = isObject(boardSpec) ? boardSpec.place : undefined;
    const boardSize = isObject(boardSpec) ? boardSpec.size_mm : undefined;
    const boardHoles = isObject(boardSpec) && boardSpec.holes !== undefined && boardSpec.holes !== null ? boardSpec.holes : 0;
    if (isObject(boardSpec)) {
      if (boardPlace !== undefined && boardPlace !== null && boardPlace !== "auto") {
        problem({ part: "board", why: `board.place is ${shown(boardPlace)}`, fix: 'write board: {place: "auto", size_mm: [30, 45]}' });
      }
      if (boardSize !== undefined && boardSize !== null && (!Array.isArray(boardSize) || boardSize.length !== 2 || boardSize.some((value) => typeof value !== "number" || !Number.isFinite(value) || value <= 0))) {
        problem({ part: "board", why: `board.size_mm is ${shown(boardSize)}`, fix: "give size_mm as [width, height] in millimetres, such as [30, 45]" });
      }
      if (!Number.isInteger(boardHoles) || boardHoles < 0 || boardHoles > 8) {
        problem({ part: "board", why: `board.holes is ${shown(boardSpec.holes)}`, fix: "give holes as a count from 0 to 8, such as holes: 4" });
      } else if (boardHoles > 0) {
        try {
          k.lib.pick("hole M2");
        } catch (error) {
          problem({ part: "board", why: `holes: ${causeOf(error)}`, fix: "remove holes, or place mounting holes with board.place_footprint" });
        }
      }
      if (boardPlace === "auto" && !(Array.isArray(boardSize) && boardSize.length === 2)) {
        const outline = k.board.outline();
        const hasOutline = ((outline && outline.polygons) || []).some((one) => Array.isArray(one.outline) && one.outline.length >= 3);
        if (!hasOutline) {
          problem({ part: "board", why: "board.place auto needs a board outline and board.size_mm is not given", fix: 'give board: {place: "auto", size_mm: [30, 45]}' });
        }
      }
    }

    const targetNet = (net) => (net.rail && powerOf(net.name) ? net.name : `/${net.name}`);
    const pinRowsOf = (refs) => {
      const rows = [];
      for (const ref of refs) {
        for (const row of k.find({ kind: "pin", ref, fields: ["pin", "name", "net", "type", "ref", "x", "y", "unit"], limit: 1000000 })) {
          if (row.ref === ref) rows.push({ ...row, pin: row.pin !== undefined ? row.pin : row.pad });
        }
      }
      return rows;
    };
    const rowFor = (rows, pin) => {
      const byNumber = rows.filter((row) => row.ref === pin.ref && String(row.pin).slice(row.pin.lastIndexOf(".") + 1) === String(pin.number));
      if (byNumber.length === 1) return byNumber[0];
      const byUnit = byNumber.filter((row) => Number(row.unit) === Number(pin.unit));
      if (byUnit.length === 1) return byUnit[0];
      const byName = byNumber.filter((row) => row.name === pin.name);
      return byName.length === 1 ? byName[0] : byUnit[0] || byNumber[0] || null;
    };
    const keptRefs = parts.filter((part) => part.kept).map((part) => part.ref);
    if (keptRefs.length) {
      const existing = pinRowsOf(keptRefs);
      for (const net of nets) {
        const target = targetNet(net);
        for (const pin of net.pins) {
          if (!partsByRef.get(pin.ref).kept) continue;
          const row = rowFor(existing, pin);
          if (row && row.net && row.net !== target) {
            problem({ net: net.name, why: `${pin.ref}.${pin.number} is already on net ${row.net}`, fix: `remove ${pin.ref}.${pin.number} from ${row.net} first, or change the spec net for it` });
          }
        }
      }
    }
    if (problems.length) return { error: "spec", problems: problems.slice(0, 20) };

    const run = () => {
      const fresh = parts.filter((part) => !part.kept && part.card).sort(byClass);
      const calls = [];
      if (parts.length > 40) calls.push({ command: "schematic.set_page_settings", args: { paper: "A3" } });
      if (fresh.length) {
        const cellW = Math.max(5, ...fresh.map((part) => part.card.w_mm || 5)) + 15;
        const stackH = (part) => {
          const units = Math.max(1, part.card.units || 1);
          return units * Math.max(1, part.card.h_mm || 5) + (units - 1) * 5;
        };
        const cellH = Math.max(5, ...fresh.map(stackH)) + 15;
        fresh.forEach((part, index) => {
          const col = index % 6;
          const row = Math.floor(index / 6);
          const units = Math.max(1, part.card.units || 1);
          for (let unit = 1; unit <= units; unit += 1) {
            const args = {
              lib_id: part.symbol,
              at: [mm100(30 + col * cellW), mm100(30 + row * cellH + (unit - 1) * ((part.card.h_mm || 5) + 5))],
              reference: part.ref,
              annotate: false,
              unit,
            };
            if (part.value) args.value = part.value;
            if (part.footprint) args.footprint = part.footprint;
            calls.push({ command: "symbol.place", args });
          }
        });
      }
      if (calls.length) k.apply(calls);

      const rows = [...k.find({ kind: "pin", fields: ["pin", "name", "net", "type", "ref", "x", "y", "unit"], limit: 1000000 })].map((row) => ({ ...row, pin: row.pin !== undefined ? row.pin : row.pad }));
      const countByNumber = new Map();
      for (const row of rows) {
        const key = `${row.ref}.${String(row.pin).slice(String(row.pin).lastIndexOf(".") + 1)}`;
        countByNumber.set(key, (countByNumber.get(key) || 0) + 1);
      }
      const anchorOf = (pin) => {
        const row = rowFor(rows, pin);
        if (countByNumber.get(`${pin.ref}.${pin.number}`) === 1) return { row, at: `${pin.ref}:${pin.number}` };
        return { row, at: row ? [mm100(row.x), mm100(row.y)] : `${pin.ref}:${pin.number}` };
      };
      const connect = [];
      let labels = 0;
      let powerSymbols = 0;
      for (const net of nets) {
        const target = targetNet(net);
        const powerId = net.rail ? powerOf(net.name) : null;
        for (const pin of net.pins) {
          const { row, at } = anchorOf(pin);
          if (row && row.net === target) continue;
          connect.push({ command: "label.add", args: { text: net.name, at, auto_rotate: true } });
          labels += 1;
        }
        if (powerId && net.pins.length) {
          const allOnNet = net.pins.every((pin) => {
            const row = rowFor(rows, pin);
            return row && row.net === target;
          });
          if (!allOnNet) {
            const first = anchorOf(net.pins[0]);
            const point = Array.isArray(first.at) ? first.at : first.row ? [mm100(first.row.x), mm100(first.row.y)] : first.at;
            if (Array.isArray(point)) {
              connect.push({ command: "symbol.place", args: { lib_id: powerId, at: point } });
              powerSymbols += 1;
              const driven = net.pins.some((pin) => pin.kind === "power_out" || pin.kind === "output");
              const flag = driven ? null : flagCard();
              if (flag) {
                connect.push({ command: "symbol.place", args: { lib_id: flag, at: point } });
                powerSymbols += 1;
              }
            }
          }
        }
      }
      let noConnects = 0;
      if ((spec.unused || "no_connect") === "no_connect") {
        const existing = new Set();
        try {
          for (const item of k.items({ kind: "no_connect" })) {
            if (typeof item.x === "number" && typeof item.y === "number") existing.add(`${Math.round(item.x / 100)},${Math.round(item.y / 100)}`);
          }
        } catch {
        }
        for (const part of parts) {
          if (!part.card) continue;
          for (const pin of part.card.pins || []) {
            const key = `${part.ref}.${pin.n}#${pin.unit}`;
            if (visited.has(key) || ignoreResolved.has(key) || pin.kind === "power_in") continue;
            const resolved = { ref: part.ref, number: pin.n, unit: pin.unit, name: pin.name || "", kind: pin.kind || "" };
            const { row, at } = anchorOf(resolved);
            if (row && existing.has(`${Math.round((mm100(row.x)) / 100)},${Math.round((mm100(row.y)) / 100)}`)) continue;
            connect.push({ command: "no_connect.add", args: { at } });
            noConnects += 1;
          }
        }
      }
      if (connect.length) k.apply(connect);

      const unresolved = parts.filter((part) => !part.footprint).map((part) => part.ref);
      let boardReport = null;
      if (boardSpec) {
        let outlineMm = null;
        const outlineNow = k.board.outline();
        const polygons = ((outlineNow && outlineNow.polygons) || []).filter((one) => Array.isArray(one.outline) && one.outline.length >= 3);
        const bboxOf = (list) => {
          const xs = [];
          const ys = [];
          for (const one of list) for (const point of one.outline) {
            xs.push(point[0] / 1e6);
            ys.push(point[1] / 1e6);
          }
          return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
        };
        if (boardPlace === "auto" && !polygons.length && Array.isArray(boardSize)) {
          outlineMm = k.board.setOutline({ rect: [100, 100, 100 + boardSize[0], 100 + boardSize[1]] }).outline_mm;
        } else if (polygons.length) {
          outlineMm = bboxOf(polygons);
        }
        k.apply("board.update_from_schematic", {});
        const boardRows = k.find({ kind: "part", fields: ["ref", "footprint", "x", "y", "angle"], limit: 1000000 });
        const boardByRef = new Map(boardRows.map((row) => [row.ref, row]));
        for (const part of parts) {
          if (part.footprint && !boardByRef.has(part.ref) && !unresolved.includes(part.ref)) unresolved.push(part.ref);
        }
        const onBoard = parts.filter((part) => boardByRef.has(part.ref));
        boardReport = {
          footprints: onBoard.length,
          outline_mm: outlineMm,
          placed: boardPlace === "auto" ? "auto" : "none",
          outside_outline: [],
        };
        if (boardPlace === "auto" && outlineMm) {
          const fpCards = new Map();
          const fpCardOf = (footprint) => {
            if (fpCards.has(footprint)) return fpCards.get(footprint);
            let card = null;
            try {
              card = k.lib.footprint(footprint);
            } catch {
              card = null;
            }
            fpCards.set(footprint, card);
            return card;
          };
          const sizeOf = (part) => {
            const card = fpCardOf(part.footprint);
            const size = card && (card.courtyard_mm[0] > 0 || card.courtyard_mm[1] > 0) ? card.courtyard_mm : card && card.size_mm[0] > 0 ? card.size_mm : [5, 5];
            return [Math.max(0.5, size[0]), Math.max(0.5, size[1])];
          };
          const [ox1, oy1, ox2, oy2] = outlineMm;
          const inset = boardHoles > 0 ? 6 : 2;
          const usable = [ox1 + inset, oy1 + inset, ox2 - inset, oy2 - inset];
          const rects = [];
          const moves = [];
          const holeCalls = [];
          const outside = [];
          const hits = (rect) => rects.some((held) => rect.x1 < held.x2 && held.x1 < rect.x2 && rect.y1 < held.y2 && held.y1 < rect.y2);
          const fits = (rect) => rect.x1 >= usable[0] - 1e-9 && rect.y1 >= usable[1] - 1e-9 && rect.x2 <= usable[2] + 1e-9 && rect.y2 <= usable[3] + 1e-9 && !hits(rect);
          const rectAt = (w, h, cx, cy) => ({ x1: cx - w / 2, y1: cy - h / 2, x2: cx + w / 2, y2: cy + h / 2 });
          const placeAt = (part, cx, cy, w, h, angle) => {
            const rect = rectAt(w, h, cx, cy);
            rects.push(rect);
            moves.push({ ref: part.ref, x: cx, y: cy, angle: angle || 0 });
            return true;
          };
          if (boardHoles > 0) {
            const holeFootprint = k.lib.pick("hole M2").footprint || "MountingHole:MountingHole_2.2mm_M2";
            const holeCard = fpCardOf(holeFootprint);
            const holeSize = holeCard && holeCard.size_mm[0] > 0 ? holeCard.size_mm : [5, 5];
            const centers = [
              [ox1 + 3.5, oy1 + 3.5],
              [ox2 - 3.5, oy1 + 3.5],
              [ox1 + 3.5, oy2 - 3.5],
              [ox2 - 3.5, oy2 - 3.5],
              [ox1 + 3.5, (oy1 + oy2) / 2],
              [ox2 - 3.5, (oy1 + oy2) / 2],
              [(ox1 + ox2) / 2, oy1 + 3.5],
              [(ox1 + ox2) / 2, oy2 - 3.5],
            ];
            for (let i = 0; i < boardHoles; i += 1) {
              const [cx, cy] = centers[i % centers.length];
              rects.push(rectAt(holeSize[0], holeSize[1], cx, cy));
              const href = `H${i + 1}`;
              if (!boardByRef.has(href)) {
                holeCalls.push({ command: "board.place_footprint", args: { footprint: holeFootprint, at: [Math.round(cx * 1e6), Math.round(cy * 1e6)], reference: href } });
              }
            }
          }
          const connectors = onBoard.filter((part) => rankOf(part.ref) === 1).sort(byClass);
          let stripW = 0;
          if (connectors.length) {
            let cy = usable[1];
            for (const part of connectors) {
              const [w, h] = sizeOf(part);
              stripW = Math.max(stripW, w);
              const card = fpCardOf(part.footprint);
              const notes = card && card.notes ? card.notes.join(" ") : "";
              const degrees = /(-?\d+(?:\.\d+)?)\s*(?:deg|°|degree)/i.exec(notes);
              const angle = degrees ? Number(degrees[1]) : 0;
              const cw = angle === 90 || angle === -90 ? h : w;
              const ch = angle === 90 || angle === -90 ? w : h;
              const cx = usable[0] + cw / 2;
              const centerY = cy + ch / 2;
              if (centerY + ch / 2 > usable[3] + 1e-9) outside.push(part.ref);
              else placeAt(part, cx, centerY, cw, ch, angle);
              cy = centerY + ch / 2 + 3;
            }
          }
          const shelfLeft = usable[0] + (stripW > 0 ? stripW + 2 : 0);
          let shelfX = shelfLeft;
          let shelfY = usable[1];
          let shelfH = 0;
          const shelf = (part) => {
            const [w, h] = sizeOf(part);
            if (shelfX > shelfLeft && shelfX + w > usable[2]) {
              shelfX = shelfLeft;
              shelfY += shelfH + 2;
              shelfH = 0;
            }
            if (shelfY + h > usable[3] + 1e-9 || shelfX + w > usable[2] + 1e-9) {
              outside.push(part.ref);
              return false;
            }
            const cx = shelfX + w / 2;
            const cy = shelfY + h / 2;
            const rect = rectAt(w, h, cx, cy);
            if (hits(rect)) {
              shelfX = shelfLeft;
              shelfY += shelfH + 2;
              shelfH = 0;
              if (shelfY + h > usable[3] + 1e-9) {
                outside.push(part.ref);
                return false;
              }
              return shelf(part);
            }
            placeAt(part, shelfX + w / 2, shelfY + h / 2, w, h, 0);
            shelfX += w + 2;
            shelfH = Math.max(shelfH, h);
            return true;
          };
          const nearPassives = [];
          const nearTarget = new Map();
          for (const part of onBoard) {
            const prefix = prefixOf(part.ref);
            if (!["R", "C", "L", "D"].includes(prefix)) continue;
            for (const net of nets) {
              const mine = net.pins.find((pin) => pin.ref === part.ref);
              if (!mine) continue;
              const icPin = net.pins.find((pin) => prefixOf(pin.ref) === "U");
              if (icPin) {
                nearPassives.push(part);
                nearTarget.set(part.ref, icPin);
                break;
              }
            }
          }
          const nearSet = new Set(nearPassives.map((part) => part.ref));
          const ics = onBoard.filter((part) => prefixOf(part.ref) === "U" && !nearSet.has(part.ref)).sort(byClass);
          const rest = onBoard.filter((part) => prefixOf(part.ref) !== "U" && rankOf(part.ref) !== 1 && !nearSet.has(part.ref)).sort(byClass);
          for (const part of ics) shelf(part);
          const centersByRef = new Map(moves.map((move) => [move.ref, move]));
          const padsByRef = new Map();
          for (const part of nearPassives) {
            const target = nearTarget.get(part.ref);
            if (!padsByRef.has(target.ref)) {
              let pads = [];
              try {
                pads = k.pads([target.ref]);
              } catch {
                pads = [];
              }
              padsByRef.set(target.ref, pads);
            }
            const pad = (padsByRef.get(target.ref) || []).find((one) => String(one.number) === String(target.number));
            const icMove = centersByRef.get(target.ref);
            const icRow = boardByRef.get(target.ref);
            const [w, h] = sizeOf(part);
            let done = false;
            if (pad && icMove && icRow) {
              const px = icMove.x + (pad.x / 1e6 - icRow.x);
              const py = icMove.y + (pad.y / 1e6 - icRow.y);
              const base = Math.hypot(w, h) / 2 + 1.5;
              const away = Math.atan2(py - icMove.y, px - icMove.x);
              const dirs = [away, 0, Math.PI / 2, Math.PI, -Math.PI / 2, away + Math.PI / 4, away - Math.PI / 4, away + Math.PI / 2, away - Math.PI / 2, away + (3 * Math.PI) / 4, away - (3 * Math.PI) / 4, away + Math.PI];
              for (const extra of [0, 2, 4, 6, 9]) {
                if (done) break;
                for (const dir of dirs) {
                  const cx = px + Math.cos(dir) * (base + extra);
                  const cy = py + Math.sin(dir) * (base + extra);
                  const rect = rectAt(w, h, cx, cy);
                  if (fits(rect)) {
                    placeAt(part, cx, cy, w, h, 0);
                    done = true;
                    break;
                  }
                }
              }
            }
            if (!done) shelf(part);
          }
          for (const part of rest) shelf(part);
          if (holeCalls.length) k.apply(holeCalls);
          const moveCalls = [];
          for (const move of moves) {
            const row = boardByRef.get(move.ref);
            if (row && Math.abs(row.x - move.x) < 0.001 && Math.abs(row.y - move.y) < 0.001 && Math.abs((row.angle || 0) - move.angle) < 0.001) continue;
            moveCalls.push({ command: "board.set_footprint_properties", args: { selection: [move.ref], x: Math.round(move.x * 1e6), y: Math.round(move.y * 1e6), orientation: move.angle } });
          }
          if (moveCalls.length) k.apply(moveCalls);
          boardReport.outside_outline = outside;
          let overlaps = null;
          try {
            const local = k.drc.local({ box: outlineMm });
            overlaps = 0;
            for (const rule of (local && local.rules) || []) {
              if (String(rule.rule).toLowerCase().includes("courtyard")) overlaps += rule.count || 0;
            }
          } catch {
            overlaps = null;
          }
          boardReport.courtyard_overlaps = overlaps;
        }
      }

      const boardNetNames = {};
      for (const net of nets) {
        const boardName = targetNet(net);
        if (boardName !== net.name && Object.keys(boardNetNames).length < 10) boardNetNames[net.name] = boardName;
      }
      const report = {
        parts: parts.length,
        placed: fresh.length,
        kept: parts.filter((part) => part.kept).length,
        labels,
        power_symbols: powerSymbols,
        no_connects: noConnects,
        nets: nets.length,
        rails: nets.filter((net) => net.rail).map((net) => net.name),
        unresolved,
        board_net_names: boardNetNames,
        next: [
          'render {view: "schematic"}',
          boardReport && boardReport.outline_mm ? `do {code: "return kelvin.drc.local({box: [${boardReport.outline_mm.map((value) => Math.round(value * 1000) / 1000).join(", ")}]})"}` : 'do {code: "return kelvin.drc.local({box: ...})"}',
        ],
      };
      if (boardReport) report.board = boardReport;
      return report;
    };

    if (spec.dry_run === true) {
      let report = null;
      k.attempt(() => {
        report = run();
        return false;
      });
      return report;
    }
    return run();
  };

  globalThis.__kelvinBuildFn = build;
})();



