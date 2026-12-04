# IsoFlow-rs — Launch Strategy

**Immediate Return** playbook for Roberto de Souza: GitHub Pages live, professional README, and targeted outreach to European fintech engineering leaders.

| Item | Value |
|------|--------|
| Repository | https://github.com/rabbittrix/IsoFlow-rs.git |
| GitHub Pages URL | https://rabbittrix.github.io/IsoFlow-rs/ |
| Author | Roberto de Souza · rabbittrix@hotmail.com |

---

## 1. GitHub Pages setup (Actions + unified API docs)

### Step 1 — Stage site and docs

From the repository root (you run git; this is the recommended command list):

```bash
git add docs/ logo.svg favicon.svg README.md LAUNCH_STRATEGY.md
git add LICENSE-MIT LICENSE-APACHE .github/workflows/
```

### Step 2 — Commit and push

```bash
git commit -m "docs: enable GitHub Pages site and launch materials"
git push origin main
```

Use `master` instead of `main` if that is your default branch.

### Step 3 — Enable Pages in GitHub

1. Open **Settings** → **Pages** on <https://github.com/rabbittrix/IsoFlow-rs>
2. **Source:** **GitHub Actions** (workflow: `.github/workflows/pages.yml`)
3. Push to `main` and wait for the **GitHub Pages** workflow to finish

### Step 4 — Verify

- <https://rabbittrix.github.io/IsoFlow-rs/> — landing page, install snippet, playground link
- <https://rabbittrix.github.io/IsoFlow-rs/examples.html> — interactive sandbox
- <https://rabbittrix.github.io/IsoFlow-rs/api/> — `cargo doc` output (`isoflow-core`)

---

## 2. Pre-launch checklist

- [ ] `cargo test --workspace` passes
- [ ] `cargo clippy --workspace -- -D warnings` passes
- [ ] Screenshot: green `PASS` on `test_valid.xml` for LinkedIn
- [ ] GitHub **Topics:** `rust`, `iso20022`, `fintech`, `payments`, `swift`, `xml`, `privacy`
- [ ] **Social preview** image uploaded (logo or banner)

---

## 3. LinkedIn post template (copy-paste)

🚀 **Introducing IsoFlow-rs** — open-source, **privacy-first** validation for **ISO 20022**, **SWIFT MX**, and **SWIFT MT** messages.

European payment teams are under pressure: migration deadlines, hybrid MT/MX estates, and zero tolerance for malformed files in production. Yet many validation paths still depend on **networked tools** or heavyweight runtimes.

**IsoFlow-rs** is built in **Rust** for teams that need:

✅ **100% local validation** — no outbound network calls during checks  
✅ **CI-friendly CLI** — `isoflow validate` exits `1` on failure  
✅ **Clean architecture** — embeddable `isoflow-core` + CLI + Tauri UI stub  
✅ **Open source** — MIT OR Apache-2.0  

🔗 GitHub: <https://github.com/rabbittrix/IsoFlow-rs>  
🌐 Site: <https://rabbittrix.github.io/IsoFlow-rs/>  

Roadmap: **XSD validation** (local schemas), **batch processing**, **MT/MX** tooling.

Feedback welcome from **payments engineers**, **integration architects**, and **engineering managers** building 2026 messaging platforms.

#ISO20022 #FinTech #Payments #Rust #OpenSource #Swift #SEPA #Banking #Engineering #Privacy #DevOps #PSD2 #EmbeddedFinance

---

## 4. Direct message template (Engineering Managers — EU fintech)

**Targets (examples):** Adyen, Mollie, bunq, Wise, Klarna platform teams; PSP integration leads.

---

Hi [First name],

I'm **Roberto de Souza**, engineer behind **IsoFlow-rs** — a small **Rust** workspace that validates **ISO 20022 XML**, **SWIFT MX**, and **SWIFT MT** files **entirely on-device** (no network during validation, CI-friendly exit codes).

Given [Company]'s work in **European payments**, it might be useful for **sandbox CI gates** or pre-prod checks during **ISO 20022** migration.

- Repo: <https://github.com/rabbittrix/IsoFlow-rs>  
- Page: <https://rabbittrix.github.io/IsoFlow-rs/>  

If you have 5–10 minutes, I'd value blunt feedback from your messaging/integration side: what would you need to trial this in a non-prod pipeline?

Thanks for your time either way.

Best,  
Roberto de Souza  
<rabbittrix@hotmail.com> · <https://github.com/rabbittrix>

---

**Short DM (LinkedIn / X):**

Hi [First name] — I shipped **IsoFlow-rs**, OSS **Rust** validator for **ISO 20022 / MX / MT** that's **100% local**. Built for CI and privacy-sensitive environments. Honest feedback welcome: <https://github.com/rabbittrix/IsoFlow-rs> — Roberto

---

## 5. Week one timeline

| Day | Action |
|-----|--------|
| 0 | Enable Pages, push, publish LinkedIn post with terminal screenshot |
| 1 | Personalize and send 5–10 DMs to EU fintech engineering leaders |
| 2–3 | Respond to every issue/comment within 24 hours |
| 7 | Short follow-up post: roadmap progress + thank early stargazers |

---

## 6. Success signals

- Issues mentioning **CI integration** or **XSD**
- External PRs or sample message contributions
- Inbound from **platform / payments** teams (not only individual developers)

---

## 7. Avoid in week one

- Claiming regulatory certification or SWIFT endorsement without legal review
- Adding telemetry (conflicts with privacy positioning)
- Mass generic spam; prioritize **few, tailored** messages

---

## *Version 1.0 · Maintainer: Roberto de Souza*
