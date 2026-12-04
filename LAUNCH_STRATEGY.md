# IsoFlow-rs — Launch Strategy (Immediate Return)

Internal playbook for **Roberto de Souza** to ship a credible public presence in one session: GitHub Pages live, README polished, and first-wave outreach to European fintech engineering leaders.

**Repository:** https://github.com/rabbittrix/IsoFlow-rs.git  
**Public site (after Pages):** https://rabbittrix.github.io/IsoFlow-rs/

---

## 1. Pre-flight checklist (15 minutes)

- [ ] `README.md` renders correctly on GitHub (Mermaid diagram visible).
- [ ] `docs/index.html` loads logo and GitHub CTA.
- [ ] `cargo test --workspace` and `cargo clippy --workspace -- -D warnings` pass locally.
- [ ] Add dual license files if not yet committed: `LICENSE-MIT`, `LICENSE-APACHE` (standard Rust layout).
- [ ] Optional: add `.github/workflows/ci.yml` so the README CI badge stays green.
- [ ] Push `test_valid.xml` / `test_invalid.txt` or rely on `examples/messages/` for social proof screenshots.

---

## 2. GitHub Pages setup (`/docs`)

GitHub Pages can serve the static site from the **`/docs`** folder on your default branch.

### Step 1 — Ensure site files are tracked

From the repository root:

```bash
git add docs/
git add logo.svg favicon.svg
git add README.md LAUNCH_STRATEGY.md
```

### Step 2 — Commit and push

```bash
git commit -m "docs: add GitHub Pages site and launch documentation"
git push origin main
```

>Use `master` instead of `main` if that is your default branch.

### Step 3 — Enable Pages in GitHub UI

1. Open **https://github.com/rabbittrix/IsoFlow-rs**
2. Go to **Settings** → **Pages**
3. Under **Build and deployment** → **Source**, select **Deploy from a branch**
4. **Branch:** `main` (or `master`) · **Folder:** `/docs`
5. Click **Save**
6. Wait 1–3 minutes; refresh until GitHub shows: *“Your site is live at …”*

### Step 4 — Verify

- Landing page: https://rabbittrix.github.io/IsoFlow-rs/
- Logo and favicon load from `docs/logo.svg` and `docs/favicon.svg`
- **View on GitHub** button works

### Step 5 — Optional custom domain

If you add a domain later: **Settings → Pages → Custom domain**, then DNS `CNAME` to `rabbittrix.github.io`.

---

## 3. Repository hygiene (credibility for CTOs)

| Item | Why it matters |
|------|----------------|
| **Topics** on GitHub: `rust`, `iso20022`, `swift`, `fintech`, `payments`, `xml`, `privacy` | Discoverability |
| **Social preview** | Upload `logo.svg` or a 1280×640 banner under **Settings → General → Social preview** |
| **Issue templates** | Lowers friction for bug reports from early adopters |
| **Pinned README badge** | License + Rust edition signal enterprise maturity |

---

## 4. LinkedIn post template (copy-paste)

**Suggested post type:** Text + link + screenshot of green `PASS` CLI output on `test_valid.xml`

---

🚀 **Launching IsoFlow-rs** — a privacy-first, open-source validator for **ISO 20022**, **SWIFT MX**, and **SWIFT MT** messages.

If you run payment operations or messaging pipelines in **European fintech**, you already know the pain: malformed MX/MT files slipping into prod, heavyweight validators that phone home, and CI gaps before migration cutovers.

**IsoFlow-rs** is different:

✅ **100% local validation** — zero network calls during checks  
✅ **Rust workspace architecture** — `core` library + CLI (+ Tauri UI stub)  
✅ **CI-friendly** — `isoflow validate` exits `1` on failure  
✅ **Open source** — MIT OR Apache-2.0  

Built for teams modernizing around **ISO 20022**, **SEPA**, and **SWIFT** interoperability—without sending message content to a third-party cloud.

🔗 **GitHub:** https://github.com/rabbittrix/IsoFlow-rs  
🌐 **Project page:** https://rabbittrix.github.io/IsoFlow-rs/

Roadmap includes **XSD validation** (local schema cache), **batch processing**, and **MT/MX** tooling.

I'd love feedback from **payments engineers**, **integration architects**, and **engineering managers** shaping 2026 messaging stacks.

#ISO20022 #FinTech #Payments #Rust #OpenSource #Swift #SEPA #Banking #Engineering #Privacy #DevOps #CI_CD #EmbeddedFinance #PSD2

---

**Posting tips**

- Post Tuesday–Thursday, 08:30–10:00 **CET** for EU fintech visibility.
- Attach a terminal screenshot (PASS green) and the architecture diagram from `README.md`.
- Comment with a one-liner: *“Happy to pair on CI integration—issues welcome.”*

---

## 5. Direct message template (Engineering Managers, EU fintech)

**Audience examples:** Adyen, Mollie, bunq, Wise, Klarna (payments platform teams), bank-led neobanks, PSP integration leads.

**Tone:** Short, respectful, no hard sell—offer value and ask for a 15-minute technical opinion.

---

**Subject (if email):** Quick tool for local ISO 20022 / MT validation (open source)

Hi [First name],

I'm Roberto de Souza, a software engineer focused on **payment messaging and privacy-preserving developer tools**. I recently open-sourced **IsoFlow-rs**: a small **Rust** workspace that validates **ISO 20022 XML**, **SWIFT MX**, and **SWIFT MT** files **entirely on-device**—no outbound calls, CI-friendly exit codes.

Given [Company]'s scale in **European payments**, I thought it might be relevant as teams tighten **pre-prod checks** ahead of **ISO 20022** migrations and hybrid MT/MX operations.

- Repo: https://github.com/rabbittrix/IsoFlow-rs  
- Site: https://rabbittrix.github.io/IsoFlow-rs/  

If useful, I'd appreciate **5–10 minutes** of blunt feedback from your messaging/integration side: what's missing for you to trial this in a sandbox pipeline?

No pressure if timing's off—either way, thanks for the work your team puts into reliable payments infra.

Best,  
Roberto de Souza  
rabbittrix@hotmail.com · https://github.com/rabbittrix

---

**DM variant (LinkedIn / X, shorter)**

Hi [First name]—I shipped **IsoFlow-rs**, an OSS **Rust** validator for **ISO 20022 / MX / MT** that's **100% local** (no network during validation). Built for CI gates and privacy-sensitive environments. Would your team find value in local XSD + batch validation on the roadmap? Repo: https://github.com/rabbittrix/IsoFlow-rs — honest feedback welcome. — Roberto

---

## 6. Week-one execution timeline

| Day | Action |
|-----|--------|
| **Day 0** | Enable Pages, push docs, publish LinkedIn post |
| **Day 1** | DM 5–10 targeted engineering leaders (personalize first line) |
| **Day 2** | Add `ci.yml` if missing; fix badge |
| **Day 3** | Respond to every issue/comment within 24h |
| **Day 7** | Post short update: roadmap tick + thank contributors |

---

## 7. Metrics that matter (early stage)

- GitHub **stars** and **forks** (vanity but directional)
- **Clone → issue** conversion (real adoption signal)
- Inbound messages referencing **CI integration** or **XSD** (validates roadmap)
- External PRs or schema samples contributed

---

## 8. What *not* to do in week one

- Do not promise regulated certification or SWIFT endorsement without legal review.
- Do not enable telemetry “for analytics” — it contradicts the privacy positioning.
- Do not spam generic fintech lists; prioritize **quality DMs** over volume.

---

*Document version: 1.0 · Maintainer: Roberto de Souza*