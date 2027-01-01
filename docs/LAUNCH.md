# Hunch launch plan (1.1.7: paste into AI tools)

The goal is users, then GitHub stars, suggestions and contributors, in that order. Stars follow people who used the app and liked it. Four rules:

1. **Lead with the paste moment, not the technology.** In ChatGPT, press Alt+Shift+Space, type "refund policy", press Enter, and the policy's exact wording is in the message box. Nobody else does this on Windows. Search by meaning is the reason it works, so it comes second.
2. **Say private, free and open source in the first line.** That is what developer communities share.
3. **Launch in one focused week, one channel a day,** and reply to every comment the same day.
4. **Never fake activity.** No bought stars, no friends posting as "users", no sock-puppet comments. Communities detect it and it gets the project banned. Real issues from real users are worth more.

## Before launch (checklist)

- [ ] Install the 1.1.7 draft release on a clean Windows PC, test both shortcuts, then **Publish** it on GitHub. Until a release is public, the site's Download button points to the repo.
- [ ] Rebuild and redeploy the website after publishing, so Download points at the installer.
- [ ] Record the 20-second paste GIF (script below) and put it at the top of the README in place of the screenshot.
- [ ] Repo settings: description, website and topics. `scratchpad/create-issues.ps1` does this with `gh`.
- [ ] Open the 9 `good first issue` tasks (same script). Each needs a clear "done when" line.
- [ ] Turn on GitHub Discussions with three categories: Ideas, Q&A, Show and tell. Pin a "What should Hunch paste next?" post.
- [ ] Search Console: request indexing for the new pages (list below) and resubmit `sitemap.xml`.
- [ ] Submit to winget and Scoop (steps below), so people can `winget install` it.
- [ ] Submit to the Microsoft Store (`docs/MICROSOFT_STORE.md`); a Store listing stops SmartScreen warnings, which lose many installs.

## The demo (record this first)

Record real screens with OBS at 1080p. Use real files, not mock-ups: people notice fakes.

### 20-second paste GIF (README, X, Reddit)

| Time | On screen |
|---|---|
| 0–3s | ChatGPT open, drafting a reply to a customer: "Base the reply on our policy: " |
| 3–6s | Press Alt+Shift+Space: the bar opens under the cursor |
| 6–10s | Type "refund policy" → *Refund policy 2026.docx* with its matching line |
| 10–12s | Press Enter: the text appears in the ChatGPT box |
| 12–16s | In Claude, "tailor my résumé to this role": Shift+Enter attaches Resume.pdf |
| 16–20s | Text overlay: "Hunch · free, open source, offline · hunch.ayushhh.me" |

Make it with ScreenToGif, under 5 MB, 800 px wide.

### 60-second vertical (Shorts, Reels, TikTok)

1. **Hook (0–5s):** "Stop dragging files into ChatGPT."
2. **The old way (5–15s):** Open Explorer, dig through folders, open the PDF, copy, switch back, paste. Speed it up 4×.
3. **The new way (15–35s):** The 20-second demo at normal speed.
4. **Why it finds it (35–50s):** Type a description, not a file name ("the letter about the broken boiler"), and it finds it anyway.
5. **Close (50–60s):** Wi-Fi off on screen: "Runs on your PC. Free and open source. Link in bio."

## Ready-to-post texts

Post as yourself and say plainly that you built it. Change the wording to your own voice; copy-paste posts get flagged.

### Show HN (Monday, 8–10am US Eastern)

**Title:** Show HN: Hunch – press a hotkey in any chat box to paste a passage from your files

**Text:**

> I kept doing the same thing ten times a day: switch to Explorer, find a file, open it, copy a paragraph, switch back to ChatGPT, paste. Hunch makes that one step. Press Alt+Shift+Space in any text box, type what you remember ("our refund policy", "notes on the Q3 budget"), and Enter pastes the matching passage where you were typing. Shift+Enter pastes the whole file instead, so chat apps attach it.
>
> It finds things by meaning, not just file names: EmbeddingGemma runs locally through ONNX Runtime, SQLite FTS5 handles exact words, and Reciprocal Rank Fusion merges the two. It reads Word, PDF, Excel, slides, code, and also images, audio and video.
>
> Everything stays on the PC; there is no account and no server. Windows 10 and 11, Apache 2.0, written in Rust and Tauri.
>
> The paste part uses the clipboard plus SendInput, and finds where you are typing from the caret or UI Automation, so it works in browsers, Electron apps and Office. I'd love to hear where it fails.
>
> Code: https://github.com/Keystones-Lab/hunch

Stay in the thread for the first 3 hours. Answer technical questions in detail; HN rewards that.

### r/LocalLLaMA (Tuesday)

**Title:** I made a hotkey that finds a passage in my local files and pastes it into any AI chat (EmbeddingGemma, fully offline, open source)

**Text:**

> Feeding context to LLMs was my bottleneck, so I built this. In any text box (ChatGPT, Claude, LM Studio, Open WebUI, VS Code) press Alt+Shift+Space, describe what you need, press Enter, and the matching passage is pasted. It runs EmbeddingGemma 2 locally through ONNX Runtime with a hybrid BM25 + vector index in SQLite. Nothing leaves the PC.
>
> Windows only for now. Questions about the setup are welcome: chunking, why RRF instead of re-ranking, how I kept indexing light (it used to eat RAM on large JSON files; now it caps text per file and indexes at background priority).
>
> [GIF]  Repo: https://github.com/Keystones-Lab/hunch

### r/rust (Wednesday)

**Title:** Hunch: a Windows desktop search and paste tool in Rust + Tauri, with what I learned about SendInput, UI Automation and ONNX Runtime

