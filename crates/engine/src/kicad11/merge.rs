use std::collections::HashMap;

use crate::sexpr::{self, FormatMode, List, Node, ParseError};

use super::view::{self, Kind};

pub(super) fn merge(original: &str, base: &str, new: &str, kind: Kind, mode: FormatMode) -> Result<String, ParseError> {
    if base == new {
        return Ok(original.to_owned());
    }
    let (o, b, n) = (view::tree(original)?, sexpr::parse(base)?, sexpr::parse(new)?);
    let merger = Merger { o: original, b: base, n: new, kind };
    let mut out = String::with_capacity(original.len().max(new.len()));
    merger.list(&o, &b, &n, &mut out);
    out.push('\n');
    Ok(sexpr::prettify(&out, mode))
}

struct Merger<'a> {
    o: &'a str,
    b: &'a str,
    n: &'a str,
    kind: Kind,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Key<'a> {
    name: &'a str,
    identity: &'a str,
    occurrence: usize,
}

impl<'a> Merger<'a> {
    fn list(&self, o: &List<'a>, b: &List<'a>, n: &List<'a>, out: &mut String) {
        if same_list(b, n) {
            out.push_str(&self.o[o.span.clone()]);
            return;
        }
        if o.children().next().is_none() || n.children().next().is_none() && b.children().next().is_some() {
            out.push_str(&self.n[n.span.clone()]);
            return;
        }
        out.push('(');
        let atoms = if same_atoms(b, n) { (o, self.o) } else { (n, self.n) };
        for (index, item) in atoms.0.items.iter().enumerate() {
            if let Node::Atom(_) = item {
                if index > 0 {
                    out.push(' ');
                }
                out.push_str(&atoms.1[item.span()]);
            }
        }
        for piece in self.children(o, b, n) {
            out.push(' ');
            out.push_str(&piece);
        }
        out.push(')');
    }

    fn children(&self, o: &List<'a>, b: &List<'a>, n: &List<'a>) -> Vec<String> {
        let hidden = |child: &List| view::is_hidden(self.kind, o.name(), child);
        let (o_keys, b_keys, n_keys) = (keys(o, hidden), keys(b, |_| false), keys(n, |_| false));
        let base: HashMap<&Key, &List> = b_keys.iter().zip(b.children()).collect();
        let next: HashMap<&Key, &List> = n_keys.iter().zip(n.children()).collect();
        let mut kept: Vec<(Option<&Key>, String)> = Vec::new();
        for (key, child) in o_keys.iter().zip(o.children()) {
            let text = match base.get(key) {
                None => self.o[child.span.clone()].to_owned(),
                Some(was) => match next.get(key) {
                    None => continue,
                    Some(now) => {
                        let mut text = String::new();
                        self.list(child, was, now, &mut text);
                        text
                    }
                },
            };
            kept.push((Some(key), text));
        }
        let in_original: std::collections::HashSet<&Key> = o_keys.iter().collect();
        let mut at = 0;
        for (key, child) in n_keys.iter().zip(n.children()) {
            if let Some(position) = kept.iter().position(|(kept_key, _)| *kept_key == Some(key)) {
                at = position + 1;
                continue;
            }
            let changed = base.get(key).is_none_or(|was| !same_list(was, child));
            if changed && !in_original.contains(key) {
                kept.insert(at, (None, self.n[child.span.clone()].to_owned()));
                at += 1;
            }
        }
        kept.into_iter().map(|(_, text)| text).collect()
    }
}

fn identity<'a>(list: &List<'a>) -> &'a str {
    if let Some(id) = list.child("uuid").or_else(|| list.child("tstamp")).and_then(|id| id.atom(0)) {
        return id.raw;
    }
    match list.atom(0) {
        Some(atom) if atom.quoted => atom.raw,
        _ => "",
    }
}

fn keys<'a>(list: &List<'a>, hidden: impl Fn(&List) -> bool) -> Vec<Key<'a>> {
    let mut seen: HashMap<(&str, &str), usize> = HashMap::new();
    list.children()
        .map(|child| {
            let name = if hidden(child) { "" } else { child.name() };
            let identity = if name.is_empty() { &child.name()[..] } else { identity(child) };
            let count = seen.entry((name, identity)).or_insert(0);
            let occurrence = *count;
            *count += 1;
            Key { name, identity, occurrence }
        })
        .collect()
}

fn same_atoms(a: &List, b: &List) -> bool {
    let atoms = |list: &List| list.items.iter().filter_map(Node::as_atom).map(|atom| (atom.raw.to_owned(), atom.quoted)).collect::<Vec<_>>();
    atoms(a) == atoms(b)
}

fn same_list(a: &List, b: &List) -> bool {
    a.items.len() == b.items.len()
        && a.items.iter().zip(&b.items).all(|pair| match pair {
            (Node::Atom(x), Node::Atom(y)) => x.raw == y.raw && x.quoted == y.quoted,
            (Node::List(x), Node::List(y)) => same_list(x, y),
            _ => false,
        })
}
