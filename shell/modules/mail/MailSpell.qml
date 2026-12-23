pragma Singleton

import Quickshell
import QtQuick

// Spellcheck for the compose window and the inline reply: one language
// for all of Mail (`[compose] spellcheck`; the one switched to is kept,
// the pref `spellcheck`); the service checks (docs/protocol.md).
//   language, languages, installed; use(language)
//   check(lang, text, done(ranges)), suggest(lang, word, done(words)), learn(word)
Singleton {
    readonly property var spell: MailLink.state.spell ?? ({})
    readonly property string language: spell.language ?? ""
    readonly property var languages: spell.languages ?? []
    readonly property var installed: spell.installed ?? []

    function use(lang: string): void {
        Mail.setPref("spellcheck", lang);
    }

    function check(lang: string, text: string, done: var): void {
        if (!installed.includes(lang))
            return done([]);
        MailLink.request({
            type: "spell",
            lang: lang,
            text: text
        }, m => done(m.bad ?? []));
    }

    function suggest(lang: string, word: string, done: var): void {
        MailLink.request({
            type: "suggest",
            lang: lang,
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
