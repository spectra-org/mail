.pragma library

// One account's mailboxes in Proton's order (SB1a): the system boxes, then
// its folders and labels. Without a Starred box of its own (Bridge leaves
// it out: copies), one account's Starred is the unified `flagged` view.
const ORDER = ["inbox", "drafts", "sent", "starred", "archive", "spam", "trash", "all"];
// With one account these unified views are the same mail as its box.
const SAME = {
    inbox: "unified:inbox",
    drafts: "unified:drafts",
    sent: "unified:sent",
    starred: "flagged"
};

function system(boxes, views, account, one) {
    const mine = boxes.filter(b => b.account === account);
    const out = [];
    for (const r of ORDER) {
        const b = mine.find(x => x.role === r);
        if (b) {
            out.push(b);
        } else if (r === "starred" && one) {
            const v = views.find(x => x.id === "flagged");
            if (v)
                out.push({
                    id: v.id,
                    account: account,
                    name: v.name,
                    role: "starred",
                    kind: "view",
                    unread: v.unread,
                    total: 0
                });
        }
    }
    return out;
}

// Your own: a folder or a label (any role the order does not know).
function own(b) {
    return ORDER.indexOf(b.role) < 0;
}

// Your folders, each under its parent (by path); Proton's categories are
// tabs, not folders.
function folders(boxes, account) {
    return boxes.filter(b => b.account === account && own(b) && b.kind === "folder").sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
}

// How deep a folder sits: how many of the others hold it.
function depth(b, all) {
    if (!b.path)
        return 0;
    return all.filter(x => x !== b && (b.path.startsWith(x.path + "/") || b.path.startsWith(x.path + "."))).length;
}

function labels(boxes, account) {
    return boxes.filter(b => b.account === account && own(b) && b.kind === "tag");
}

function userViews(views) {
    return views.filter(v => v.id.startsWith("view:"));
}

// News (the inbox, starred, your folders) and spam count their unread,
// drafts how many there are; the rest nothing.
function count(b) {
    if (b.role === "drafts")
        return b.total ?? 0;
    return own(b) || ["inbox", "starred", "spam"].indexOf(b.role) >= 0 ? b.unread ?? 0 : 0;
}

// Drafts and spam are counts, not news: grey.
function muted(b) {
    return b.role === "drafts" || b.role === "spam";
}

function selected(b, view, one) {
    return view === b.id || (one && SAME[b.role] === view);
}

function sum(list) {
    return list.reduce((n, b) => n + (b.unread ?? 0), 0);
}

function badge(n) {
    return n > 99 ? "99+" : n > 0 ? String(n) : "";
}
