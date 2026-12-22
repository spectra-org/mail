# M9 HTML mail: as close to the original as possible, themed dark/light like the shell
Status: proposed; the renderer `researching` · Source: you (2026-12-22: "should look as close to original intended as possible but if possible I'd like it to be themed dark/light like the shell") + inferred (how; `../research.md`, "HTML mail"). Board: `../designs/mockups/MailHtml.dc.html`.

**Decision (inferred):** one pipeline in the service, then a renderer in the window.
1. **Make it safe (service, Rust):** sanitise (`ammonia`: no scripts, forms, iframes, event handlers, `<meta refresh>`), inline `cid:` parts as `data:` URLs, and **rewrite every remote URL** (images, CSS, fonts) to a blocked placeholder unless you allowed that sender (once, or always: state). So the renderer never sees a remote URL it may fetch, whichever renderer it is; links open only on your click, in your browser, with their domain shown.
2. **Theme it (service):** three looks, `[mail.html] look = "adapted"` (default) | `"original"`:
   - **Adapted, dark theme:** a *partial inversion* like Outlook.com and Gmail on Android: light backgrounds become the theme's surface tones, dark text becomes the theme's text tone, each colour remapped by lightness in OKLCH with its hue kept (brand colours stay recognisable), contrast checked against WCAG; images untouched (a slight dim, inferred), image-backed areas left as they are. Mails that bring their own dark styles (`color-scheme`, `prefers-color-scheme`) get those instead.
   - **Adapted, light theme:** the original, with only the page's outer background and default text in the theme's colours.
   - **Original:** exactly as sent (a white page in a dark window). Per message **"Show original"** (key `O`), remembered per sender.
3. **Render it (window), as close to the original as possible:**
   - **R1 Qt WebEngine** (Chromium): full fidelity, JS off, local content only. **Not available today:** our Quickshell (0.3.2) does not initialise WebEngine (needs `QtWebEngineQuick::initialize()` before the app starts), so it needs an upstream Quickshell change or a pragma; and it is big (a Chromium per window: against "small", M7).
   - **R2 litehtml** (C++, BSD; what Qt Creator's help viewer uses via QLiteHtml): a light HTML/CSS renderer good at the table-based CSS2 most mail is made of, drawn in a QML item of our own (a native QML plugin built by Nix). Close to the original for most mail, small; weak at modern CSS (flex, grid) and some fonts.
   - R3 Qt's RichText: too far from the original; only for plain text and as the last fallback.
   **Recommended:** a spike first: R2 (fits "small", works in qs today), measured against R1 on ten real-world-like newsletters (made-up copies); R1 only if R2 is visibly off and Quickshell can host it. Plain-text mail is drawn by our own QML text always.

**Flaws:** the adapted dark look is a guess at the sender's intent (logos with transparent backgrounds can vanish: those get a light plate, inferred); R2 is a native plugin to build and keep (the apps are pure QML so far); R1 breaks "small". Text selection and find-in-mail must work in whichever renderer.
**Open:** R1 or R2 after the spike; dim images in dark mode or not; "Show original" remembered per sender (proposed) or per mail.
