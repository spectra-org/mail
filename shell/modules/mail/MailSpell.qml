pragma Singleton

import Quickshell
import QtQuick

// Spellcheck for the compose window and the inline reply: every language of
// `[compose] spellcheck` at once (a word is fine in any); the service checks
// (docs/protocol.md).
//   languages, installed, language (the ones checked, "" : none installed)
//   check(lang, text, done(ranges)), suggest(lang, word, done(words)), learn(word)
Singleton {
    readonly property var spell: MailLink.state.spell ?? ({})
    readonly property var languages: spell.languages ?? []
    readonly property var installed: spell.installed ?? []
    readonly property string language: languages.filter(l => installed.includes(l)).join("+")

    function check(lang: string, text: string, done: var): void {
        if (lang === "")
            return done([]);
        MailLink.request({
            type: "spell",
            text: text
        }, m => done(m.bad ?? []));
    }

    function suggest(lang: string, word: string, done: var): void {
        MailLink.request({
            type: "suggest",
            word: word
        }, m => done(m.words ?? []));
    }

    function learn(word: string): void {
        MailLink.request({
            type: "learn_word",
            word: word
        }, null);
    }
}