Lead with the technical lessons. Three short sections (finding the caret in any app, keeping ort from spinning CPU threads, SQLite FTS5 + vectors in one file), then the link. r/rust likes the lessons, not the pitch.

### r/ChatGPT, r/ClaudeAI, r/productivity, r/Windows11 (Thursday, one post each, different wording)

**Title:** Free tool: press one shortcut in ChatGPT to paste text from any file on your PC

> No more dragging files in. Alt+Shift+Space in the message box, type what the file was about, Enter. It pastes the passage, or the whole file with Shift+Enter. Free and open source; it runs offline and uploads nothing. Windows 10/11. [GIF] https://hunch.ayushhh.me/paste-into-ai

Read each subreddit's rules first. Some only allow self-promotion on a set weekday or in a megathread.

### X / LinkedIn / Bluesky (Friday)

> I got tired of dragging files into ChatGPT.
>
> So now I press Alt+Shift+Space in the chat box, type "refund policy", and hit Enter. The exact clause is pasted.
>
> It searches by meaning, offline, with Google's EmbeddingGemma. Free and open source for Windows.
>
> [GIF]
> https://github.com/Keystones-Lab/hunch

Tag @googledevs and @GoogleDeepMind on X: the Gemma team reshares community projects.

### Product Hunt (the week after, Tuesday–Thursday, 12:01am Pacific)

- **Name:** Hunch
- **Tagline (60 chars):** Paste any file into ChatGPT with one shortcut, offline
- **Description:** Press Alt+Shift+Space in any text box, describe the file or passage you need, and Enter pastes it. Hunch searches your Word files, PDFs, spreadsheets, photos and recordings by meaning, on your PC. Free and open source for Windows.
- **First comment:** why you built it, what is next, a direct question ("Which apps should it paste into better?").
- Gallery: the GIF, the spotlight screenshot, `website/src/assets/og-paste.png`.

### dev.to / Hashnode (any time)

Republish `/paste-into-ai` or the comparison page as an article with the canonical URL set to hunch.ayushhh.me. It adds backlinks without duplicate-content problems.

## Listings that keep bringing people

Each is free and takes 10–20 minutes. They are where people looking for a tool find one, and they are links that help SEO.

| Where | What to submit |
|---|---|
| **AlternativeTo** | Hunch as an alternative to Everything, Windows Search, Copernic, DocFetcher, AnyTXT, Windows Recall |
| **winget** | See below |
| **Scoop** (extras bucket) | A manifest PR to `ScoopInstaller/Extras`. Wants about 100 stars or 50 forks first. |
| **awesome lists, now** | `msb-msb/awesome-local-ai` and `chrysler-stone/awesome-tauri-apps`: no star minimum. One PR each, one line, follow each list's format. |
| **awesome lists, at 50 stars** | `rust-unofficial/awesome-rust`, and `0PandaDEV/awesome-windows` (its README says 100). `tauri-apps/awesome-tauri` no longer takes applications. |
| **Microsoft Store** | `docs/MICROSOFT_STORE.md` |
| **Softpedia, MajorGeeks, Neowin forum** | Windows download sites; Softpedia lists open-source apps for free |
| **SaaSHub, OpenAlternative.co, Uneed** | Directories that link to open-source tools |

### winget (after the release is published)

```powershell
winget install wingetcreate
wingetcreate new https://github.com/Keystones-Lab/hunch/releases/download/v1.1.7/Hunch_1.1.7_x64-setup.exe
# Package id: KeystonesLab.Hunch, publisher: Keystones Lab, licence: Apache-2.0
# then answer yes to "submit a pull request"
```

For later releases: `wingetcreate update KeystonesLab.Hunch -u <new installer url> -v <version> --submit`.

## Turning users into contributors

- **Good first issues** with a file path and a "done when" line. Reply within a day; a first PR that waits a week is a contributor lost.
- **Thank people by name** in the changelog and release notes ("Thanks to @name for …"). People share releases that mention them.
- **Discussions → Ideas**: ask what to paste into next, which file types are missing, which app paste fails in. Turn the good answers into issues and link back.
- **Label `help wanted`** on bigger tasks (macOS port, more file types, OCR languages) and explain the first step.
- **README star prompt**: already added. Ask once, at the end, after people have seen what it does.

## SEO: pages to request in Search Console

Request indexing in this order (one per day if the quota runs out):

1. `/`
2. `/paste-into-ai`
3. `/best-ways-to-give-ai-your-files-windows`
4. `/paste-files-into-chatgpt-claude-windows`
5. `/search-inside-word-documents-windows`
6. `/hunch-vs-windows-recall`
7. `/what-is-hunch`
8. `/semantic-search-windows-without-copilot-pc`
9. `/changelog` (after the release is published)

Then resubmit `sitemap.xml` and run `npm run indexnow` in the website repo for Bing, which also feeds ChatGPT search and Copilot.

**Backlinks matter more than anything on the page now.** The site is new, with few links pointing to it. Every listing, awesome-list line and post above is a link. Ten real links will do more for the 0-click problem than more pages will.

## What to measure

| Metric | Where |
|---|---|
| Visits and sources | GA4 → Acquisition |
| Download clicks (`download_click`) | GA4 → Events (mark as key event) |
| Installs | GitHub release asset download count |
| Stars, forks, issues, referrers | GitHub Insights → Traffic |
| Search impressions, clicks, queries | Search Console → Performance |

Review weekly. If a page gets impressions but no clicks, rewrite its title to answer the query more directly. Write the next guide about whatever Search Console shows people already search for.
