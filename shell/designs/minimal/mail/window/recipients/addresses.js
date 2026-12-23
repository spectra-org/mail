.pragma library

// The text of an address field as recipients (M22): the stored text stays
// "Name <addr>, …" (M18), these read and write it. Commas and semicolons
// inside quotes or angle brackets do not split.

// The pieces of `text`, trimmed; `open` is true when the last one is not
// closed by a separator (it is still being typed).
function split(text) {
    const out = [];
    let cur = "", quote = false, angle = false;
    for (const ch of text) {
        if (ch === '"' && !angle)
            quote = !quote;
        else if (ch === "<" && !quote)
            angle = true;
        else if (ch === ">" && !quote)
            angle = false;
        if (!quote && !angle && (ch === "," || ch === ";" || ch === "\n" || ch === "\r")) {
            out.push(cur);
            cur = "";
            continue;
        }
        cur += ch;
    }
    return {
        pieces: out.map(s => s.trim()).filter(s => s !== ""),
        tail: cur.trim(),
        open: cur.trim() !== ""
    };
}

// Every recipient of `text`, the one being typed too.
function all(text) {
    const s = split(text);
    return s.open ? s.pieces.concat([s.tail]) : s.pieces;
}

function valid(address) {
    return /^[^\s@<>"(),;:]+@[^\s@<>"(),;:.]+(\.[^\s@<>"(),;:.]+)*\.[A-Za-z0-9-]{2,}$/.test(address);
}

// One recipient: { raw, name, address (lower case), valid }.
function parse(raw) {
    const m = raw.trim();
    const a = m.lastIndexOf("<");
    let name = "", address = m;
    if (a >= 0 && m.endsWith(">")) {
        name = m.slice(0, a).trim().replace(/^"(.*)"$/, "$1").trim();
        address = m.slice(a + 1, -1).trim();
    }
    return {
        raw: m,
        name: name,
        address: address.toLowerCase(),
        valid: valid(address)
    };
}

// "Name <addr>", the name quoted when it holds a separator.
function mailbox(name, address) {
    if (!name)
        return address;
    return (/[,;"<>]/.test(name) ? '"' + name.replace(/"/g, "") + '"' : name) + " <" + address + ">";
}

function join(list) {
    return list.join(", ");
}

// A pasted list: split as typed, and bare addresses that only spaces
// separate ("a@x.org b@y.org") one each.
function pasted(text) {
    const s = split(text);
    const pieces = s.open ? s.pieces.concat([s.tail]) : s.pieces;
    const out = [];
    for (const p of pieces) {
        const words = p.split(/\s+/);
        if (p.indexOf("<") < 0 && words.length > 1 && words.every(w => w.indexOf("@") > 0))
            out.push(...words);
        else
            out.push(p);
    }
    return out;
}
